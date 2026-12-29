//! 500 ms-throttled sampler feeding the in-game stats HUD (only called while the profile enables it).

use std::cell::RefCell;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use flowscale_gpu::StatsHudSnapshot;
use windows::core::Interface;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::Graphics::Direct3D11::ID3D11Device;
use windows::Win32::Graphics::Dxgi::{
    IDXGIAdapter3, IDXGIDevice, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, DXGI_QUERY_VIDEO_MEMORY_INFO,
};
use windows::Win32::System::ProcessStatus::{
    GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
};
use windows::Win32::System::SystemInformation::{GetSystemInfo, SYSTEM_INFO};
use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};

use crate::EngineTelemetry;

const INTERVAL: Duration = Duration::from_millis(500);
const MIB: f64 = 1024.0 * 1024.0;

#[derive(Default)]
struct Sampler {
    at: Option<Instant>,
    cpu_100ns: u64,
    drops_at_start: u64,
    device_ptr: usize,
    adapter: Option<IDXGIAdapter3>,
    snap: StatsHudSnapshot,
}

thread_local! { static SAMPLER: RefCell<Sampler> = RefCell::new(Sampler::default()); }

pub fn begin_session(drops_at_start: u64) {
    SAMPLER.with_borrow_mut(|s| *s = Sampler { drops_at_start, ..Default::default() });
}

fn ft(f: FILETIME) -> u64 {
    (u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime)
}

fn cpu_100ns() -> u64 {
    let (mut c, mut e, mut k, mut u) = Default::default();
    unsafe { GetProcessTimes(GetCurrentProcess(), &mut c, &mut e, &mut k, &mut u) }
        .map_or(0, |()| ft(k) + ft(u))
}

fn ram_mb() -> u32 {
    let mut c = PROCESS_MEMORY_COUNTERS_EX { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
    let ok = unsafe {
        GetProcessMemoryInfo(GetCurrentProcess(), (&mut c as *mut PROCESS_MEMORY_COUNTERS_EX).cast::<PROCESS_MEMORY_COUNTERS>(), c.cb)
    };
    if ok.is_ok() { (c.WorkingSetSize as f64 / MIB).round() as u32 } else { 0 }
}

/// Returns the cached snapshot until 500 ms have passed, then re-samples process CPU/RAM, the
/// render device's adapter VRAM and the session telemetry (1% low, GPU ms, drops).
pub fn snapshot(device: &ID3D11Device, telemetry: &Arc<Mutex<EngineTelemetry>>, cap_fps: u32, pres_fps: u32) -> StatsHudSnapshot {
    SAMPLER.with_borrow_mut(|s| {
        let now = Instant::now();
        if s.at.is_some_and(|at| now.duration_since(at) < INTERVAL) {
            return s.snap;
        }
        let device_ptr = device.as_raw() as usize;
        if s.device_ptr != device_ptr {
            s.device_ptr = device_ptr;
            s.adapter = device.cast::<IDXGIDevice>().ok()
                .and_then(|d| unsafe { d.GetAdapter() }.ok())
                .and_then(|a| a.cast::<IDXGIAdapter3>().ok());
        }
        let cpu = cpu_100ns();
        let cpu_percent = s.at.map_or(0.0, |at| {
            let wall = now.duration_since(at).as_secs_f64() * 1e7;
            let cpus = unsafe { let mut i = SYSTEM_INFO::default(); GetSystemInfo(&mut i); f64::from(i.dwNumberOfProcessors.max(1)) };
            (cpu.saturating_sub(s.cpu_100ns) as f64 / (wall * cpus) * 100.0).clamp(0.0, 100.0) as f32
        });
        s.cpu_100ns = cpu;
        s.at = Some(now);
        let mut mem = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
        let vram_mb = s.adapter.as_ref()
            .filter(|a| unsafe { a.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut mem) }.is_ok())
            .map_or(0, |_| (mem.CurrentUsage as f64 / MIB).round() as u32);
        let t = telemetry.lock().unwrap();
        s.snap = StatsHudSnapshot {
            captured_fps: cap_fps,
            presented_fps: pres_fps,
            low_1pct_fps: t.presented_1pct_low_fps.round() as u32,
            gpu_ms: t.gpu_ms,
            vram_mb,
            ram_mb: ram_mb(),
            cpu_percent,
            dropped_outputs: t.dropped_outputs.saturating_sub(s.drops_at_start),
        };
        s.snap
    })
}
