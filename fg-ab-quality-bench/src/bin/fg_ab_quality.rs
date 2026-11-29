#[allow(dead_code)] // The offline benchmark also uses the thin-HUD-only renderer.
#[path = "../scene.rs"]
mod scene;

use std::error::Error;
use std::ffi::c_void;
use std::fmt::Write as _;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::thread;

use flowscale_abi::SyncMode;
use flowscale_gpu::{D3d11Context, OverlaySwapChain, PresentOutcome};
use scene::{Rect, Scene, CROSSHAIR, H, HUD_OPAQUE, HUD_PANEL, HUD_SLIGHT, W};
use windows::core::{w, Interface, PCWSTR};
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, POINT, WAIT_OBJECT_0, WPARAM};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Gdi::{MonitorFromPoint, MONITOR_DEFAULTTOPRIMARY};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
use windows::Win32::System::Threading::{
    CreateWaitableTimerExW, SetWaitableTimer, WaitForSingleObject,
    CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, INFINITE, TIMER_ALL_ACCESS,
};
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    keybd_event, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, VK_MENU,
};
use windows::Win32::UI::WindowsAndMessaging::*;

type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;
const BLOCK: usize = 24;
const BITS: usize = 16;
const WARMUP: u32 = 3;
const NAMES: [&str; 5] = ["scene", "hud_box", "hud_panel", "crosshair", "hud_slight"];
const REGIONS: [Rect; 4] = [HUD_OPAQUE, HUD_PANEL, CROSSHAIR, HUD_SLIGHT];
const STRIP: u8 = NAMES.len() as u8;
const USAGE: &str = "fg_ab_quality <fps> <seconds> <out.json> [--width 1280 --height 720]";

#[derive(Clone, Copy)]
struct Size {
    w: usize,
    h: usize,
}

impl Size {
    fn len(self) -> usize {
        self.w * self.h
    }

    fn block(self) -> usize {
        BLOCK.min(self.h * HUD_SLIGHT.y as usize / H as usize / 4 * 4)
    }

    fn mark(self, pixels: &mut [u32], n: u16) {
        let gray = n ^ (n >> 1);
        let side = self.block();
        for row in pixels.chunks_exact_mut(self.w).take(side) {
            for (bit, block) in row.chunks_exact_mut(side).take(BITS).enumerate() {
                let color = if gray & (1 << bit) == 0 {
                    0xff00_0000
                } else {
                    u32::MAX
                };
                block.fill(color);
            }
        }
    }

    fn decode(self, pixels: &[u32]) -> Option<Frame> {
        let mut gray = 0;
        let mut mixed = 0u16;
        let side = self.block();
        for bit in 0..BITS {
            // Sample the center so a few distorted edge pixels do not change the ID.
            let mut sum = 0;
            for y in side / 4..3 * side / 4 {
                for x in side / 4..3 * side / 4 {
                    let pixel = pixels[y * self.w + bit * side + x];
                    sum += ((pixel >> 16) & 255) + ((pixel >> 8) & 255) + (pixel & 255);
                }
            }
            match sum / (3 * (side as u32 / 2).pow(2)) {
                0..=40 => {}
                215..=255 => gray |= 1 << bit,
                _ => mixed |= 1 << bit,
            }
        }

        let a = ungray(gray);
        if mixed == 0 {
            return Some(Frame::Real(a));
        }
        let b = ungray(gray | mixed);
        (mixed.is_power_of_two() && a.abs_diff(b) == 1).then_some(Frame::Generated(a.min(b)))
    }

    fn source_xy(self, x: usize, y: usize) -> (usize, usize) {
        (x * W as usize / self.w, y * H as usize / self.h)
    }

    fn mask(self) -> Vec<u8> {
        let side = self.block();
        (0..self.len())
            .map(|i| {
                let (x, y) = (i % self.w, i / self.w);
                if x < BITS * side && y < side {
                    return STRIP;
                }
                let (x, y) = self.source_xy(x, y);
                REGIONS
                    .iter()
                    .position(|r| {
                        (r.x..r.x + r.w).contains(&(x as u32))
                            && (r.y..r.y + r.h).contains(&(y as u32))
                    })
                    .map_or(0, |region| region as u8 + 1)
            })
            .collect()
    }
}

fn ungray(mut gray: u16) -> u16 {
    let mut n = 0;
    while gray != 0 {
        n ^= gray;
        gray >>= 1;
    }
    n
}

#[derive(Debug, PartialEq, Eq)]
enum Frame {
    Real(u16),
    Generated(u16),
}

