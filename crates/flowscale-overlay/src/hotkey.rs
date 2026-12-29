//! Global low-level keyboard hotkey hook (`WH_KEYBOARD_LL`), VK mapping,
//! and foreground window title/executable watcher.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{mpsc, Arc, Mutex, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use windows::core::PWSTR;
use windows::Win32::Foundation::{
    CloseHandle, HANDLE, HWND, LPARAM, LRESULT, STILL_ACTIVE, WPARAM,
};
use windows::Win32::System::Threading::{
    GetCurrentThreadId, GetExitCodeProcess, OpenProcess, QueryFullProcessImageNameW,
    PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VkKeyScanW, VK_CONTROL, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_MENU,
    VK_RCONTROL, VK_RMENU, VK_RSHIFT, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, GetWindowTextW, GetWindowThreadProcessId,
    PeekMessageW, PostThreadMessageW, SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx,
    HC_ACTION, KBDLLHOOKSTRUCT, MSG, PM_NOREMOVE, WH_KEYBOARD_LL, WM_APP, WM_KEYDOWN, WM_KEYUP,
    WM_QUIT, WM_SYSKEYDOWN, WM_SYSKEYUP, WM_USER,
};

use crate::window::get_foreground_window;

/// Global toggle hotkey descriptor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HotkeyBinding {
    pub vk: u32,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
}

impl Default for HotkeyBinding {
    fn default() -> Self {
        Self {
            vk: 0x53, // 'S'
            ctrl: true,
            alt: true,
            shift: false,
            win: false,
        }
    }
}

/// Resolves a key name (e.g. `"S"`, `"F10"`, `"Space"`) to a Win32 virtual-key code.
pub fn key_name_to_vk(name: &str) -> Option<u32> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return None;
    }
    let upper = trimmed.to_ascii_uppercase();
    if let Some(num_str) = upper.strip_prefix('F') {
        if let Ok(n) = num_str.parse::<u32>() {
            if (1..=24).contains(&n) {
                return Some(0x6F + n);
            }
        }
    }
    if let Some(num_str) = upper.strip_prefix("NUMPAD") {
        if let Ok(n) = num_str.parse::<u32>() {
            if n <= 9 {
                return Some(0x60 + n);
            }
        }
    }
    let named = match upper.as_str() {
        "SPACE" => Some(0x20),
        "TAB" => Some(0x09),
        "ENTER" | "RETURN" => Some(0x0D),
        "ESC" | "ESCAPE" => Some(0x1B),
        "BACKSPACE" | "BACK" => Some(0x08),
        "INSERT" => Some(0x2D),
        "DELETE" => Some(0x2E),
        "HOME" => Some(0x24),
        "END" => Some(0x23),
        "PAGEUP" | "PRIOR" => Some(0x21),
        "PAGEDOWN" | "NEXT" => Some(0x22),
        "LEFT" => Some(0x25),
        "UP" => Some(0x26),
        "RIGHT" => Some(0x27),
        "DOWN" => Some(0x28),
        "PAUSE" => Some(0x13),
        "CAPSLOCK" => Some(0x14),
        "NUMPADMULTIPLY" => Some(0x6A),
        "NUMPADADD" => Some(0x6B),
        "NUMPADSUBTRACT" => Some(0x6D),
        "NUMPADDECIMAL" => Some(0x6E),
        "NUMPADDIVIDE" => Some(0x6F),
        _ => None,
    };
    if named.is_some() {
        return named;
    }

    let mut utf16 = trimmed.encode_utf16();
    if let (Some(ch), None) = (utf16.next(), utf16.next()) {
        let scan = unsafe { VkKeyScanW(ch) };
        if scan != -1 {
            return Some((scan & 0xFF) as u32);
        }
        if ch <= 0x7F && (ch as u8).is_ascii_alphanumeric() {
            return Some(u32::from((ch as u8).to_ascii_uppercase()));
        }
    }
    None
}

