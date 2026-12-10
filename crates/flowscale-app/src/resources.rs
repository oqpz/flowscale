//! FlowScale process CPU / RAM / VRAM sampler for the Stats modal.
//! Runs on the UI thread only, throttled to one real sample per `SAMPLE_INTERVAL`.

use std::time::{Duration, Instant};

use windows::core::Interface;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, IDXGIAdapter3, IDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE,
    DXGI_MEMORY_SEGMENT_GROUP_LOCAL, DXGI_QUERY_VIDEO_MEMORY_INFO,
};
use windows::Win32::System::ProcessStatus::{
    GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
};
use windows::Win32::System::SystemInformation::{GetSystemInfo, SYSTEM_INFO};
use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};

use crate::bridge::UiResourceMetrics;

const SAMPLE_INTERVAL: Duration = Duration::from_millis(500);
const MIB: f32 = 1024.0 * 1024.0;

pub struct ProcessResourceSampler {
    logical_cpus: f64,
    adapter: Option<IDXGIAdapter3>,
    last_at: Option<Instant>,
    last_cpu_100ns: u64,
    cached: Option<UiResourceMetrics>,
}

impl ProcessResourceSampler {
    pub fn new() -> Self {
        let mut info = SYSTEM_INFO::default();
        unsafe { GetSystemInfo(&mut info) };
        Self {
            logical_cpus: f64::from(info.dwNumberOfProcessors.max(1)),
            adapter: pick_adapter(),
            last_at: None,
            last_cpu_100ns: 0,
            cached: None,
        }
    }

    /// Returns the cached sample unless `SAMPLE_INTERVAL` has elapsed.
    pub fn sample(&mut self) -> UiResourceMetrics {
        let now = Instant::now();
        if let (Some(at), Some(cached)) = (self.last_at, &self.cached) {
            if now.duration_since(at) < SAMPLE_INTERVAL {
                return cached.clone();
            }
        }
        let cpu_now = process_cpu_100ns();
        let cpu_percent = match (self.last_at, cpu_now) {
            (Some(at), Some(cpu)) => {
                let wall_100ns = now.duration_since(at).as_secs_f64() * 1e7;
                let used = cpu.saturating_sub(self.last_cpu_100ns) as f64;
                ((used / (wall_100ns * self.logical_cpus)) * 100.0).clamp(0.0, 100.0)
            }
            _ => 0.0,
        };
        if let Some(cpu) = cpu_now {
            self.last_cpu_100ns = cpu;
        }
        self.last_at = Some(now);

        let (ram_mb, ram_private_mb) = process_memory_mb();
        let (vram_mb, vram_budget_mb) = self.vram_mb();
        let sample = UiResourceMetrics {
            cpu_percent: (cpu_percent as f32 * 10.0).round() / 10.0,
            ram_mb,
            ram_private_mb,
            vram_mb,
            vram_budget_mb,
        };
        self.cached = Some(sample.clone());
        sample
    }

    fn vram_mb(&self) -> (f32, f32) {
        let Some(adapter) = &self.adapter else {
            return (0.0, 0.0);
        };
        let mut info = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
        match unsafe { adapter.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut info) } {
            Ok(()) => (info.CurrentUsage as f32 / MIB, info.Budget as f32 / MIB),
            Err(_) => (0.0, 0.0),
        }
    }
}

fn filetime_100ns(ft: FILETIME) -> u64 {
    (u64::from(ft.dwHighDateTime) << 32) | u64::from(ft.dwLowDateTime)
}

fn process_cpu_100ns() -> Option<u64> {
    let (mut c, mut e, mut k, mut u) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    unsafe { GetProcessTimes(GetCurrentProcess(), &mut c, &mut e, &mut k, &mut u) }
        .ok()
        .map(|()| filetime_100ns(k) + filetime_100ns(u))
}

/// (working set MiB, private commit MiB)
fn process_memory_mb() -> (f32, f32) {
    let mut c = PROCESS_MEMORY_COUNTERS_EX {
        cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
        ..Default::default()
    };
    let ok = unsafe {
        GetProcessMemoryInfo(
            GetCurrentProcess(),
            (&mut c as *mut PROCESS_MEMORY_COUNTERS_EX).cast::<PROCESS_MEMORY_COUNTERS>(),
            c.cb,
        )
    };
    if ok.is_err() {
        return (0.0, 0.0);
    }
    (c.WorkingSetSize as f32 / MIB, c.PrivateUsage as f32 / MIB)
}

/// Hardware adapter with the most dedicated VRAM that supports `IDXGIAdapter3`.
fn pick_adapter() -> Option<IDXGIAdapter3> {
    let factory = unsafe { CreateDXGIFactory1::<IDXGIFactory1>() }.ok()?;
    let mut best: Option<(usize, IDXGIAdapter3)> = None;
    for i in 0.. {
        let Ok(adapter) = (unsafe { factory.EnumAdapters1(i) }) else {
            break;
        };
        let Ok(desc) = (unsafe { adapter.GetDesc1() }) else {
            continue;
        };
        if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
            continue;
        }
        let Ok(adapter3) = adapter.cast::<IDXGIAdapter3>() else {
            continue;
        };
        if best.as_ref().is_none_or(|(mem, _)| desc.DedicatedVideoMemory > *mem) {
            best = Some((desc.DedicatedVideoMemory, adapter3));
        }
    }
    best.map(|(_, a)| a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_is_finite_and_cached() {
        let mut s = ProcessResourceSampler::new();
        let a = s.sample();
        for v in [a.cpu_percent, a.ram_mb, a.ram_private_mb, a.vram_mb, a.vram_budget_mb] {
            assert!(v.is_finite() && v >= 0.0, "bad metric {v}");
        }
        assert!(a.ram_mb > 0.0);
        assert!(a.cpu_percent <= 100.0);
        assert_eq!(s.sample(), a, "second call within 500 ms must return the cached sample");
    }

    #[test]
    fn cpu_percent_tracks_busy_work() {
        let mut s = ProcessResourceSampler::new();
        s.sample();
        let t = Instant::now();
        let mut x = 0u64;
        while t.elapsed() < Duration::from_millis(600) {
            x = x.wrapping_add(std::hint::black_box(1));
        }
        std::hint::black_box(x);
        let b = s.sample();
        assert!(b.cpu_percent > 0.0 && b.cpu_percent <= 100.0, "cpu {}", b.cpu_percent);
    }
}