struct Truth<'a> {
    scene: &'a Scene,
    size: Size,
    fps: f64,
    full: Vec<u32>,
    source_x: Vec<usize>,
}

impl<'a> Truth<'a> {
    fn new(scene: &'a Scene, size: Size, fps: f64) -> Self {
        Self {
            scene,
            size,
            fps,
            full: vec![0; (W * H) as usize],
            source_x: (0..size.w).map(|x| size.source_xy(x, 0).0).collect(),
        }
    }

    fn render(&mut self, n: f64, pixels: &mut [u32]) {
        let seconds = n / self.fps;
        self.scene.render(seconds * 60.0, 8.0, &mut self.full);
        Scene::draw_hud_slight(&mut self.full);
        for (y, row) in pixels.chunks_exact_mut(self.size.w).enumerate() {
            let (_, sy) = self.size.source_xy(0, y);
            let source = &self.full[sy * W as usize..][..W as usize];
            for (pixel, &sx) in row.iter_mut().zip(&self.source_x) {
                *pixel = source[sx];
            }
        }
    }
}

fn blend(a: u32, b: u32) -> u32 {
    0xff00_0000 | ((a & b) & 0x00ff_ffff) | (((a ^ b) & 0x00fe_fefe) >> 1)
}

const REG_COUNT: usize = NAMES.len();

struct Metric {
    sum: [f64; REG_COUNT],
    frames: u32,
}

impl Metric {
    fn new() -> Self {
        Self {
            sum: [0.0; REG_COUNT],
            frames: 0,
        }
    }

    fn add(&mut self, scores: [f64; REG_COUNT]) {
        self.frames += 1;
        for (sum, score) in self.sum.iter_mut().zip(scores) {
            *sum += score;
        }
    }

    fn mean(&self, i: usize) -> Option<f64> {
        (self.frames != 0).then(|| self.sum[i] / f64::from(self.frames))
    }

    fn json(&self) -> String {
        let fields: Vec<_> = NAMES
            .iter()
            .enumerate()
            .map(|(i, name)| {
                let value = self
                    .mean(i)
                    .map_or_else(|| "null".into(), |v| format!("{v:.4}"));
                format!(r#""{name}":{value}"#)
            })
            .collect();
        format!("{{{}}}", fields.join(", "))
    }
}

struct Scorer {
    mask: Vec<u8>,
    samples: [f64; REG_COUNT],
}

impl Scorer {
    fn new(size: Size) -> Self {
        let mask = size.mask();
        let mut samples = [0.0; REG_COUNT + 1];
        for &region in &mask {
            samples[region as usize] += 3.0;
        }
        Self {
            mask,
            samples: std::array::from_fn(|i| samples[i]),
        }
    }

    fn psnr(&self, actual: &[u32], truth: &[u32]) -> [f64; REG_COUNT] {
        let mut sse = [0u64; REG_COUNT + 1];
        for ((&a, &b), &region) in actual.iter().zip(truth).zip(&self.mask) {
            let dr = ((a >> 16) & 255) as i32 - ((b >> 16) & 255) as i32;
            let dg = ((a >> 8) & 255) as i32 - ((b >> 8) & 255) as i32;
            let db = (a & 255) as i32 - (b & 255) as i32;
            sse[region as usize] += (dr * dr + dg * dg + db * db) as u64;
        }
        std::array::from_fn(|i| {
            if sse[i] == 0 {
                99.0
            } else {
                10.0 * (255.0 * 255.0 * self.samples[i] / sse[i] as f64).log10()
            }
        })
    }
}

struct Report {
    real: Metric,
    generated: Metric,
    undecodable: u32,
    duplicates: u32,
    real_below_35_db: u32,
}

impl Report {
    fn new() -> Self {
        Self {
            real: Metric::new(),
            generated: Metric::new(),
            undecodable: 0,
            duplicates: 0,
            real_below_35_db: 0,
        }
    }