/// Converts a Win32 virtual-key code into a human-readable key label.
pub fn vk_to_key_name(vk: u32) -> String {
    match vk {
        0x30..=0x39 | 0x41..=0x5A => String::from(vk as u8 as char),
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        0x60..=0x69 => format!("Numpad{}", vk - 0x60),
        0x6A => "NumpadMultiply".to_owned(),
        0x6B => "NumpadAdd".to_owned(),
        0x6D => "NumpadSubtract".to_owned(),
        0x6E => "NumpadDecimal".to_owned(),
        0x6F => "NumpadDivide".to_owned(),
        0x20 => "Space".to_owned(),
        0x09 => "Tab".to_owned(),
        0x0D => "Enter".to_owned(),
        0x1B => "Esc".to_owned(),
        0x08 => "Backspace".to_owned(),
        0x2D => "Insert".to_owned(),
        0x2E => "Delete".to_owned(),
        0x24 => "Home".to_owned(),
        0x23 => "End".to_owned(),
        0x21 => "PageUp".to_owned(),
        0x22 => "PageDown".to_owned(),
        0x25 => "Left".to_owned(),
        0x26 => "Up".to_owned(),
        0x27 => "Right".to_owned(),
        0x28 => "Down".to_owned(),
        0x13 => "Pause".to_owned(),
        0x14 => "CapsLock".to_owned(),
        _ => format!("VK_0x{vk:02X}"),
    }
}

/// Queries `(window_title, full_exe_path)` for `hwnd`. Returns empty strings on failure.
pub fn get_window_title_and_exe(hwnd: HWND) -> (String, String) {
    if hwnd.is_invalid() || hwnd.0.is_null() {
        return (String::new(), String::new());
    }
    let title = get_window_title(hwnd);
    let pid = get_window_pid(hwnd);
    (title, get_process_exe_path(pid))
}

fn get_window_title(hwnd: HWND) -> String {
    let mut title_buf = [0u16; 512];
    let title_len = unsafe { GetWindowTextW(hwnd, &mut title_buf) };
    if title_len > 0 {
        String::from_utf16_lossy(&title_buf[..title_len as usize])
    } else {
        String::new()
    }
}

fn get_window_pid(hwnd: HWND) -> u32 {
    let mut pid = 0;
    unsafe {
        let _ = GetWindowThreadProcessId(hwnd, Some(&mut pid));
    }
    pid
}

fn open_process_exe(pid: u32) -> Option<(isize, String)> {
    if pid == 0 {
        return None;
    }
    let Ok(proc_handle) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) })
    else {
        return None;
    };
    let mut path_buf = [0u16; 1024];
    let mut len = path_buf.len() as u32;
    let result = unsafe {
        QueryFullProcessImageNameW(
            proc_handle,
            PROCESS_NAME_WIN32,
            PWSTR(path_buf.as_mut_ptr()),
            &mut len,
        )
    };
    if result.is_ok() && len > 0 {
        Some((
            proc_handle.0 as isize,
            String::from_utf16_lossy(&path_buf[..len as usize]),
        ))
    } else {
        unsafe {
            let _ = CloseHandle(proc_handle);
        }
        None
    }
}

fn get_process_exe_path(pid: u32) -> String {
    let Some((handle, path)) = open_process_exe(pid) else {
        return String::new();
    };
    unsafe {
        let _ = CloseHandle(HANDLE(handle as *mut _));
    }
    path
}

fn cached_identity_matches(
    cached_hwnd: isize,
    cached_pid: u32,
    hwnd: isize,
    pid: u32,
    process_alive: bool,
) -> bool {
    process_alive && (cached_hwnd, cached_pid) == (hwnd, pid)
}

#[derive(Debug)]
struct CachedProcess {
    hwnd: isize,
    pid: u32,
    path: String,
    handle: isize,
}

impl Drop for CachedProcess {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(HANDLE(self.handle as *mut _));
        }
    }
}

fn process_is_alive(handle: isize) -> bool {
    let mut code = 0;
    unsafe { GetExitCodeProcess(HANDLE(handle as *mut _), &mut code) }.is_ok()
        && code == STILL_ACTIVE.0 as u32
}

/// Foreground window identity snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ForegroundWindowInfo {
    pub hwnd: isize,
    pub title: String,
    pub exe_path: String,
}

/// Tracks changes to the system foreground window and resolves its title + exe path.
#[derive(Debug, Default)]
pub struct ForegroundProcessWatcher {
    last: ForegroundWindowInfo,
    last_process: Option<CachedProcess>,
}