    fn add(
        &mut self,
        truth: &mut Truth<'_>,
        scorer: &Scorer,
        actual: &[u32],
        expected: &mut [u32],
        source_frames: u32,
    ) -> Option<Frame> {
        let frame = truth.size.decode(actual).filter(|frame| match *frame {
            Frame::Real(n) => u32::from(n) < source_frames,
            Frame::Generated(n) => u32::from(n) + 1 < source_frames,
        });
        match frame {
            Some(Frame::Real(n)) => {
                truth.render(f64::from(n), expected);
                let scores = scorer.psnr(actual, expected);
                self.real_below_35_db += u32::from(scores[0] < 35.0);
                self.real.add(scores);
            }
            Some(Frame::Generated(n)) => {
                truth.render(f64::from(n) + 0.5, expected);
                self.generated.add(scorer.psnr(actual, expected));
            }
            None => self.undecodable += 1,
        }
        frame
    }
}

fn baselines(truth: &mut Truth<'_>, scorer: &Scorer, first: u32, end: u32) -> (Metric, Metric) {
    let mut repeat = Metric::new();
    let mut crossfade = Metric::new();
    let mut a = vec![0; truth.size.len()];
    let mut b = a.clone();
    let mut mid = a.clone();
    let mut mix = a.clone();
    truth.render(f64::from(first), &mut a);
    for n in first..end - 1 {
        truth.render(f64::from(n) + 0.5, &mut mid);
        truth.render(f64::from(n + 1), &mut b);
        for ((p, &a), &b) in mix.iter_mut().zip(&a).zip(&b) {
            *p = blend(a, b);
        }
        repeat.add(scorer.psnr(&a, &mid));
        crossfade.add(scorer.psnr(&mix, &mid));
        std::mem::swap(&mut a, &mut b);
    }
    (repeat, crossfade)
}

fn selftest(scene: &Scene) {
    for n in 0..=u16::MAX {
        assert_eq!(ungray(n ^ (n >> 1)), n);
    }
    let size = Size { w: 640, h: 360 };
    let mut truth = Truth::new(scene, size, 60.0);
    let scorer = Scorer::new(size);
    let mut report = Report::new();
    let mut a = vec![0; size.len()];
    let mut b = a.clone();
    let mut mid = a.clone();
    let mut expected = a.clone();
    let n = 127;
    truth.render(f64::from(n), &mut a);
    truth.render(f64::from(n + 1), &mut b);
    truth.render(f64::from(n) + 0.5, &mut mid);
    size.mark(&mut a, n);
    size.mark(&mut b, n + 1);
    let fade: Vec<_> = a.iter().zip(&b).map(|(&a, &b)| blend(a, b)).collect();
    let side = size.block();
    for y in 0..side {
        let start = y * size.w;
        let end = start + BITS * side;
        mid[start..end].copy_from_slice(&fade[start..end]);
    }
    assert_eq!(
        report.add(&mut truth, &scorer, &a, &mut expected, 130),
        Some(Frame::Real(n))
    );
    assert_eq!(
        report.add(&mut truth, &scorer, &mid, &mut expected, 130),
        Some(Frame::Generated(n))
    );
    assert_eq!(report.generated.mean(0), Some(99.0));
    assert_eq!(
        report.add(&mut truth, &scorer, &fade, &mut expected, 130),
        Some(Frame::Generated(n))
    );
    assert_eq!(report.real.mean(0), Some(99.0));
    let (repeat, crossfade) = baselines(&mut truth, &scorer, u32::from(n), u32::from(n) + 2);
    assert!(repeat.mean(0).unwrap() < 99.0);
    assert!(crossfade.mean(0).unwrap() < 99.0);
    assert!(
        (report.generated.mean(0).unwrap() * 2.0 - 99.0 - crossfade.mean(0).unwrap()).abs() < 1e-9
    );
    for row in a.chunks_exact_mut(size.w).take(side) {
        row[..2 * side].fill(0xff7f_7f7f);
    }
    assert_eq!(size.decode(&a), None);
    println!("selftest passed: real, midpoint, crossfade, undecodable, and baseline PSNR");
}

fn qpc() -> i64 {
    let mut now = 0;
    unsafe { QueryPerformanceCounter(&mut now) }.expect("QPC");
    now
}

fn wait_until(timer: HANDLE, deadline: i64, frequency: i64) -> Result<()> {
    while qpc() < deadline {
        let ticks = (deadline - qpc()).max(1);
        let due = -((i128::from(ticks) * 10_000_000 / i128::from(frequency)) as i64).max(1);
        unsafe {
            SetWaitableTimer(timer, &due, 0, None, None, false)?;
            if WaitForSingleObject(timer, INFINITE) != WAIT_OBJECT_0 {
                return Err(windows::core::Error::from_thread().into());
            }
        }
    }
    Ok(())
}

fn primary_output() -> Result<(D3d11Context, IDXGIOutput1, DXGI_OUTPUT_DESC)> {
    unsafe {
        let monitor = MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY);
        let factory: IDXGIFactory1 = CreateDXGIFactory1()?;
        let mut gpu = 0;
        for idx in 0.. {
            let Ok(adapter) = factory.EnumAdapters1(idx) else {
                break;
            };
            if adapter.GetDesc1()?.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
                continue;
            }
            for output_idx in 0.. {
                let Ok(output) = adapter.EnumOutputs(output_idx) else {
                    break;
                };
                let desc = output.GetDesc()?;
                if desc.Monitor == monitor {
                    if desc.Rotation != DXGI_MODE_ROTATION_IDENTITY {
                        return Err("Desktop Duplication requires an unrotated primary display for this fixture".into());
                    }
                    return Ok((D3d11Context::new(gpu)?, output.cast()?, desc));
                }
            }
            gpu += 1;
        }
    }
    Err("no DXGI output for the primary monitor".into())
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

fn create_window(size: Size, display: &DXGI_OUTPUT_DESC) -> Result<(HWND, D3D11_BOX)> {
    let rect = display.DesktopCoordinates;
    let (w, h) = (size.w as i32, size.h as i32);
    if w > rect.right - rect.left || h > rect.bottom - rect.top {
        return Err("fixture dimensions exceed the primary monitor".into());
    }
    let x = (rect.right - rect.left - w) / 2;
    let y = (rect.bottom - rect.top - h) / 2;
    let hwnd = unsafe {
        let instance = GetModuleHandleW(None)?.into();
        let class = w!("FlowScaleABQualityFixture");
        if RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: instance,
            lpszClassName: class,
            ..Default::default()
        }) == 0
        {
            return Err(windows::core::Error::from_thread().into());
        }
        let hwnd = CreateWindowExW(
            WS_EX_APPWINDOW,
            class,
            w!("FlowScale AB Quality Fixture"),
            WS_POPUP | WS_VISIBLE,
            rect.left + x,
            rect.top + y,
            w,
            h,
            None,
            None,
            Some(instance),
            None,
        )?;
        keybd_event(VK_MENU.0 as u8, 0, KEYBD_EVENT_FLAGS(0), 0);
        keybd_event(VK_MENU.0 as u8, 0, KEYEVENTF_KEYUP, 0);
        if !SetForegroundWindow(hwnd).as_bool() {
            eprintln!(
                "Windows denied foreground activation. Focus the fixture before warmup ends."
            );
        }
        hwnd
    };
    Ok((
        hwnd,
        D3D11_BOX {
            left: x as u32,
            top: y as u32,
            front: 0,
            right: (x + w) as u32,
            bottom: (y + h) as u32,
            back: 1,
        },
    ))
}

fn pump(hwnd: HWND) -> Result<()> {
    unsafe {
        let mut msg = MSG::default();
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        if !IsWindow(Some(hwnd)).as_bool() {
            return Err("fixture window was closed".into());
        }
    }
    Ok(())
}

struct Duplication {
    duplication: IDXGIOutputDuplication,
    context: ID3D11DeviceContext,
    staging: ID3D11Texture2D,
    area: D3D11_BOX,
}

impl Duplication {
    fn new(ctx: &D3d11Context, output: &IDXGIOutput1, area: D3D11_BOX) -> Result<Self> {
        unsafe {
            let duplication = output.DuplicateOutput(&ctx.device).map_err(|error| {
                format!("DXGI DuplicateOutput failed on the primary display: {error}")
            })?;
            let desc = D3D11_TEXTURE2D_DESC {
                Width: area.right - area.left,
                Height: area.bottom - area.top,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Usage: D3D11_USAGE_STAGING,
                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                ..Default::default()
            };
            let mut staging = None;
            ctx.device
                .CreateTexture2D(&desc, None, Some(&mut staging))?;
            Ok(Self {
                duplication,
                context: ctx.context.clone(),
                staging: staging.ok_or("staging texture missing")?,
                area,
            })
        }
    }