impl ForegroundProcessWatcher {
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns `Some(info)` when the foreground window or its title/exe changes.
    pub fn poll_change(&mut self) -> Option<ForegroundWindowInfo> {
        let fg = get_foreground_window();
        let hwnd = fg.0 as isize;
        let title = get_window_title(fg);
        let pid = if hwnd == 0 { 0 } else { get_window_pid(fg) };
        let cache_valid = self.last_process.as_ref().is_some_and(|cached| {
            cached_identity_matches(
                cached.hwnd,
                cached.pid,
                hwnd,
                pid,
                process_is_alive(cached.handle),
            )
        });
        if !cache_valid {
            self.last_process = open_process_exe(pid).map(|(handle, path)| CachedProcess {
                hwnd,
                pid,
                path,
                handle,
            });
        }
        let exe_path = self
            .last_process
            .as_ref()
            .filter(|cached| cached.hwnd == hwnd && cached.pid == pid)
            .map_or_else(String::new, |cached| cached.path.clone());
        let next = ForegroundWindowInfo {
            hwnd,
            title,
            exe_path,
        };
        if next != self.last {
            self.last = next.clone();
            Some(next)
        } else {
            None
        }
    }

    pub fn current(&self) -> &ForegroundWindowInfo {
        &self.last
    }
}

const WM_FLOWSCALE_HOTKEY_TRIGGER: u32 = WM_APP + 1;

struct HookEntry {
    id: u64,
    binding: Mutex<HotkeyBinding>,
    key_held: AtomicBool,
    /// Last key-down of the bound key, in the hook events' clock (ms).
    last_down: AtomicU32,
    thread_id: AtomicU32,
    callback: Arc<dyn Fn() + Send + Sync>,
}

fn hook_entries() -> &'static Mutex<Vec<Arc<HookEntry>>> {
    static ENTRIES: OnceLock<Mutex<Vec<Arc<HookEntry>>>> = OnceLock::new();
    ENTRIES.get_or_init(|| Mutex::new(Vec::new()))
}

fn is_vk_down(vk: u16) -> bool {
    (unsafe { GetAsyncKeyState(i32::from(vk)) } as u16 & 0x8000) != 0
}

fn is_vk_down_u32(vk: u32) -> bool {
    u16::try_from(vk).ok().is_some_and(is_vk_down)
}

fn initial_key_held(binding: HotkeyBinding, is_down: impl Fn(u32) -> bool) -> bool {
    is_down(binding.vk)
}

/// Windows repeats a held key at most a second apart (its longest repeat delay).
const MAX_REPEAT_GAP_MS: u32 = 1_100;

/// Whether the bound key has stayed down since its last key-down. A program that swallows the key keeps it
/// "up" for Windows while it repeats, so a short gap counts as held too.
fn key_still_held(physically_down: bool, now_ms: u32, last_down_ms: u32) -> bool {
    physically_down || now_ms.wrapping_sub(last_down_ms) <= MAX_REPEAT_GAP_MS
}

/// Advances `key_held` for one hook event and returns `(next_held, should_trigger)`.
/// `binding_key_physically_down` is `key_still_held`, read before Windows applies this event.
fn step_hotkey_event(
    binding: HotkeyBinding,
    key_held: bool,
    is_down: bool,
    vk: u32,
    mods: (bool, bool, bool, bool),
    binding_key_physically_down: bool,
) -> (bool, bool) {
    // A lost key-up leaves `key_held` stuck true; clear it once the key is physically up.
    let held = key_held && binding_key_physically_down;
    if is_down {
        let (ctrl, alt, shift, win) = mods;
        if vk == binding.vk
            && ctrl == binding.ctrl
            && alt == binding.alt
            && shift == binding.shift
            && win == binding.win
        {
            return (true, !held);
        }
        (held, false)
    } else if vk == binding.vk || modifier_used_in_binding(&binding, vk) {
        (false, false)
    } else {
        (held, false)
    }
}

fn modifier_used_in_binding(b: &HotkeyBinding, vk: u32) -> bool {
    (b.ctrl
        && (vk == u32::from(VK_CONTROL.0)
            || vk == u32::from(VK_LCONTROL.0)
            || vk == u32::from(VK_RCONTROL.0)))
        || (b.alt
            && (vk == u32::from(VK_MENU.0)
                || vk == u32::from(VK_LMENU.0)
                || vk == u32::from(VK_RMENU.0)))
        || (b.shift
            && (vk == u32::from(VK_SHIFT.0)
                || vk == u32::from(VK_LSHIFT.0)
                || vk == u32::from(VK_RSHIFT.0)))
        || (b.win && (vk == u32::from(VK_LWIN.0) || vk == u32::from(VK_RWIN.0)))
}

unsafe extern "system" fn ll_keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 && lparam.0 != 0 {
        let kb = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
        let msg = wparam.0 as u32;
        let is_down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
        let is_up = msg == WM_KEYUP || msg == WM_SYSKEYUP;

        if is_down || is_up {
            let snapshot: Vec<Arc<HookEntry>> = { hook_entries().lock().unwrap().clone() };
            let mods = if is_down {
                (
                    is_vk_down(VK_CONTROL.0),
                    is_vk_down(VK_MENU.0),
                    is_vk_down(VK_SHIFT.0),
                    is_vk_down(VK_LWIN.0) || is_vk_down(VK_RWIN.0),
                )
            } else {
                (false, false, false, false)
            };

            for entry in &snapshot {
                let trigger = {
                    let guard = entry.binding.lock().unwrap();
                    let b = *guard;
                    let held = entry.key_held.load(Ordering::SeqCst);
                    let physically_down = held
                        && key_still_held(
                            is_vk_down_u32(b.vk),
                            kb.time,
                            entry.last_down.load(Ordering::SeqCst),
                        );
                    let (next_held, trigger) =
                        step_hotkey_event(b, held, is_down, kb.vkCode, mods, physically_down);
                    entry.key_held.store(next_held, Ordering::SeqCst);
                    if is_down && kb.vkCode == b.vk {
                        entry.last_down.store(kb.time, Ordering::SeqCst);
                    }
                    trigger
                };
                if trigger {
                    let tid = entry.thread_id.load(Ordering::Acquire);
                    if tid != 0 {
                        let _ = PostThreadMessageW(
                            tid,
                            WM_FLOWSCALE_HOTKEY_TRIGGER,
                            WPARAM(entry.id as usize),
                            LPARAM(0),
                        );
                    }
                }
            }
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

/// RAII global low-level keyboard hotkey hook (`WH_KEYBOARD_LL`) supporting key-hold debounce
/// and live dynamic hotkey updates.
pub struct GlobalHotkeyHook {
    entry: Arc<HookEntry>,
    thread_id: Arc<AtomicU32>,
    thread: Option<JoinHandle<()>>,
}

struct HookRegistryGuard(Option<u64>);

impl HookRegistryGuard {
    fn disarm(&mut self) {
        self.0 = None;
    }
}

impl Drop for HookRegistryGuard {
    fn drop(&mut self) {
        if let Some(id) = self.0.take() {
            hook_entries().lock().unwrap().retain(|item| item.id != id);
        }
    }
}

impl GlobalHotkeyHook {
    /// Installs the global `WH_KEYBOARD_LL` hook on a dedicated message-loop thread.
    pub fn start(
        binding: HotkeyBinding,
        on_trigger: impl Fn() + Send + Sync + 'static,
    ) -> Result<Self, String> {
        Self::start_with_spawn(binding, on_trigger, |run| {
            thread::Builder::new()
                .name("flowscale-hotkey".into())
                .spawn(run)
        })
    }

    fn start_with_spawn(
        binding: HotkeyBinding,
        on_trigger: impl Fn() + Send + Sync + 'static,
        spawn_fn: impl FnOnce(Box<dyn FnOnce() + Send>) -> std::io::Result<JoinHandle<()>>,
    ) -> Result<Self, String> {
        Self::start_with_spawn_timeout(binding, on_trigger, Duration::from_secs(2), spawn_fn)
    }

    fn start_with_spawn_timeout(
        binding: HotkeyBinding,
        on_trigger: impl Fn() + Send + Sync + 'static,
        timeout: Duration,
        spawn_fn: impl FnOnce(Box<dyn FnOnce() + Send>) -> std::io::Result<JoinHandle<()>>,
    ) -> Result<Self, String> {
        static NEXT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let entry = Arc::new(HookEntry {
            id,
            binding: Mutex::new(binding),
            key_held: AtomicBool::new(initial_key_held(binding, is_vk_down_u32)),
            last_down: AtomicU32::new(0),
            thread_id: AtomicU32::new(0),
            callback: Arc::new(on_trigger),
        });
        {
            hook_entries().lock().unwrap().push(Arc::clone(&entry));
        }
        let mut reg_guard = HookRegistryGuard(Some(id));

        let thread_id = Arc::new(AtomicU32::new(0));
        let cancel_startup = Arc::new(AtomicBool::new(false));
        let cancel_for_thread = Arc::clone(&cancel_startup);
        let tid_clone = Arc::clone(&thread_id);
        let entry_for_thread = Arc::clone(&entry);
        let (tx, rx) = mpsc::channel::<Result<(), String>>();

        let handle = spawn_fn(Box::new(move || {
            if cancel_for_thread.load(Ordering::Acquire) {
                return;
            }
            let tid = unsafe { GetCurrentThreadId() };
            // Ensure this thread's Win32 message queue exists before signaling readiness so
            // early PostThreadMessageW calls from the hook or Drop never fail.
            let mut init_msg = MSG::default();
            unsafe {
                let _ = PeekMessageW(&mut init_msg, None, WM_USER, WM_USER, PM_NOREMOVE);
            }
            entry_for_thread.thread_id.store(tid, Ordering::Release);
            tid_clone.store(tid, Ordering::SeqCst);

            let hook =
                unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(ll_keyboard_proc), None, 0) };
            match hook {
                Ok(hhook) => {
                    if cancel_for_thread.load(Ordering::Acquire) || tx.send(Ok(())).is_err() {
                        unsafe {
                            let _ = UnhookWindowsHookEx(hhook);
                        }
                        return;
                    }
                    let mut msg = MSG::default();
                    while unsafe { GetMessageW(&mut msg, None, 0, 0) }.as_bool() {
                        if msg.message == WM_FLOWSCALE_HOTKEY_TRIGGER && msg.hwnd.is_invalid() {
                            let target_id = msg.wParam.0 as u64;
                            let cb = hook_entries()
                                .lock()
                                .unwrap()
                                .iter()
                                .find(|item| item.id == target_id)
                                .map(|item| Arc::clone(&item.callback));
                            if let Some(cb) = cb {
                                cb();
                            }
                            continue;
                        }
                        unsafe {
                            let _ = TranslateMessage(&msg);
                            DispatchMessageW(&msg);
                        }
                    }
                    unsafe {
                        let _ = UnhookWindowsHookEx(hhook);
                    }
                }
                Err(e) => {
                    let _ = tx.send(Err(format!("SetWindowsHookExW failed: {e}")));
                }
            }
        }))
        .map_err(|e| format!("failed to spawn hotkey thread: {e}"))?;

        match rx.recv_timeout(timeout) {
            Ok(Ok(())) => {
                reg_guard.disarm();
                Ok(Self {
                    entry,
                    thread_id,
                    thread: Some(handle),
                })
            }
            Ok(Err(e)) => {
                let _ = handle.join();
                Err(e)
            }
            Err(e) => {
                cancel_startup.store(true, Ordering::Release);
                drop(handle);
                Err(format!("hotkey thread startup aborted: {e}"))
            }
        }
    }

    /// Dynamically updates the active hotkey binding without reinstalling the Win32 hook.
    pub fn update_hotkey(&self, binding: HotkeyBinding) {
        let mut guard = self.entry.binding.lock().unwrap();
        *guard = binding;
        self.entry
            .key_held
            .store(initial_key_held(binding, is_vk_down_u32), Ordering::SeqCst);
    }

    pub fn binding(&self) -> HotkeyBinding {
        *self.entry.binding.lock().unwrap()
    }
}