    fn capture(
        self,
        size: Size,
        live: std::ops::Range<i64>,
        tx: SyncSender<Vec<u32>>,
        recycle: Receiver<Vec<u32>>,
        cancelled: &AtomicBool,
    ) -> Result<u64> {
        let mut coalesced = 0;
        while !cancelled.load(Ordering::Relaxed) && qpc() < live.end {
            let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
            let mut resource = None;
            match unsafe {
                self.duplication
                    .AcquireNextFrame(10, &mut info, &mut resource)
            } {
                Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => continue,
                result => result?,
            }
            // Mouse-only updates have no desktop presentation timestamp.
            let copy = (|| -> Result<bool> {
                if !live.contains(&info.LastPresentTime) {
                    return Ok(false);
                }
                let source: ID3D11Texture2D =
                    resource.ok_or("duplication resource missing")?.cast()?;
                unsafe {
                    self.context.CopySubresourceRegion(
                        &self.staging,
                        0,
                        0,
                        0,
                        0,
                        &source,
                        0,
                        Some(&self.area),
                    )
                };
                Ok(true)
            })();
            unsafe { self.duplication.ReleaseFrame()? };
            if !copy? {
                continue;
            }
            coalesced += u64::from(info.AccumulatedFrames.saturating_sub(1));
            let mut pixels = recycle.try_recv().unwrap_or_else(|_| vec![0; size.len()]);
            unsafe {
                let mut map = D3D11_MAPPED_SUBRESOURCE::default();
                self.context
                    .Map(&self.staging, 0, D3D11_MAP_READ, 0, Some(&mut map))?;
                for (y, row) in pixels.chunks_exact_mut(size.w).enumerate() {
                    let source = map
                        .pData
                        .cast::<u8>()
                        .add(y * map.RowPitch as usize)
                        .cast::<u32>();
                    row.copy_from_slice(std::slice::from_raw_parts(source, size.w));
                    for pixel in row {
                        *pixel |= 0xff00_0000;
                    }
                }
                self.context.Unmap(&self.staging, 0);
            }
            tx.send(pixels)?;
        }
        Ok(coalesced)
    }
}

struct Options {
    fps: f64,
    seconds: f64,
    size: Size,
    output: String,
    frames: u32,
}

impl Options {
    fn parse(args: &[String]) -> Result<Self> {
        let [fps, seconds, output, flags @ ..] = args else {
            return Err(USAGE.into());
        };
        let fps: f64 = fps.parse()?;
        let seconds: f64 = seconds.parse()?;
        let frames = (fps * seconds).ceil();
        if !fps.is_finite()
            || fps <= 0.0
            || !seconds.is_finite()
            || seconds <= f64::from(WARMUP)
            || frames > f64::from(u16::MAX) + 1.0
            || frames - (fps * f64::from(WARMUP)).ceil() < 2.0
        {
            return Err("duration must leave at least two source frames after 3 s warmup and fit in 16-bit frame IDs".into());
        }
        let mut size = Size { w: 1280, h: 720 };
        let mut pairs = flags.chunks_exact(2);
        for pair in &mut pairs {
            match pair[0].as_str() {
                "--width" => size.w = pair[1].parse()?,
                "--height" => size.h = pair[1].parse()?,
                _ => return Err(USAGE.into()),
            }
        }
        if !pairs.remainder().is_empty() {
            return Err(USAGE.into());
        }
        if !(BITS * BLOCK..=16_384).contains(&size.w) || !(360..=16_384).contains(&size.h) {
            return Err("expected width 384–16384 and height 360–16384".into());
        }
        Ok(Self {
            fps,
            seconds,
            size,
            output: output.clone(),
            frames: frames as u32,
        })
    }
}