impl Drop for GlobalHotkeyHook {
    fn drop(&mut self) {
        hook_entries()
            .lock()
            .unwrap()
            .retain(|item| item.id != self.entry.id);
        let tid = self.thread_id.load(Ordering::SeqCst);
        if tid != 0 {
            unsafe {
                let _ = PostThreadMessageW(tid, WM_QUIT, WPARAM(0), LPARAM(0));
            }
        }
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}

/// Tests that register hooks take turns: `hook_entries` is process-wide and one test counts it.
#[cfg(test)]
pub(crate) fn registry_test_lock() -> std::sync::MutexGuard<'static, ()> {
    static TURN: Mutex<()> = Mutex::new(());
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawn_failure_cleans_up_registry_and_callback() {
        let _turn = registry_test_lock();
        let sentinel = Arc::new(());
        let weak = Arc::downgrade(&sentinel);
        let before = hook_entries().lock().unwrap().len();

        let res = GlobalHotkeyHook::start_with_spawn(
            HotkeyBinding::default(),
            move || {
                let _keep = &sentinel;
            },
            |_| Err(std::io::Error::other("simulated spawn failure")),
        );
        assert!(res.is_err());
        assert_eq!(hook_entries().lock().unwrap().len(), before);
        assert!(
            weak.upgrade().is_none(),
            "callback state leaked in hook_entries"
        );
    }

    #[test]
    fn executable_cache_misses_when_window_or_process_identity_changes() {
        assert!(cached_identity_matches(10, 20, 10, 20, true));
        assert!(!cached_identity_matches(10, 20, 11, 20, true));
        assert!(!cached_identity_matches(10, 20, 10, 21, true));
        assert!(!cached_identity_matches(10, 20, 10, 20, false));
    }