fn run(scene: &Scene, options: Options) -> Result<()> {
    let Options {
        fps,
        seconds,
        size,
        output,
        frames,
    } = options;
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)? };
    let (ctx, monitor, desc) = primary_output()?;
    let (hwnd, area) = create_window(size, &desc)?;
    let chain = OverlaySwapChain::new(&ctx, hwnd, size.w as u32, size.h as u32, 1, false)?;
    let duplication = Duplication::new(&ctx, &monitor, area)?;
    let mut frequency = 0;
    let timer_owner = unsafe {
        QueryPerformanceFrequency(&mut frequency)?;
        let handle = CreateWaitableTimerExW(
            None,
            PCWSTR::null(),
            CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
            TIMER_ALL_ACCESS.0,
        )?;
        OwnedHandle::from_raw_handle(handle.0)
    };
    let timer = HANDLE(timer_owner.as_raw_handle());
    let scorer = Scorer::new(size);
    let mut truth = Truth::new(scene, size, fps);
    let mut pixels = vec![0; size.len()];
    let mut submitted = 0;
    let mut deadline_misses = 0;
    let (send, receive) = mpsc::sync_channel(8);
    let (return_pixels, recycle) = mpsc::channel();
    let start = qpc() + frequency / 10;
    let end = start
        .checked_add((seconds * frequency as f64).round() as i64)
        .ok_or("duration exceeds the QPC range")?;
    let live = start + i64::from(WARMUP) * frequency..end;
    let cancelled = AtomicBool::new(false);
    let (report, coalesced) = thread::scope(|scope| -> Result<_> {
        let cancel_capture = &cancelled;
        let capture =
            scope.spawn(move || duplication.capture(size, live, send, recycle, cancel_capture));
        let score = scope.spawn(|| {
            let mut report = Report::new();
            let mut truth = Truth::new(scene, size, fps);
            let mut expected = vec![0; size.len()];
            let mut previous = Vec::new();
            for actual in receive {
                if actual == previous {
                    report.duplicates += 1;
                    let _ = return_pixels.send(actual);
                } else {
                    report.add(&mut truth, &scorer, &actual, &mut expected, frames);
                    let old = std::mem::replace(&mut previous, actual);
                    if !old.is_empty() {
                        let _ = return_pixels.send(old);
                    }
                }
            }
            report
        });
        let present = (|| -> Result<()> {
            for n in 0..frames {
                if capture.is_finished() {
                    break;
                }
                pump(hwnd)?;
                truth.render(f64::from(n), &mut pixels);
                size.mark(&mut pixels, n as u16);
                let deadline = start + (f64::from(n) * frequency as f64 / fps).round() as i64;
                let next_deadline = if n + 1 == frames {
                    end
                } else {
                    start + (f64::from(n + 1) * frequency as f64 / fps).round() as i64
                };
                wait_until(timer, deadline, frequency)?;
                let back = chain.back_buffer()?;
                unsafe {
                    ctx.context.UpdateSubresource(
                        &back,
                        0,
                        None,
                        pixels.as_ptr().cast::<c_void>(),
                        size.w as u32 * 4,
                        0,
                    );
                }
                if chain.present_outcome(SyncMode::Default)? == PresentOutcome::Occluded {
                    return Err("fixture presentation is occluded".into());
                }
                submitted += 1;
                deadline_misses += u32::from(qpc() >= next_deadline);
            }
            Ok(())
        })();
        if present.is_err() {
            cancelled.store(true, Ordering::Relaxed);
        }
        present?;
        let coalesced = capture.join().map_err(|_| "capture thread panicked")??;
        Ok((
            score.join().map_err(|_| "scoring thread panicked")?,
            coalesced,
        ))
    })?;
    unsafe { DestroyWindow(hwnd)? };
    drop(chain);

    let first = (fps * f64::from(WARMUP)).ceil() as u32;
    let (repeat, crossfade) = baselines(&mut truth, &scorer, first, frames);
    let mismatch = report.real_below_35_db > 0;
    if mismatch {
        eprintln!(
            "Color/scaling mismatch: {} real-tagged frames scored below 35 dB in the scene region.",
            report.real_below_35_db
        );
    }
    let mut json = String::new();
    writeln!(json, "{{")?;
    writeln!(
        json,
        r#"  "fps": {fps}, "seconds": {seconds}, "width": {}, "height": {},"#,
        size.w, size.h
    )?;
    writeln!(
        json,
        r#"  "warmup_seconds": {WARMUP}, "source_frames_submitted": {submitted}, "source_deadline_misses": {deadline_misses},"#
    )?;
    writeln!(json, r#"  "desktop_frames_coalesced": {coalesced},"#)?;
    writeln!(
        json,
        r#"  "counts": {{"real": {}, "generated": {}, "undecodable": {}, "duplicates": {}}},"#,
        report.real.frames, report.generated.frames, report.undecodable, report.duplicates
    )?;
    writeln!(
        json,
        r#"  "color_scaling_mismatch": {mismatch}, "real_below_35_db": {},"#,
        report.real_below_35_db
    )?;
    writeln!(json, r#"  "baseline_intervals": {},"#, repeat.frames)?;
    writeln!(
        json,
        r#"  "mean_psnr_db": {{"real": {}, "generated": {}, "repeat": {}, "crossfade": {}}}"#,
        report.real.json(),
        report.generated.json(),
        repeat.json(),
        crossfade.json()
    )?;
    writeln!(json, "}}")?;
    std::fs::write(&output, json)?;
    println!("Wrote {output}");
    if report.real.frames + report.generated.frames + report.undecodable == 0 {
        return Err("Desktop Duplication returned no scored frames; see JSON".into());
    }
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args == ["--selftest"] {
        let mut scene = Scene::new();
        scene.layers = true;
        selftest(&scene);
    } else {
        let options = Options::parse(&args)?;
        let mut scene = Scene::new();
        scene.layers = true;
        run(&scene, options)?;
    }
    Ok(())
}