    #[test]
    fn delayed_hotkey_startup_returns_within_timeout_and_cleans_registry() {
        let _turn = registry_test_lock();
        let binding = HotkeyBinding {
            vk: u32::MAX,
            ..HotkeyBinding::default()
        };
        let started = std::time::Instant::now();
        let result = GlobalHotkeyHook::start_with_spawn_timeout(
            binding,
            || {},
            Duration::from_millis(30),
            |run| {
                thread::Builder::new().spawn(move || {
                    thread::sleep(Duration::from_millis(100));
                    run();
                })
            },
        );
        assert!(result.is_err());
        assert!(started.elapsed() < Duration::from_millis(80));
        thread::sleep(Duration::from_millis(110));
        assert!(hook_entries().lock().unwrap().iter().all(|entry| entry
            .binding
            .lock()
            .unwrap()
            .vk
            != binding.vk));
    }

    #[test]
    fn numpad_operator_keys_roundtrip_vk_and_name() {
        let cases = [
            ("NumpadMultiply", 0x6Au32),
            ("NumpadAdd", 0x6B),
            ("NumpadSubtract", 0x6D),
            ("NumpadDecimal", 0x6E),
            ("NumpadDivide", 0x6F),
        ];
        for (name, vk) in cases {
            assert_eq!(key_name_to_vk(name), Some(vk), "{name}");
            assert_eq!(key_name_to_vk(&name.to_ascii_lowercase()), Some(vk));
            assert_eq!(vk_to_key_name(vk), name);
        }
    }

    #[test]
    fn lost_key_up_recovers_while_autorepeat_stays_suppressed() {
        let binding = HotkeyBinding::default();
        let mods = (true, true, false, false);

        // Initial press: GetAsyncKeyState still reports the key up inside WH_KEYBOARD_LL.
        let (held, trigger) = step_hotkey_event(binding, false, true, binding.vk, mods, false);
        assert_eq!((held, trigger), (true, true));

        // Auto-repeat while physically held must not re-fire.
        let (held, trigger) = step_hotkey_event(binding, held, true, binding.vk, mods, true);
        assert_eq!((held, trigger), (true, false));

        // Lost key-up (e.g. UAC/Win+L): next fresh press sees the key physically up and fires.
        let (held, trigger) = step_hotkey_event(binding, held, true, binding.vk, mods, false);
        assert_eq!((held, trigger), (true, true));

        // Subsequent auto-repeat stays suppressed, and normal key-up clears held state.
        let (held, trigger) = step_hotkey_event(binding, held, true, binding.vk, mods, true);
        assert_eq!((held, trigger), (true, false));
        let (held, trigger) = step_hotkey_event(binding, held, false, binding.vk, mods, true);
        assert_eq!((held, trigger), (false, false));
    }

    #[test]
    fn rebind_while_new_key_is_held_suppresses_immediate_autorepeat() {
        let binding = HotkeyBinding {
            vk: 0x79,
            ctrl: false,
            alt: false,
            shift: false,
            win: false,
        };
        let mods = (false, false, false, false);

        let held = initial_key_held(binding, |vk| vk == 0x79);
        assert!(held);
        // Auto-repeat right after rebinding must not trigger immediately.
        let (held, trigger) = step_hotkey_event(binding, held, true, binding.vk, mods, true);
        assert_eq!((held, trigger), (true, false));
        // After releasing and pressing again, the new binding fires.
        let (held, trigger) = step_hotkey_event(binding, held, false, binding.vk, mods, true);
        assert_eq!((held, trigger), (false, false));
        let (held, trigger) = step_hotkey_event(binding, held, true, binding.vk, mods, false);
        assert_eq!((held, trigger), (true, true));

        assert!(!initial_key_held(binding, |_| false));
    }

    #[test]
    fn a_hotkey_swallowed_by_another_program_fires_once_per_press() {
        let binding = HotkeyBinding::default();
        let mods = (true, true, false, false);
        let (mut held, mut last_down, mut fired) = (false, 0, Vec::new());
        // Held from 10.0 s (first repeat after the longest delay), pressed again at 20.0 s.
        for now in [10_000, 11_000, 11_033, 11_066, 20_000] {
            let still_held = held && key_still_held(false, now, last_down);
            let (next, trigger) =
                step_hotkey_event(binding, held, true, binding.vk, mods, still_held);
            (held, last_down) = (next, now);
            if trigger {
                fired.push(now);
            }
        }
        assert_eq!(fired, [10_000, 20_000]);
    }
}
