#![cfg_attr(not(test), windows_subsystem = "windows")]

mod bench;
mod bridge;
mod configs;
mod resources;

use configs::{ConfigAction, ConfigLibrary, PortableConfig};
use resources::ProcessResourceSampler;
mod win_host;

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::ffi::c_void;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use bridge::{
    apply_ui_settings, collect_hardware_info, config_ini_path, engine_config_to_ui,
    load_engine_config, load_engine_config_checked, profile_to_ui, settings_to_ui,
    slugify_profile_id, telemetry_to_ui, ui_to_engine_config, ui_to_game_profile, ui_to_hotkey,
    validate_ui_profile, validate_ui_theme, AutoScaleAction, AutoScaleTracker, HostEvent,
    PickedPathPayload, ProfileUpsertedPayload, StateSyncPayload, ToastPayload, UiCommand,
    UiHardwareInfo, UiScalingProfile, UiTelemetryState,
};
use flowscale_config::{
    get_windows_startup, import_lossless_default_xml, import_lossless_settings_xml_path,
    set_windows_startup, AppSettings, EngineConfig, GameProfile, ThemeMode,
};
use flowscale_core::{set_windows_gpu_preference, EngineRuntime};
use flowscale_overlay::get_foreground_window;
use flowscale_overlay::hotkey::{
    get_window_title_and_exe, ForegroundProcessWatcher, GlobalHotkeyHook, HotkeyBinding,
};
use webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_PROCESS_FAILED_KIND;
use win_host::{
    decide_process_failed_action, enable_dpi_awareness, load_app_icon, open_external_url,
    pick_file_dialog, relaunch_current_exe_as_admin, restore_window_message_id,
    set_dwm_window_theme, should_hide_to_tray, show_error_box, show_tray_context_menu,
    taskbar_created_message_id, to_wide_null, webview_should_be_visible, HostWebView,
    ProcessFailedAction, SingleInstanceGuard, TrayIcon, TRAY_CMD_EXIT, TRAY_CMD_SHOW,
    TRAY_CMD_TOGGLE_SCALE, WINDOW_CLASS_NAME,
};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::System::Com::{
    CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_MULTITHREADED,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    ChangeWindowMessageFilterEx, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
    GetMessageW, GetWindowLongPtrW, GetWindowRect, IsIconic, IsWindow, IsWindowVisible, IsZoomed,
    KillTimer, LoadCursorW, PostMessageW, PostQuitMessage, RegisterClassExW, SetForegroundWindow,
    SetTimer, SetWindowLongPtrW, ShowWindow, TranslateMessage, CW_USEDEFAULT, GWLP_USERDATA, HICON,
    ICON_BIG, ICON_SMALL, IDC_ARROW, MSG, MSGFLT_ALLOW, SIZE_MAXIMIZED, SIZE_MINIMIZED, SW_HIDE,
    SW_RESTORE, SW_SHOW, SW_SHOWMAXIMIZED, WM_APP, WM_CLOSE, WM_CONTEXTMENU, WM_DESTROY,
    WM_DISPLAYCHANGE, WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_RBUTTONUP, WM_SETICON, WM_SETTINGCHANGE,
    WM_SHOWWINDOW, WM_SIZE, WM_TIMER, WNDCLASSEXW, WS_OVERLAPPEDWINDOW,
};

const APP_STARTUP_NAME: &str = "FlowScale";
const TIMER_ID: usize = 1;
const TIMER_INTERVAL_MS: u32 = 200;
const IPC_BATCH_LIMIT: usize = 32;

const WM_APP_TRAY: u32 = WM_APP + 1;
const WM_APP_HOTKEY: u32 = WM_APP + 2;
const WM_APP_IPC: u32 = WM_APP + 3;
const WM_APP_ENGINE_COMPLETE: u32 = WM_APP + 4;
const WM_APP_WEBVIEW_FAILED: u32 = WM_APP + 5;

enum PersistenceJob {
    #[cfg(test)]
    Pause(mpsc::Sender<()>, mpsc::Receiver<()>),
    Settings(
        PathBuf,
        AppSettings,
        Option<(String, String, Box<UiScalingProfile>)>,
    ),
    EngineConfig(PathBuf, EngineConfig),
    CommitEngineConfig(PathBuf, EngineConfig, mpsc::Sender<Result<(), String>>),
    CommitSettings(PathBuf, Box<AppSettings>, mpsc::Sender<Result<(), String>>),
    Flush(mpsc::Sender<()>),
    Stop,
}

struct ProfileSaveResult {
    id: String,
    revision: String,
    profile: Result<UiScalingProfile, String>,
}

struct PersistenceWorker {
    sender: mpsc::Sender<PersistenceJob>,
    errors: mpsc::Receiver<String>,
    profile_results: mpsc::Receiver<ProfileSaveResult>,
    thread: Option<JoinHandle<()>>,
}

impl PersistenceWorker {
    fn new() -> Self {
        let (sender, jobs) = mpsc::channel();
        let (error_tx, errors) = mpsc::channel();
        let (profile_tx, profile_results) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("flowscale-persistence".into())
            .spawn(move || {
                while let Ok(job) = jobs.recv() {
                    let result = match job {
                        #[cfg(test)]
                        PersistenceJob::Pause(started, release) => {
                            let _ = started.send(());
                            let _ = release.recv();
                            continue;
                        }
                        PersistenceJob::Settings(path, settings, ack) => {
                            let result = settings.save_to_path(path);
                            if let Some((id, revision, profile)) = ack {
                                let profile = result.map(|()| *profile);
                                let _ = profile_tx.send(ProfileSaveResult {
                                    id,
                                    revision,
                                    profile,
                                });
                                continue;
                            }
                            result
                        }
                        PersistenceJob::EngineConfig(path, config) => config
                            .save_to_file(path)
                            .map_err(|e| format!("failed to write config.ini: {e}")),
                        PersistenceJob::CommitEngineConfig(path, config, done) => {
                            let _ = done.send(
                                config
                                    .save_to_file(path)
                                    .map_err(|e| format!("failed to write config.ini: {e}")),
                            );
                            continue;
                        }
                        PersistenceJob::CommitSettings(path, settings, done) => {
                            let _ = done.send(settings.save_to_path(path));
                            continue;
                        }
                        PersistenceJob::Flush(done) => {
                            let _ = done.send(());
                            continue;
                        }
                        PersistenceJob::Stop => break,
                    };
                    if let Err(error) = result {
                        let _ = error_tx.send(error);
                    }
                }
            })
            .expect("failed to start settings persistence worker");
        Self {
            sender,
            errors,
            profile_results,
            thread: Some(worker),
        }
    }

    fn commit_settings(&self, settings: AppSettings) -> Result<(), String> {
        let (done, result) = mpsc::channel();
        self.sender.send(PersistenceJob::CommitSettings(
            AppSettings::default_settings_path(), Box::new(settings), done,
        )).map_err(|_| "Settings persistence worker stopped.".to_owned())?;
        result.recv().map_err(|_| "Settings persistence worker stopped.".to_owned())?
    }

    fn save_settings(&self, settings: AppSettings) -> Result<(), String> {
        self.sender
            .send(PersistenceJob::Settings(
                AppSettings::default_settings_path(),
                settings,
                None,
            ))
            .map_err(|e| format!("settings persistence worker stopped: {e}"))
    }

    fn save_profile(
        &self,
        settings: AppSettings,
        profile: UiScalingProfile,
        revision: String,
    ) -> Result<(), String> {
        self.sender
            .send(PersistenceJob::Settings(
                AppSettings::default_settings_path(),
                settings,
                Some((profile.id.clone(), revision, Box::new(profile))),
            ))
            .map_err(|e| format!("settings persistence worker stopped: {e}"))
    }

    fn save_engine_config(&self, config: EngineConfig) -> Result<(), String> {
        self.sender
            .send(PersistenceJob::EngineConfig(config_ini_path(), config))
            .map_err(|e| format!("settings persistence worker stopped: {e}"))
    }

    fn commit_engine_config_at(&self, path: PathBuf, config: EngineConfig) -> Result<(), String> {
        let (done, result) = mpsc::channel();
        self.sender
            .send(PersistenceJob::CommitEngineConfig(path, config, done))
            .map_err(|_| "Settings persistence worker stopped.".to_owned())?;
        result
            .recv()
            .map_err(|_| "Settings persistence worker stopped.".to_owned())?
    }

    fn commit_engine_config(&self, config: EngineConfig) -> Result<(), String> {
        self.commit_engine_config_at(config_ini_path(), config)
    }

    fn flush(&self) -> Result<(), String> {
        let (done, flushed) = mpsc::channel();
        self.sender
            .send(PersistenceJob::Flush(done))
            .map_err(|e| format!("settings persistence worker stopped: {e}"))?;
        flushed
            .recv()
            .map_err(|e| format!("settings persistence flush failed: {e}"))
    }

    fn take_errors(&self) -> impl Iterator<Item = String> + '_ {
        self.errors.try_iter()
    }

    fn take_profile_results(&self) -> Vec<ProfileSaveResult> {
        self.profile_results.try_iter().collect()
    }
}

impl Drop for PersistenceWorker {
    fn drop(&mut self) {
        let _ = self.sender.send(PersistenceJob::Stop);
        if let Some(worker) = self.thread.take() {
            let _ = worker.join();
        }
    }
}

fn with_runtime<R>(
    runtime: &Mutex<EngineRuntime>,
    f: impl FnOnce(&EngineRuntime) -> R,
) -> Option<R> {
    runtime.try_lock().ok().map(|runtime| f(&runtime))
}

fn with_runtime_mut<R>(
    runtime: &Mutex<EngineRuntime>,
    f: impl FnOnce(&mut EngineRuntime) -> R,
) -> Option<R> {
    runtime.try_lock().ok().map(|mut runtime| f(&mut runtime))
}

fn defer_stop_if_busy(engine_busy: bool, pending_stop: &mut bool) -> bool {
    if engine_busy {
        *pending_stop = true;
        true
    } else {
        false
    }
}

fn take_ipc_batch(queue: &mut VecDeque<String>) -> Vec<String> {
    (0..IPC_BATCH_LIMIT)
        .filter_map(|_| queue.pop_front())
        .collect()
}

fn malformed_profile_revision(raw: &str) -> Option<(String, String)> {
    let value: serde_json::Value = serde_json::from_str(raw).ok()?;
    if value.get("type")?.as_str()? != "upsert_profile" {
        return None;
    }
    let payload = value.get("payload")?;
    let id = payload.get("id")?.as_str()?;
    let revision = payload.get("client_revision")?.as_str()?;
    (!id.is_empty() && id.len() <= 128 && !revision.is_empty() && revision.len() <= 64)
        .then(|| (id.to_owned(), revision.to_owned()))
}

/// Installs a fresh hotkey hook before dropping the previous one; keeps the old hook on error.
fn replace_hotkey_hook<H, E>(
    slot: &mut Option<H>,
    install: impl FnOnce() -> Result<H, E>,
) -> Result<(), E> {
    let fresh = install()?;
    drop(slot.replace(fresh));
    Ok(())
}

/// Checks single-instance ownership before elevating; releases before UAC and re-acquires on cancel.
fn acquire_instance_and_maybe_elevate<G>(
    should_elevate: bool,
    mut acquire: impl FnMut() -> Result<Option<G>, String>,
    release: impl FnOnce(G),
    relaunch: impl FnOnce() -> Result<(), String>,
) -> Option<G> {
    let guard = acquire().ok().flatten()?;
    if !should_elevate {
        return Some(guard);
    }
    release(guard);
    if relaunch().is_ok() {
        return None;
    }
    acquire().ok().flatten()
}

struct PendingProfileState {
    last_saved: Option<GameProfile>,
    latest_revision: String,
    in_flight: VecDeque<(String, GameProfile)>,
}

#[derive(Default)]
struct ProfileSaveTracker {
    pending: HashMap<String, PendingProfileState>,
}

impl ProfileSaveTracker {
    fn begin(
        &mut self,
        id: &str,
        revision: String,
        previous: Option<GameProfile>,
        next: GameProfile,
    ) {
        let entry = self
            .pending
            .entry(id.to_owned())
            .or_insert_with(|| PendingProfileState {
                last_saved: previous,
                latest_revision: revision.clone(),
                in_flight: VecDeque::new(),
            });
        entry.latest_revision = revision.clone();
        entry.in_flight.push_back((revision, next));
    }

    fn finish(&mut self, id: &str, revision: &str, ok: bool, settings: &mut AppSettings) -> bool {
        let Some(entry) = self.pending.get_mut(id) else {
            return false;
        };
        let saved_profile = entry
            .in_flight
            .iter()
            .position(|(rev, _)| rev == revision)
            .and_then(|idx| entry.in_flight.remove(idx))
            .map(|(_, profile)| profile);
        if ok {
            if let Some(profile) = saved_profile {
                entry.last_saved = Some(profile);
            }
            if entry.latest_revision == revision && entry.in_flight.is_empty() {
                self.pending.remove(id);
            }
            return false;
        }
        // Keep the newer optimistic state if another edit superseded this failed revision.
        if entry.latest_revision != revision || !entry.in_flight.is_empty() {
            return false;
        }
        let restore = self.pending.remove(id).and_then(|state| state.last_saved);
        match restore {
            Some(prev) => {
                if let Some(slot) = settings.profiles.iter_mut().find(|p| p.id == id) {
                    *slot = prev;
                } else {
                    settings.profiles.push(prev);
                }
            }
            None => settings.profiles.retain(|p| p.id != id),
        }
        settings.ensure_default_profile();
        true
    }

    fn clear_profile(&mut self, id: &str) {
        self.pending.remove(id);
    }

    fn clear_all(&mut self) {
        self.pending.clear();
    }
}

fn apply_engine_config_reset(
    engine_config: &mut EngineConfig,
    load_error: &mut Option<String>,
    write: impl FnOnce(EngineConfig) -> Result<(), String>,
) -> Result<EngineConfig, String> {
    let def = EngineConfig::default();
    write(def.clone())?;
    *engine_config = def.clone();
    *load_error = None;
    Ok(def)
}

struct AppController {
    hwnd: HWND,
    restore_msg: u32,
    taskbar_created_msg: u32,
    settings: AppSettings,
    settings_load_error: Option<String>,
    profile_saves: ProfileSaveTracker,
    persistence: PersistenceWorker,
    engine_config: EngineConfig,
    engine_config_load_error: Option<String>,
    hardware: UiHardwareInfo,
    hardware_dirty: bool,
    runtime: Arc<Mutex<EngineRuntime>>,
    engine_busy: bool,
    stop_after_engine_start: bool,
    pending_runtime_profile: Option<GameProfile>,
    pending_runtime_config: Option<EngineConfig>,
    pending_resource_allowance: bool,
    pending_activation: Option<(isize, bool)>,
    shutting_down: Arc<AtomicBool>,
    shutdown_complete: Arc<AtomicBool>,
    fg_watcher: ForegroundProcessWatcher,
    auto_scaler: AutoScaleTracker,
    hotkey_hook: Option<GlobalHotkeyHook>,
    hotkey_error: Option<String>,
    tray: Option<TrayIcon>,
    webview: Option<HostWebView>,
    webview_recoveries: Vec<Instant>,
    webview_recreating: bool,
    ipc_queue: Rc<RefCell<VecDeque<String>>>,
    last_telemetry: Option<UiTelemetryState>,
    resources: RefCell<ProcessResourceSampler>,
    last_error: Option<String>,
    last_tray_tooltip: String,
    last_external_hwnd: isize,
    single_instance: Option<SingleInstanceGuard>,
    force_exit: bool,
}

impl AppController {
    fn install_hotkey_hook(hwnd: HWND, binding: HotkeyBinding) -> Result<GlobalHotkeyHook, String> {
        let hwnd_raw = hwnd.0 as isize;
        GlobalHotkeyHook::start(binding, move || unsafe {
            let target = HWND(hwnd_raw as *mut c_void);
            let _ = PostMessageW(Some(target), WM_APP_HOTKEY, WPARAM(0), LPARAM(0));
        })
    }

    fn new(
        hwnd: HWND,
        restore_msg: u32,
        taskbar_created_msg: u32,
        single_instance: SingleInstanceGuard,
    ) -> Self {
        let settings_path = AppSettings::default_settings_path();
        let is_first_run = !settings_path.exists();
        let (mut settings, settings_load_error) =
            AppSettings::load_or_default_checked_at(&settings_path);
        settings.start_at_windows_startup = get_windows_startup(APP_STARTUP_NAME);
        let hardware = collect_hardware_info();
        if is_first_run {
            if let Some(def) = settings.profiles.iter_mut().find(|p| p.id == "default") {
                def.preferred_gpu_id = -1;
                def.output_display_id = -1;
                // Existing settings are never rewritten; only a fresh install starts light.
                if bridge::only_integrated_gpus(&hardware.adapters) {
                    def.apply_low_end_defaults();
                }
            }
        }

        let (engine_config, engine_config_load_error) = load_engine_config_checked();

        let mut runtime = EngineRuntime::new();
        let _ = runtime.init(None);
        runtime.apply_engine_config(engine_config.clone());
        runtime.apply_resource_allowance(settings.vram_budget_mb, settings.cpu_allowance);
        if let Some(selected) = Self::find_selected_profile(&settings) {
            runtime.apply_game_profile(selected);
        }

        let hotkey_binding = HotkeyBinding {
            vk: settings.hotkey.vk,
            ctrl: settings.hotkey.ctrl,
            alt: settings.hotkey.alt,
            shift: settings.hotkey.shift,
            win: settings.hotkey.win,
        };
        let (hotkey_hook, hotkey_error) = match Self::install_hotkey_hook(hwnd, hotkey_binding) {
            Ok(hook) => (Some(hook), None),
            Err(e) => {
                let msg = format!("Global hotkey hook failed: {e}");
                eprintln!("{msg}");
                (None, Some(msg))
            }
        };

        let tray = Some(TrayIcon::new(hwnd, WM_APP_TRAY, "FlowScale - Idle"));

        Self {
            hwnd,
            restore_msg,
            taskbar_created_msg,
            settings,
            settings_load_error,
            profile_saves: ProfileSaveTracker::default(),
            persistence: PersistenceWorker::new(),
            engine_config,
            engine_config_load_error,
            hardware,
            hardware_dirty: false,
            runtime: Arc::new(Mutex::new(runtime)),
            engine_busy: false,
            stop_after_engine_start: false,
            pending_runtime_profile: None,
            pending_runtime_config: None,
            pending_resource_allowance: false,
            pending_activation: None,
            shutting_down: Arc::new(AtomicBool::new(false)),
            shutdown_complete: Arc::new(AtomicBool::new(false)),
            fg_watcher: ForegroundProcessWatcher::new(),
            auto_scaler: AutoScaleTracker::default(),
            hotkey_hook,
            hotkey_error,
            tray,
            webview: None,
            webview_recoveries: Vec::new(),
            webview_recreating: false,
            ipc_queue: Rc::new(RefCell::new(VecDeque::new())),
            last_telemetry: None,
            resources: RefCell::new(ProcessResourceSampler::new()),
            last_error: None,
            last_tray_tooltip: "FlowScale - Idle".to_owned(),
            last_external_hwnd: 0,
            single_instance: Some(single_instance),
            force_exit: false,
        }
    }

    fn tray_active(&self) -> bool {
        self.tray.as_ref().is_some_and(TrayIcon::is_active)
    }

    fn apply_runtime_profile(&mut self, profile: &GameProfile) {
        if with_runtime_mut(&self.runtime, |runtime| runtime.apply_game_profile(profile)).is_none()
        {
            self.pending_runtime_profile = Some(profile.clone());
        }
    }

    fn apply_runtime_config(&mut self, config: EngineConfig) {
        if with_runtime_mut(&self.runtime, |runtime| {
            runtime.apply_engine_config(config.clone())
        })
        .is_none()
        {
            self.pending_runtime_config = Some(config);
        }
    }

    fn runtime_is_active(&self) -> bool {
        with_runtime(&self.runtime, EngineRuntime::is_active).unwrap_or(self.engine_busy)
    }

    fn activate_async(&mut self, hwnd: isize, profile: &GameProfile, auto_scale: bool) {
        if self.engine_busy {
            return;
        }
        self.apply_runtime_config(self.engine_config.clone());
        self.apply_runtime_profile(profile);
        let runtime = Arc::clone(&self.runtime);
        let shutting_down = Arc::clone(&self.shutting_down);
        let target_hwnd = self.hwnd.0 as isize;
        self.engine_busy = true;
        self.pending_activation = Some((hwnd, auto_scale));
        let spawn = thread::Builder::new()
            .name("FlowScale activation".to_owned())
            .spawn(move || {
                let com_initialized = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() };
                let result = if !com_initialized {
                    2
                } else if runtime
                    .lock()
                    .map(|mut runtime| runtime.activate(hwnd))
                    .unwrap_or(false)
                {
                    1
                } else {
                    0
                };
                let posted = unsafe {
                    PostMessageW(
                        Some(HWND(target_hwnd as *mut c_void)),
                        WM_APP_ENGINE_COMPLETE,
                        WPARAM(result),
                        LPARAM(0),
                    )
                    .is_ok()
                };
                if !posted || shutting_down.load(Ordering::Acquire) {
                    if let Ok(mut runtime) = runtime.lock() {
                        runtime.stop_session();
                    }
                }
                if com_initialized {
                    unsafe { CoUninitialize() };
                }
            });
        if let Err(error) = spawn {
            self.engine_busy = false;
            self.pending_activation = None;
            self.last_error = Some(format!("Failed to start scaling worker: {error}"));
            self.sync_telemetry(true);
        } else if !auto_scale {
            self.toast("info", "Starting scaling session...");
        }
    }

    fn stop_async(&mut self) {
        if defer_stop_if_busy(self.engine_busy, &mut self.stop_after_engine_start) {
            return;
        }
        let runtime = Arc::clone(&self.runtime);
        let target_hwnd = self.hwnd.0 as isize;
        self.engine_busy = true;
        if let Err(error) = thread::Builder::new()
            .name("FlowScale stop".to_owned())
            .spawn(move || {
                if let Ok(mut runtime) = runtime.lock() {
                    runtime.stop_session();
                }
                let _ = unsafe {
                    PostMessageW(
                        Some(HWND(target_hwnd as *mut c_void)),
                        WM_APP_ENGINE_COMPLETE,
                        WPARAM(0),
                        LPARAM(0),
                    )
                };
            })
        {
            self.engine_busy = false;
            self.last_error = Some(format!("Failed to start stop worker: {error}"));
            self.sync_telemetry(true);
        }
    }

    fn apply_pending_runtime_settings(&mut self) {
        if self.pending_runtime_profile.is_none()
            && self.pending_runtime_config.is_none()
            && !self.pending_resource_allowance
        {
            return;
        }
        if let Ok(mut runtime) = self.runtime.try_lock() {
            if let Some(config) = self.pending_runtime_config.take() {
                runtime.apply_engine_config(config);
            }
            if let Some(profile) = self.pending_runtime_profile.take() {
                runtime.apply_game_profile(&profile);
            }
            if std::mem::take(&mut self.pending_resource_allowance) {
                runtime.apply_resource_allowance(self.settings.vram_budget_mb, self.settings.cpu_allowance);
            }
        }
    }

    fn finish_activation(&mut self, result: usize) {
        self.engine_busy = false;
        if self.stop_after_engine_start {
            self.stop_after_engine_start = false;
            self.pending_activation = None;
            self.stop_async();
            return;
        }
        self.apply_pending_runtime_settings();
        let activated = result == 1;
        if let Some((hwnd, auto_scale)) = self.pending_activation.take() {
            if activated {
                self.auto_scaler.suppress_hwnd(hwnd);
            } else if auto_scale {
                self.auto_scaler.record_failure(hwnd, Instant::now());
                let message = if result == 2 {
                    "Failed to initialize COM for the scaling worker."
                } else {
                    "Auto-scale activation failed."
                };
                self.last_error = Some(message.to_owned());
                self.toast("error", message);
            } else {
                let message = if result == 2 {
                    "Failed to initialize COM for the scaling worker."
                } else {
                    "Failed to start scaling session for the foreground window."
                };
                self.last_error = Some(message.to_owned());
                self.toast("error", message);
            }
        }
        self.sync_telemetry(true);
    }

    fn apply_hotkey_binding(&mut self) -> bool {
        let binding = HotkeyBinding {
            vk: self.settings.hotkey.vk,
            ctrl: self.settings.hotkey.ctrl,
            alt: self.settings.hotkey.alt,
            shift: self.settings.hotkey.shift,
            win: self.settings.hotkey.win,
        };
        let hwnd = self.hwnd;
        // Reinstall a fresh hook so saving recovers if Windows silently unhooked a slow hook.
        match replace_hotkey_hook(&mut self.hotkey_hook, || {
            Self::install_hotkey_hook(hwnd, binding)
        }) {
            Ok(()) => {
                self.hotkey_error = None;
                self.sync_telemetry(true);
                true
            }
            Err(e) => {
                let msg = format!("Global hotkey hook failed: {e}");
                eprintln!("{msg}");
                self.hotkey_error = Some(msg.clone());
                self.toast("error", msg);
                self.sync_telemetry(true);
                false
            }
        }
    }

    /// Keeps the old hotkey, which still works, when the new one cannot be installed.
    fn change_hotkey(&mut self, hotkey: flowscale_config::HotkeyConfig) -> bool {
        let old = std::mem::replace(&mut self.settings.hotkey, hotkey);
        let installed = self.apply_hotkey_binding();
        if !installed {
            self.settings.hotkey = old;
        }
        installed
    }

    fn find_selected_profile(settings: &AppSettings) -> Option<&GameProfile> {
        settings
            .profiles
            .iter()
            .find(|p| p.id == settings.selected_profile_id)
            .or_else(|| settings.profiles.first())
    }

    fn create_webview(
        hwnd: HWND,
        theme: ThemeMode,
        ipc_queue: Rc<RefCell<VecDeque<String>>>,
    ) -> Result<HostWebView, String> {
        let hwnd_raw = hwnd.0 as isize;
        HostWebView::create(
            hwnd,
            theme,
            Rc::new(move |json| {
                ipc_queue.borrow_mut().push_back(json.to_owned());
                unsafe {
                    let target = HWND(hwnd_raw as *mut c_void);
                    let _ = PostMessageW(Some(target), WM_APP_IPC, WPARAM(0), LPARAM(0));
                }
            }),
            Rc::new(move |kind| unsafe {
                let target = HWND(hwnd_raw as *mut c_void);
                let _ = PostMessageW(
                    Some(target),
                    WM_APP_WEBVIEW_FAILED,
                    WPARAM(kind.0 as usize),
                    LPARAM(0),
                );
            }),
        )
    }

    fn attach_webview(&mut self) -> Result<(), String> {
        let wv = Self::create_webview(self.hwnd, self.settings.theme, Rc::clone(&self.ipc_queue))?;
        self.webview = Some(wv);
        Ok(())
    }

    fn set_webview_visible(&self, visible: bool) {
        if let Some(wv) = &self.webview {
            wv.set_visible(visible);
        }
    }

    fn send_event(&self, event: &HostEvent) {
        let Some(wv) = &self.webview else {
            return;
        };
        if let Ok(json) = serde_json::to_string(event) {
            wv.post_json(&json);
        }
    }

    fn toast(&self, kind: &str, message: impl Into<String>) {
        self.send_event(&HostEvent::Toast(ToastPayload {
            kind: kind.to_owned(),
            message: message.into(),
        }));
    }

    fn current_telemetry(&self, countdown: Option<u32>) -> UiTelemetryState {
        let mut t = self.base_telemetry(countdown);
        t.resources = Some(self.resources.borrow_mut().sample());
        t
    }

    fn base_telemetry(&self, countdown: Option<u32>) -> UiTelemetryState {
        let Some((telemetry, is_active)) = with_runtime(&self.runtime, |runtime| {
            (runtime.telemetry(), runtime.is_active())
        }) else {
            return self.last_telemetry.clone().unwrap_or(UiTelemetryState {
                status: "idle".to_owned(),
                processing_backend: String::new(),
                cpu_ms: 0.0,
                processing_status: String::new(),
                countdown_seconds: None,
                target_title: None,
                foreground_title: None,
                input_width: None,
                input_height: None,
                output_width: None,
                output_height: None,
                scale_factor: None,
                captured_fps: None,
                presented_fps: None,
                error_message: self.last_error.clone(),
                engine: None,
                resources: None,
            });
        };
        let effective_error = self.last_error.as_deref().or_else(|| {
            (!is_active)
                .then_some(self.hotkey_error.as_deref())
                .flatten()
        });
        telemetry_to_ui(&telemetry, countdown, effective_error)
    }

    fn emit_state_sync(&mut self) {
        if self.hardware_dirty {
            self.hardware = collect_hardware_info();
            self.hardware_dirty = false;
        }
        let startup = get_windows_startup(APP_STARTUP_NAME);
        let payload = StateSyncPayload {
            settings: settings_to_ui(&self.settings, startup),
            profiles: self.settings.profiles.iter().map(profile_to_ui).collect(),
            telemetry: self.current_telemetry(self.auto_scaler.active_countdown()),
            hardware: self.hardware.clone(),
            engine_config: engine_config_to_ui(&self.engine_config),
            is_admin: self.hardware.is_admin,
            windows_build: self.hardware.windows_build.clone(),
        };
        self.send_event(&HostEvent::StateSync(Box::new(payload)));
    }

    fn update_tray_status(&mut self, telemetry: &UiTelemetryState) {
        let tip = match telemetry.status.as_str() {
            "active" => match &telemetry.target_title {
                Some(title) if !title.is_empty() => format!("FlowScale - Scaling: {title}"),
                _ => "FlowScale - Scaling active".to_owned(),
            },
            "paused" => "FlowScale - Paused (focus)".to_owned(),
            "countdown" => match telemetry.countdown_seconds {
                Some(s) => format!("FlowScale - Starting in {s}s"),
                None => "FlowScale - Starting".to_owned(),
            },
            _ => "FlowScale - Idle".to_owned(),
        };
        if tip != self.last_tray_tooltip {
            if let Some(tray) = &mut self.tray {
                tray.set_tooltip(&tip);
            }
            self.last_tray_tooltip = tip;
        }
    }

    fn sync_telemetry(&mut self, force: bool) {
        let current = self.current_telemetry(self.auto_scaler.active_countdown());
        if !force && self.last_telemetry.as_ref() == Some(&current) {
            return;
        }
        self.update_tray_status(&current);
        let ui_visible =
            unsafe { IsWindowVisible(self.hwnd).as_bool() && !IsIconic(self.hwnd).as_bool() };
        let state_changed = self.last_telemetry.as_ref().is_none_or(|prev| {
            prev.status != current.status
                || prev.countdown_seconds != current.countdown_seconds
                || prev.target_title != current.target_title
                || prev.error_message != current.error_message
        });
        if force || ui_visible || state_changed {
            self.last_telemetry = Some(current.clone());
            self.send_event(&HostEvent::TelemetryTick(current));
        }
    }

    fn activate_hwnd(&mut self, target_hwnd_raw: isize) {
        if self.engine_busy {
            return;
        }
        let self_hwnd = self.hwnd.0 as isize;
        let resolved_hwnd = if target_hwnd_raw != 0 {
            target_hwnd_raw
        } else {
            let fg = get_foreground_window().0 as isize;
            if fg == self_hwnd {
                self.auto_scaler.reset();
                self.toast(
                    "warning",
                    "Switch focus to the target game or app window before starting scaling.",
                );
                self.sync_telemetry(true);
                return;
            }
            fg
        };

        if resolved_hwnd == 0 || resolved_hwnd == self_hwnd {
            self.toast("warning", "No target window detected in the foreground.");
            self.sync_telemetry(true);
            return;
        }

        let (title, exe_path) = get_window_title_and_exe(HWND(resolved_hwnd as *mut c_void));
        let profile = self
            .settings
            .find_matching_profile(&exe_path, &title)
            .or_else(|| Self::find_selected_profile(&self.settings))
            .cloned()
            .unwrap_or_default();

        self.last_error = None;
        self.activate_async(resolved_hwnd, &profile, false);
    }

    fn stop_scaling_internal(&mut self) {
        if defer_stop_if_busy(self.engine_busy, &mut self.stop_after_engine_start) {
            return;
        }
        self.auto_scaler.reset();
        let fg = get_foreground_window().0 as isize;
        if fg != 0 && fg != self.hwnd.0 as isize {
            self.auto_scaler.suppress_hwnd(fg);
        }
        self.last_error = None;
        self.stop_async();
    }

    fn save_settings_or_toast(&mut self) {
        if let Some(error) = &self.settings_load_error {
            self.toast(
                "error",
                format!("Settings were not saved because the existing file could not be loaded: {error}"),
            );
        } else if let Err(e) = self.persistence.save_settings(self.settings.clone()) {
            self.toast("error", format!("Failed to queue settings save: {e}"));
        } else {
            // It holds every profile as it is now: an older profile save that failed must not roll one back.
            self.profile_saves.clear_all();
        }
    }

    fn emit_profile_save_result(
        &self,
        id: String,
        revision: String,
        profile: Option<UiScalingProfile>,
        message: Option<String>,
    ) {
        self.send_event(&HostEvent::ProfileUpserted(Box::new(ProfileUpsertedPayload {
            id,
            revision,
            ok: profile.is_some(),
            profile,
            message,
        })));
    }

    fn finish_profile_save(&mut self, id: &str, revision: &str, ok: bool) {
        if self
            .profile_saves
            .finish(id, revision, ok, &mut self.settings)
        {
            if let Some(selected) = Self::find_selected_profile(&self.settings).cloned() {
                self.apply_runtime_profile(&selected);
            }
        }
    }

    fn save_profile_upsert(&mut self, profile: &GameProfile, revision: String) {
        let ui_profile = profile_to_ui(profile);
        if let Some(error) = self.settings_load_error.clone() {
            self.finish_profile_save(&profile.id, &revision, false);
            self.emit_profile_save_result(
                profile.id.clone(),
                revision,
                None,
                Some(format!("Existing settings file was preserved: {error}")),
            );
        } else if let Err(error) =
            self.persistence
                .save_profile(self.settings.clone(), ui_profile, revision.clone())
        {
            self.finish_profile_save(&profile.id, &revision, false);
            self.emit_profile_save_result(profile.id.clone(), revision, None, Some(error));
        }
    }

    fn restore_window(&mut self) {
        unsafe {
            let cmd = if IsIconic(self.hwnd).as_bool() {
                SW_RESTORE
            } else {
                SW_SHOW
            };
            let _ = ShowWindow(self.hwnd, cmd);
            let _ = SetForegroundWindow(self.hwnd);
        }
        self.set_webview_visible(true);
        self.sync_telemetry(true);
    }

    fn handle_config(&mut self, action: ConfigAction) -> Result<Option<&'static str>, String> {
        let path = AppSettings::default_settings_path().with_file_name("configs.json");
        let mut library = ConfigLibrary::read(&path)?;
        let message = match action {
            ConfigAction::List => None,
            ConfigAction::Import { document } => {
                library.import(PortableConfig::parse(&document)?)?;
                configs::write_json(&path, &library)?;
                Some("Config imported.")
            }
            ConfigAction::Delete { id } => {
                library.delete(id)?;
                configs::write_json(&path, &library)?;
                Some("Config removed from the loader.")
            }
            ConfigAction::Load { id, profile_id } => {
                if let Some(error) = &self.settings_load_error {
                    return Err(format!("Cannot update the profile: {error}"));
                }
                let mut next = self.settings.clone();
                let slot = next.profiles.iter_mut().find(|profile| profile.id == profile_id)
                    .ok_or("The target profile no longer exists.")?;
                let loaded = library.get(id)?.apply(slot)?;
                *slot = loaded.clone();
                self.persistence.commit_settings(next.clone())?;
                self.emit_pending_profile_results();
                self.settings = next;
                self.profile_saves.clear_all();
                if self.settings.selected_profile_id == profile_id {
                    self.apply_runtime_profile(&loaded);
                }
                self.emit_state_sync();
                Some("Config loaded.")
            }
            ConfigAction::Export { .. } => return Ok(None), // Handled outside the controller borrow.
        };
        self.send_event(&HostEvent::ConfigsResult(bridge::ConfigsResult { entries: Some(library.list()) }));
        Ok(message)
    }

    fn handle_command(&mut self, cmd: UiCommand) {
        match cmd {
            UiCommand::GetInitialState(_) => {
                self.emit_pending_profile_results();
                self.emit_state_sync();
                if let Some(err) = self.settings_load_error.clone() {
                    self.toast(
                        "error",
                        format!("Settings file was preserved but could not be loaded: {err}"),
                    );
                }
                if let Some(err) = self.engine_config_load_error.clone() {
                    self.toast(
                        "error",
                        format!("config.ini was preserved but could not be loaded: {err}"),
                    );
                }
                if let Some(err) = self.hotkey_error.clone() {
                    self.toast("error", err);
                }
            }
            UiCommand::SaveSettings(ui_settings) => {
                if let Err(e) = validate_ui_theme(&ui_settings.theme) {
                    self.toast("error", e);
                    self.emit_state_sync();
                    return;
                }
                let prev_pref = self.settings.gpu_preference;
                let prev_theme = self.settings.theme;
                let prev_startup = self.settings.start_at_windows_startup;
                let prev_profile_id = self.settings.selected_profile_id.clone();
                let prev_allowance = (self.settings.vram_budget_mb, self.settings.cpu_allowance);

                apply_ui_settings(&mut self.settings, &ui_settings);
                if (self.settings.vram_budget_mb, self.settings.cpu_allowance) != prev_allowance {
                    self.pending_resource_allowance = true;
                    self.apply_pending_runtime_settings();
                }
                if self.settings.selected_profile_id != prev_profile_id {
                    if let Some(profile) = Self::find_selected_profile(&self.settings).cloned() {
                        self.apply_runtime_profile(&profile);
                    }
                }

                if self.settings.theme != prev_theme {
                    set_dwm_window_theme(self.hwnd, self.settings.theme);
                    if let Some(wv) = &self.webview {
                        wv.apply_theme_background(self.settings.theme);
                    }
                }
                if self.settings.start_at_windows_startup != prev_startup {
                    if let Ok(exe) = std::env::current_exe() {
                        if let Err(e) = set_windows_startup(
                            APP_STARTUP_NAME,
                            &exe.to_string_lossy(),
                            self.settings.start_at_windows_startup,
                        ) {
                            self.toast("error", format!("Startup registration failed: {e}"));
                        }
                    }
                }
                if self.settings.gpu_preference != prev_pref
                    && !set_windows_gpu_preference(self.settings.gpu_preference)
                {
                    self.toast(
                        "warning",
                        "Could not update Windows DirectX GPU preference.",
                    );
                }
                self.apply_hotkey_binding();
                self.save_settings_or_toast();
            }
            UiCommand::SelectProfile(payload) => {
                if self.settings.profiles.iter().any(|p| p.id == payload.id) {
                    self.settings.selected_profile_id = payload.id;
                    if let Some(p) = Self::find_selected_profile(&self.settings).cloned() {
                        self.apply_runtime_profile(&p);
                    }
                    self.save_settings_or_toast();
                }
            }
            UiCommand::UpsertProfile(ui_profile) => {
                if ui_profile
                    .client_revision
                    .as_deref()
                    .is_some_and(|revision| revision.is_empty() || revision.len() > 64)
                {
                    self.toast("error", "Invalid profile revision token.");
                    self.emit_state_sync();
                    return;
                }
                if let Err(e) = validate_ui_profile(&ui_profile) {
                    self.toast("error", e);
                    if let Some(revision) = ui_profile.client_revision.clone() {
                        self.emit_profile_save_result(
                            ui_profile.id.clone(),
                            revision,
                            None,
                            Some("Profile values were rejected by the host.".to_owned()),
                        );
                    }
                    self.emit_state_sync();
                    return;
                }
                let existing = self
                    .settings
                    .profiles
                    .iter()
                    .find(|p| p.id == ui_profile.id);
                let game = ui_to_game_profile(&ui_profile, existing);
                let previous = self
                    .settings
                    .profiles
                    .iter()
                    .find(|p| p.id == game.id)
                    .cloned();
                if ui_profile.client_revision.is_none() && self.settings_load_error.is_some() {
                    self.save_settings_or_toast();
                    self.emit_state_sync();
                    return;
                }
                if let Some(slot) = self.settings.profiles.iter_mut().find(|p| p.id == game.id) {
                    *slot = game.clone();
                } else {
                    self.settings.profiles.push(game.clone());
                }
                self.settings.ensure_default_profile();
                if self.settings.selected_profile_id == game.id {
                    self.apply_runtime_profile(&game);
                }
                if let Some(revision) = ui_profile.client_revision {
                    self.profile_saves
                        .begin(&game.id, revision.clone(), previous, game.clone());
                    self.save_profile_upsert(&game, revision);
                } else {
                    self.save_settings_or_toast();
                }
            }
            UiCommand::DeleteProfile(payload) => {
                if payload.id == "default" {
                    return;
                }
                self.profile_saves.clear_profile(&payload.id);
                self.settings.profiles.retain(|p| p.id != payload.id);
                self.settings.ensure_default_profile();
                if let Some(p) = Self::find_selected_profile(&self.settings).cloned() {
                    self.apply_runtime_profile(&p);
                }
                self.save_settings_or_toast();
            }
            UiCommand::DuplicateProfile(payload) => {
                let Some(src) = self
                    .settings
                    .profiles
                    .iter()
                    .find(|p| p.id == payload.id)
                    .cloned()
                else {
                    return;
                };
                let base_slug = slugify_profile_id(&format!("{}-copy", src.title));
                let mut new_id = base_slug.clone();
                let mut n = 2usize;
                while self.settings.profiles.iter().any(|p| p.id == new_id) {
                    new_id = format!("{base_slug}-{n}");
                    n += 1;
                }
                let mut copy = src.clone();
                copy.id = new_id.clone();
                copy.title = format!("{} copy", src.title);
                copy.auto_scale = false;
                self.settings.profiles.push(copy.clone());
                self.settings.selected_profile_id = new_id;
                self.apply_runtime_profile(&copy);
                self.save_settings_or_toast();
                self.emit_state_sync();
                self.toast("success", format!("Duplicated {}", src.title));
            }
            UiCommand::ActivateScaling(payload) => {
                self.activate_hwnd(payload.hwnd.unwrap_or(0));
            }
            UiCommand::StopScaling(_) => {
                self.stop_scaling_internal();
            }
            UiCommand::CancelCountdown(_) => {
                let fg = get_foreground_window().0 as isize;
                if fg != 0 && fg != self.hwnd.0 as isize {
                    self.auto_scaler.suppress_hwnd(fg);
                } else {
                    self.auto_scaler.reset();
                }
                self.sync_telemetry(true);
            }
            UiCommand::SetHotkey(ui_hk) => match ui_to_hotkey(&ui_hk) {
                Ok(hk) => {
                    if self.change_hotkey(hk) {
                        self.save_settings_or_toast();
                        self.toast("success", format!("Hotkey updated to {}", ui_hk.display));
                    }
                    self.emit_state_sync();
                }
                Err(e) => {
                    self.toast("error", e);
                    self.emit_state_sync();
                }
            },
            UiCommand::Configs(action) => match self.handle_config(action) {
                Ok(Some(message)) => self.toast("success", message),
                Ok(None) => {},
                Err(error) => {
                    self.toast("error", error);
                    self.send_event(&HostEvent::ConfigsResult(bridge::ConfigsResult { entries: None }));
                }
            },
            UiCommand::PickExecutable(_) => {
                // Processed in `process_ipc_queue` without holding a controller borrow.
            }
            UiCommand::ImportLosslessXml(_) => {
                // Processed cleanly in `process_ipc_queue` when falling back to file dialog.
            }
            UiCommand::SaveEngineConfig(ui_cfg) => {
                if let Some(error) = &self.engine_config_load_error {
                    self.toast(
                        "error",
                        format!("config.ini was not saved because the existing file could not be loaded: {error}"),
                    );
                    self.emit_state_sync();
                    return;
                }
                let next = ui_to_engine_config(&ui_cfg, &self.engine_config);
                self.engine_config = next.clone();
                self.apply_runtime_config(next.clone());
                match self.persistence.save_engine_config(next) {
                    Ok(()) => self.toast("success", "Engine config.ini save queued"),
                    Err(e) => self.toast("error", e),
                }
                self.emit_state_sync();
            }
            UiCommand::ResetEngineConfig(_) => {
                let persistence = &self.persistence;
                match apply_engine_config_reset(
                    &mut self.engine_config,
                    &mut self.engine_config_load_error,
                    |def| persistence.commit_engine_config(def),
                ) {
                    Ok(def) => {
                        self.apply_runtime_config(def);
                        self.emit_state_sync();
                        self.toast(
                            "info",
                            format!(
                                "Reset {} (restart FlowScale to reload it)",
                                config_ini_path().display()
                            ),
                        );
                    }
                    Err(e) => {
                        self.emit_state_sync();
                        self.toast("error", e);
                    }
                }
            }
            UiCommand::SetWindowsGpuPreference(payload) => {
                let pref = payload.preference.clamp(0, 2);
                if self.settings.gpu_preference != pref {
                    self.settings.gpu_preference = pref;
                    self.settings.gpu_preference_change_count += 1;
                }
                self.save_settings_or_toast();
                if set_windows_gpu_preference(pref) {
                    self.toast("success", "Windows DirectX GPU preference updated");
                } else {
                    self.toast(
                        "error",
                        "Failed to write Windows UserGpuPreferences registry key",
                    );
                    self.emit_state_sync();
                }
            }
            UiCommand::RelaunchAsAdmin(_) => {
                // Processed in `process_ipc_queue` without holding a controller borrow.
            }
            UiCommand::OpenExternalUrl(payload) => {
                if let Err(e) = open_external_url(self.hwnd, &payload.url) {
                    self.toast("error", e);
                }
            }
        }
    }

    fn apply_imported_xml(
        &mut self,
        imported_hk: Option<flowscale_config::HotkeyConfig>,
        imported_profiles: Vec<GameProfile>,
    ) {
        if let Some(hk) = imported_hk {
            self.change_hotkey(hk);
        }

        let mut added_count = 0usize;
        for mut gp in imported_profiles {
            if gp.id == "default" {
                if let Some(def) = self
                    .settings
                    .profiles
                    .iter_mut()
                    .find(|p| p.id == "default")
                {
                    *def = gp;
                }
                continue;
            }
            if self.settings.profiles.iter().any(|p| p.id == gp.id) {
                let mut n = 2usize;
                let base = gp.id.clone();
                while self
                    .settings
                    .profiles
                    .iter()
                    .any(|p| p.id == format!("{base}-{n}"))
                {
                    n += 1;
                }
                gp.id = format!("{base}-{n}");
            }
            self.settings.profiles.push(gp);
            added_count += 1;
        }
        self.settings.ensure_default_profile();
        self.profile_saves.clear_all();
        if let Some(profile) = Self::find_selected_profile(&self.settings).cloned() {
            self.apply_runtime_profile(&profile);
        }
        self.save_settings_or_toast();
        self.emit_state_sync();
        self.toast(
            "success",
            format!("Imported Settings.xml ({added_count} custom profile(s))"),
        );
    }

    fn emit_pending_profile_results(&mut self) {
        for result in self.persistence.take_profile_results() {
            match result.profile {
                Ok(profile) => {
                    self.finish_profile_save(&result.id, &result.revision, true);
                    self.emit_profile_save_result(result.id, result.revision, Some(profile), None)
                }
                Err(error) => {
                    self.finish_profile_save(&result.id, &result.revision, false);
                    self.emit_profile_save_result(result.id, result.revision, None, Some(error))
                }
            }
        }
    }

    fn handle_timer_tick(&mut self) {
        self.emit_pending_profile_results();
        for error in self.persistence.take_errors() {
            self.toast("error", format!("Failed to save configuration: {error}"));
        }
        if self.engine_busy {
            return;
        }
        self.apply_pending_runtime_settings();
        let now = Instant::now();
        let _ = self.fg_watcher.poll_change();
        let fg = self.fg_watcher.current().clone();
        let is_active = self.runtime_is_active();
        let main_hwnd = self.hwnd.0 as isize;
        if fg.hwnd != 0 && fg.hwnd != main_hwnd {
            self.last_external_hwnd = fg.hwnd;
        }

        match self.auto_scaler.tick(
            now,
            fg.hwnd,
            &fg.exe_path,
            &fg.title,
            is_active,
            main_hwnd,
            &self.settings,
        ) {
            AutoScaleAction::None => {
                self.sync_telemetry(false);
            }
            AutoScaleAction::Countdown(sec) => {
                let t = self.current_telemetry(Some(sec));
                self.update_tray_status(&t);
                self.last_telemetry = Some(t.clone());
                self.send_event(&HostEvent::CountdownTick(bridge::CountdownPayload {
                    seconds: sec,
                }));
                self.send_event(&HostEvent::TelemetryTick(t));
            }
            AutoScaleAction::Trigger(hwnd, profile) => {
                self.last_error = None;
                self.activate_async(hwnd, &profile, true);
            }
        }
    }

    fn handle_hotkey(&mut self) {
        if defer_stop_if_busy(self.engine_busy, &mut self.stop_after_engine_start) {
        } else if self.runtime_is_active() {
            self.stop_scaling_internal();
        } else {
            let fg = get_foreground_window().0 as isize;
            if fg == 0 || fg == self.hwnd.0 as isize {
                self.toast(
                    "warning",
                    "Focus a target game or app window before pressing the scaling hotkey.",
                );
            } else {
                self.activate_hwnd(fg);
            }
        }
    }

    fn persist_window_geometry(&mut self) {
        if unsafe { IsIconic(self.hwnd) }.as_bool() {
            return;
        }
        let maximized = unsafe { IsZoomed(self.hwnd) }.as_bool();
        self.settings.window_maximized = maximized;
        if !maximized {
            let mut rc = RECT::default();
            if unsafe { GetWindowRect(self.hwnd, &mut rc) }.is_ok() {
                let w = (rc.right - rc.left).clamp(800, 3840);
                let h = (rc.bottom - rc.top).clamp(560, 2160);
                self.settings.window_width = w;
                self.settings.window_height = h;
            }
        }
        if self.settings_load_error.is_none() {
            if let Err(error) = self.persistence.save_settings(self.settings.clone()) {
                eprintln!("Failed to queue settings save: {error}");
            }
        }
    }
}

fn process_ipc_queue(state: &Rc<RefCell<Option<AppController>>>) {
    let batch = {
        let Ok(ctrl_opt) = state.try_borrow() else {
            return;
        };
        let Some(ctrl) = ctrl_opt.as_ref() else {
            return;
        };
        let mut queue = ctrl.ipc_queue.borrow_mut();
        take_ipc_batch(&mut queue)
    };
    for raw in batch {
        let cmd = match serde_json::from_str::<UiCommand>(&raw) {
            Ok(cmd) => cmd,
            Err(_) => {
                if let Some((id, revision)) = malformed_profile_revision(&raw) {
                    if let Ok(mut guard) = state.try_borrow_mut() {
                        if let Some(ctrl) = guard.as_mut() {
                            let message = "Malformed profile payload was rejected by the host.";
                            ctrl.toast("error", message);
                            ctrl.emit_profile_save_result(
                                id,
                                revision,
                                None,
                                Some(message.to_owned()),
                            );
                            ctrl.emit_state_sync();
                        }
                    }
                }
                continue;
            }
        };

        // Run native file dialogs outside any mutable borrow so nested modal WM_TIMER ticks stay safe.
        match cmd {
            UiCommand::Configs(ConfigAction::Export { profile_id }) => {
                let snapshot = state.borrow().as_ref().map(|ctrl| {
                    let config = ctrl.settings.profiles.iter().find(|p| p.id == profile_id)
                        .ok_or_else(|| "The target profile no longer exists.".to_owned())
                        .and_then(PortableConfig::from_profile);
                    (ctrl.hwnd, config)
                });
                if let Some((hwnd, config)) = snapshot {
                    let result = config.and_then(|config| {
                        let Some(path) = win_host::save_config_dialog(hwnd) else { return Ok(false); };
                        let path = PathBuf::from(path);
                        let settings = AppSettings::default_settings_path();
                        let protected = [settings.clone(), settings.with_file_name("configs.json"), config_ini_path()];
                        if protected.iter().any(|file| configs::same_destination(file, &path)) {
                            return Err("Choose a location outside FlowScale's own configuration files.".into());
                        }
                        configs::write_json(&path, &config)?;
                        Ok(true)
                    });
                    if let Some(ctrl) = state.borrow().as_ref() {
                        match result {
                            Ok(true) => ctrl.toast("success", "Config exported."),
                            Ok(false) => {},
                            Err(error) => ctrl.toast("error", error),
                        }
                        ctrl.send_event(&HostEvent::ConfigsResult(bridge::ConfigsResult { entries: None }));
                    }
                }
            }
            UiCommand::PickExecutable(_) => {
                let hwnd = state.borrow().as_ref().map(|c| c.hwnd).unwrap_or_default();
                if let Some(path) = pick_file_dialog(
                    hwnd,
                    "Select application executable",
                    &[("Executables (*.exe)", "*.exe"), ("All Files (*.*)", "*.*")],
                ) {
                    if let Some(ctrl) = state.borrow().as_ref() {
                        ctrl.send_event(&HostEvent::PickedExecutable(PickedPathPayload { path }));
                    }
                }
            }
            UiCommand::ImportLosslessXml(_) => {
                let default_res = import_lossless_default_xml();
                match default_res {
                    Ok((hk, profiles)) => {
                        if let Some(ctrl) = state.borrow_mut().as_mut() {
                            ctrl.apply_imported_xml(hk, profiles);
                        }
                    }
                    Err(_) => {
                        let hwnd = state.borrow().as_ref().map(|c| c.hwnd).unwrap_or_default();
                        if let Some(xml_path) = pick_file_dialog(
                            hwnd,
                            "Select Settings.xml to import",
                            &[("XML Files (*.xml)", "*.xml"), ("All Files (*.*)", "*.*")],
                        ) {
                            match import_lossless_settings_xml_path(&xml_path) {
                                Ok((hk, profiles)) => {
                                    if let Some(ctrl) = state.borrow_mut().as_mut() {
                                        ctrl.apply_imported_xml(hk, profiles);
                                    }
                                }
                                Err(e) => {
                                    if let Some(ctrl) = state.borrow().as_ref() {
                                        ctrl.toast("error", e);
                                    }
                                }
                            }
                        } else if let Some(ctrl) = state.borrow().as_ref() {
                            ctrl.toast("info", "Settings.xml import canceled.");
                        }
                    }
                }
            }
            UiCommand::RelaunchAsAdmin(_) => {
                let hwnd = {
                    let mut guard = state.borrow_mut();
                    if let Some(ctrl) = guard.as_mut() {
                        ctrl.save_settings_or_toast();
                        if let Some(guard_lock) = ctrl.single_instance.take() {
                            guard_lock.release_early();
                        }
                        ctrl.hwnd
                    } else {
                        continue;
                    }
                };
                match relaunch_current_exe_as_admin(Some(hwnd), None) {
                    Ok(()) => {
                        if let Some(ctrl) = state.borrow_mut().as_mut() {
                            ctrl.force_exit = true;
                        }
                        unsafe {
                            let _ = DestroyWindow(hwnd);
                        }
                    }
                    Err(e) => {
                        if let Some(ctrl) = state.borrow_mut().as_mut() {
                            ctrl.single_instance =
                                SingleInstanceGuard::acquire_or_activate_existing()
                                    .ok()
                                    .flatten();
                            ctrl.toast("error", e);
                        }
                    }
                }
            }
            other => {
                if let Some(ctrl) = state.borrow_mut().as_mut() {
                    ctrl.handle_command(other);
                }
            }
        }
    }
    let repost = state.try_borrow().ok().and_then(|guard| {
        guard
            .as_ref()
            .filter(|ctrl| !ctrl.ipc_queue.borrow().is_empty())
            .map(|ctrl| ctrl.hwnd)
    });
    if let Some(hwnd) = repost {
        unsafe {
            let _ = PostMessageW(Some(hwnd), WM_APP_IPC, WPARAM(0), LPARAM(0));
        }
    }
}

fn handle_webview_process_failed(
    state: &Rc<RefCell<Option<AppController>>>,
    kind: COREWEBVIEW2_PROCESS_FAILED_KIND,
) {
    let recreate_ctx = {
        let Ok(mut guard) = state.try_borrow_mut() else {
            return;
        };
        let Some(ctrl) = guard.as_mut() else {
            return;
        };
        if ctrl.webview_recreating {
            return;
        }
        match decide_process_failed_action(kind, &mut ctrl.webview_recoveries, Instant::now()) {
            ProcessFailedAction::Ignore => return,
            ProcessFailedAction::GiveUp => None,
            ProcessFailedAction::Reload => {
                if ctrl
                    .webview
                    .as_ref()
                    .is_some_and(|wv| wv.reload().is_ok())
                {
                    ctrl.emit_state_sync();
                    return;
                }
                ctrl.webview_recreating = true;
                Some((
                    ctrl.webview.take(),
                    ctrl.hwnd,
                    ctrl.settings.theme,
                    Rc::clone(&ctrl.ipc_queue),
                ))
            }
            ProcessFailedAction::Recreate => {
                ctrl.webview_recreating = true;
                Some((
                    ctrl.webview.take(),
                    ctrl.hwnd,
                    ctrl.settings.theme,
                    Rc::clone(&ctrl.ipc_queue),
                ))
            }
        }
    };

    let Some((old_webview, hwnd, theme, ipc_queue)) = recreate_ctx else {
        show_error_box(
            "FlowScale",
            "The FlowScale window stopped unexpectedly and could not recover after 3 attempts.\n\nScaling continues to run in the background; restart FlowScale to reopen the window.",
        );
        return;
    };

    // Destroy the failed WebView2 outside its own callback and recreate on the host loop.
    drop(old_webview);
    let created = AppController::create_webview(hwnd, theme, ipc_queue);
    // Its message loop swallows WM_QUIT: the user may have closed FlowScale while it ran.
    if state.try_borrow().is_ok_and(|ctrl| ctrl.is_none()) {
        unsafe { PostQuitMessage(0) };
        return;
    }
    match created {
        Ok(wv) => {
            let visible = webview_should_be_visible(
                unsafe { IsWindowVisible(hwnd).as_bool() },
                unsafe { IsIconic(hwnd).as_bool() },
            );
            wv.set_visible(visible);
            if let Ok(mut guard) = state.try_borrow_mut() {
                if let Some(ctrl) = guard.as_mut() {
                    ctrl.webview_recreating = false;
                    ctrl.webview = Some(wv);
                    ctrl.emit_state_sync();
                }
            }
        }
        Err(err) => {
            if let Ok(mut guard) = state.try_borrow_mut() {
                if let Some(ctrl) = guard.as_mut() {
                    ctrl.webview_recreating = false;
                }
            }
            show_error_box(
                "FlowScale",
                &format!(
                    "Failed to recover Microsoft Edge WebView2.\n\nScaling continues to run in the background.\n\n{err}"
                ),
            );
        }
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const RefCell<Option<AppController>>;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }

    // Safety: pointer lives for the full lifetime of `hwnd` inside `main`.
    let state = Rc::from_raw(ptr);
    let result = dispatch_window_message(&state, hwnd, msg, wparam, lparam);
    let _ = Rc::into_raw(state);
    result
}

unsafe fn dispatch_window_message(
    state: &Rc<RefCell<Option<AppController>>>,
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if let Ok(mut guard) = state.try_borrow_mut() {
        if let Some(ctrl) = guard.as_mut() {
            if msg == ctrl.restore_msg && ctrl.restore_msg != 0 {
                ctrl.restore_window();
                return LRESULT(0);
            }
            if msg == ctrl.taskbar_created_msg && ctrl.taskbar_created_msg != 0 {
                let tip = ctrl.last_tray_tooltip.clone();
                let recreated = ctrl.tray.as_mut().is_some_and(|tray| tray.recreate(&tip));
                if !recreated && !IsWindowVisible(hwnd).as_bool() {
                    ctrl.restore_window();
                }
                return LRESULT(0);
            }
        }
    }

    match msg {
        WM_SIZE => {
            if let Ok(mut guard) = state.try_borrow_mut() {
                if let Some(ctrl) = guard.as_mut() {
                    if wparam.0 == SIZE_MINIMIZED as usize {
                        ctrl.set_webview_visible(false);
                        if should_hide_to_tray(ctrl.settings.minimize_to_tray, ctrl.tray_active()) {
                            let _ = ShowWindow(hwnd, SW_HIDE);
                        }
                    } else {
                        ctrl.settings.window_maximized = wparam.0 == SIZE_MAXIMIZED as usize;
                        if let Some(wv) = &ctrl.webview {
                            wv.resize_to_parent(hwnd);
                        }
                        ctrl.set_webview_visible(webview_should_be_visible(
                            IsWindowVisible(hwnd).as_bool(),
                            false,
                        ));
                        ctrl.sync_telemetry(true);
                    }
                }
            }
            LRESULT(0)
        }
        WM_SHOWWINDOW => {
            if let Ok(guard) = state.try_borrow() {
                if let Some(ctrl) = guard.as_ref() {
                    ctrl.set_webview_visible(webview_should_be_visible(
                        wparam.0 != 0,
                        IsIconic(hwnd).as_bool(),
                    ));
                }
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_DISPLAYCHANGE => {
            if let Ok(mut guard) = state.try_borrow_mut() {
                if let Some(ctrl) = guard.as_mut() {
                    ctrl.hardware_dirty = true;
                    ctrl.emit_state_sync();
                }
            }
            LRESULT(0)
        }
        WM_TIMER => {
            if wparam.0 == TIMER_ID {
                if let Ok(mut guard) = state.try_borrow_mut() {
                    if let Some(ctrl) = guard.as_mut() {
                        ctrl.handle_timer_tick();
                    }
                }
            }
            LRESULT(0)
        }
        WM_APP_HOTKEY => {
            if let Ok(mut guard) = state.try_borrow_mut() {
                if let Some(ctrl) = guard.as_mut() {
                    ctrl.handle_hotkey();
                }
            }
            LRESULT(0)
        }
        WM_APP_IPC => {
            process_ipc_queue(state);
            LRESULT(0)
        }
        WM_APP_ENGINE_COMPLETE => {
            if let Ok(mut guard) = state.try_borrow_mut() {
                if let Some(ctrl) = guard.as_mut() {
                    ctrl.finish_activation(wparam.0);
                }
            }
            LRESULT(0)
        }
        WM_APP_WEBVIEW_FAILED => {
            handle_webview_process_failed(
                state,
                COREWEBVIEW2_PROCESS_FAILED_KIND(wparam.0 as i32),
            );
            LRESULT(0)
        }
        WM_APP_TRAY => {
            let ev = (lparam.0 & 0xFFFF) as u32;
            match ev {
                WM_LBUTTONUP | WM_LBUTTONDBLCLK => {
                    if let Ok(mut guard) = state.try_borrow_mut() {
                        if let Some(ctrl) = guard.as_mut() {
                            ctrl.restore_window();
                        }
                    }
                }
                WM_RBUTTONUP | WM_CONTEXTMENU => {
                    let menu_state = state.try_borrow().ok().and_then(|g| {
                        g.as_ref()
                            .filter(|ctrl| ctrl.tray_active())
                            .map(|ctrl| ctrl.runtime_is_active())
                    });
                    let chosen = menu_state.and_then(|active| show_tray_context_menu(hwnd, active));
                    if let Some(cmd) = chosen {
                        match cmd {
                            TRAY_CMD_SHOW => {
                                if let Ok(mut g) = state.try_borrow_mut() {
                                    if let Some(ctrl) = g.as_mut() {
                                        ctrl.restore_window();
                                    }
                                }
                            }
                            TRAY_CMD_TOGGLE_SCALE => {
                                if let Ok(mut g) = state.try_borrow_mut() {
                                    if let Some(ctrl) = g.as_mut() {
                                        if ctrl.runtime_is_active() {
                                            ctrl.stop_scaling_internal();
                                        } else {
                                            let target = ctrl.last_external_hwnd;
                                            let valid_target = target != 0
                                                && target != ctrl.hwnd.0 as isize
                                                && unsafe {
                                                    IsWindow(Some(HWND(target as *mut c_void)))
                                                }
                                                .as_bool();
                                            ctrl.activate_hwnd(if valid_target {
                                                target
                                            } else {
                                                0
                                            });
                                        }
                                    }
                                }
                            }
                            TRAY_CMD_EXIT => {
                                if let Ok(mut g) = state.try_borrow_mut() {
                                    if let Some(ctrl) = g.as_mut() {
                                        ctrl.force_exit = true;
                                        ctrl.persist_window_geometry();
                                    }
                                }
                                let _ = DestroyWindow(hwnd);
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_SETTINGCHANGE => {
            if let Ok(guard) = state.try_borrow() {
                if let Some(ctrl) = guard.as_ref() {
                    if ctrl.settings.theme == ThemeMode::System {
                        set_dwm_window_theme(hwnd, ThemeMode::System);
                        if let Some(wv) = &ctrl.webview {
                            wv.apply_theme_background(ThemeMode::System);
                        }
                    }
                }
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_CLOSE => {
            let hide_only = {
                let Ok(mut guard) = state.try_borrow_mut() else {
                    return LRESULT(0);
                };
                if let Some(ctrl) = guard.as_mut() {
                    ctrl.persist_window_geometry();
                    let hide = should_hide_to_tray(ctrl.settings.close_to_tray, ctrl.tray_active())
                        && !ctrl.force_exit;
                    if hide {
                        ctrl.set_webview_visible(false);
                    }
                    hide
                } else {
                    false
                }
            };
            if hide_only {
                let _ = ShowWindow(hwnd, SW_HIDE);
            } else {
                let _ = DestroyWindow(hwnd);
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            let _ = KillTimer(Some(hwnd), TIMER_ID);
            if let Ok(mut guard) = state.try_borrow_mut() {
                if let Some(mut ctrl) = guard.take() {
                    ctrl.shutting_down.store(true, Ordering::Release);
                    let runtime = Arc::clone(&ctrl.runtime);
                    let shutdown_complete = Arc::clone(&ctrl.shutdown_complete);
                    if thread::Builder::new()
                        .name("FlowScale shutdown".to_owned())
                        .spawn(move || {
                            if let Ok(mut runtime) = runtime.lock() {
                                runtime.uninit();
                            }
                            shutdown_complete.store(true, Ordering::Release);
                        })
                        .is_err()
                    {
                        if let Ok(mut runtime) = ctrl.runtime.lock() {
                            runtime.uninit();
                        }
                        ctrl.shutdown_complete.store(true, Ordering::Release);
                    }
                    drop(ctrl.hotkey_hook.take());
                    drop(ctrl.webview.take());
                    drop(ctrl.tray.take());
                }
            }
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn run_headless_smoke() -> Result<(), String> {
    let settings = AppSettings::load_or_default();
    let cfg = load_engine_config();
    let hw = collect_hardware_info();
    let mut rt = EngineRuntime::new();
    if !rt.init(None) {
        return Err("EngineRuntime::init returned false".to_owned());
    }
    rt.apply_engine_config(cfg);
    if let Some(first) = settings.profiles.first() {
        rt.apply_game_profile(first);
    }
    let telemetry = telemetry_to_ui(&rt.telemetry(), None, None);
    if telemetry.status != "idle" || hw.dwm_refresh_rate <= 0.0 {
        return Err("Unexpected smoke test telemetry/hardware output".to_owned());
    }
    rt.uninit();
    Ok(())
}

fn main() {
    if std::env::args().any(|a| a == "--headless-smoke") {
        if let Err(err) = run_headless_smoke() {
            eprintln!("headless smoke failed: {err}");
            std::process::exit(1);
        }
        return;
    }
    if std::env::args().any(|a| a == "--bench") {
        match bench::run_bench() {
            Ok(path) => { let _ = std::process::Command::new("notepad.exe").arg(path).spawn(); }
            Err(err) => win_host::show_error_box("FlowScale bench failed", &err),
        }
        return;
    }

    enable_dpi_awareness();
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };

    let no_elevate_retry = std::env::args().any(|a| a == "--no-elevate-retry");
    let boot_settings = AppSettings::load_or_default();
    let should_elevate =
        boot_settings.start_as_admin && !flowscale_core::is_admin() && !no_elevate_retry;
    let Some(single_instance) = acquire_instance_and_maybe_elevate(
        should_elevate,
        SingleInstanceGuard::acquire_or_activate_existing,
        SingleInstanceGuard::release_early,
        || relaunch_current_exe_as_admin(None, Some("--no-elevate-retry")),
    ) else {
        unsafe { CoUninitialize() };
        return;
    };

    let restore_msg = restore_window_message_id();
    let taskbar_created_msg = taskbar_created_message_id();
    let initial_w = boot_settings.window_width.clamp(800, 3840);
    let initial_h = boot_settings.window_height.clamp(560, 2160);

    let hmod = unsafe { GetModuleHandleW(None) }.unwrap_or_default();
    let big_icon = load_app_icon(0);
    let small_icon = load_app_icon(16);
    let cursor = unsafe { LoadCursorW(None, IDC_ARROW) }.unwrap_or_default();

    let wc = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        lpfnWndProc: Some(wnd_proc),
        hInstance: hmod.into(),
        hIcon: big_icon,
        hIconSm: small_icon,
        hCursor: cursor,
        lpszClassName: WINDOW_CLASS_NAME,
        ..Default::default()
    };
    unsafe {
        RegisterClassExW(&wc);
    }

    let title_w = to_wide_null("FlowScale");
    let hwnd = match unsafe {
        CreateWindowExW(
            Default::default(),
            WINDOW_CLASS_NAME,
            PCWSTR(title_w.as_ptr()),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            initial_w,
            initial_h,
            None,
            None,
            Some(hmod.into()),
            None,
        )
    } {
        Ok(h) => h,
        Err(_) => {
            unsafe { CoUninitialize() };
            return;
        }
    };

    if restore_msg != 0 {
        unsafe {
            let _ = ChangeWindowMessageFilterEx(hwnd, restore_msg, MSGFLT_ALLOW, None);
        }
    }
    if taskbar_created_msg != 0 {
        unsafe {
            let _ = ChangeWindowMessageFilterEx(hwnd, taskbar_created_msg, MSGFLT_ALLOW, None);
        }
    }

    if big_icon != HICON::default() {
        unsafe {
            let _ = send_message_w_icon(hwnd, ICON_BIG, big_icon);
        }
    }
    if small_icon != HICON::default() {
        unsafe {
            let _ = send_message_w_icon(hwnd, ICON_SMALL, small_icon);
        }
    }

    let state = Rc::new(RefCell::new(Some(AppController::new(
        hwnd,
        restore_msg,
        taskbar_created_msg,
        single_instance,
    ))));
    let shutdown_complete = Arc::clone(
        &state
            .borrow()
            .as_ref()
            .expect("controller initialized")
            .shutdown_complete,
    );
    let raw_ptr = Rc::into_raw(Rc::clone(&state));
    unsafe {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, raw_ptr as isize);
    }

    let initial_theme = state
        .borrow()
        .as_ref()
        .map_or(ThemeMode::System, |c| c.settings.theme);
    set_dwm_window_theme(hwnd, initial_theme);

    let attach_res = {
        let mut guard = state.borrow_mut();
        guard
            .as_mut()
            .map_or(Err("Controller missing".to_owned()), |ctrl| {
                ctrl.attach_webview()
            })
    };
    if let Err(err) = attach_res {
        show_error_box(
            "FlowScale",
            &format!("Failed to initialize Microsoft Edge WebView2 runtime.\n\n{err}"),
        );
        if let Some(ctrl) = state.borrow_mut().as_mut() {
            ctrl.force_exit = true;
        }
        unsafe {
            let _ = DestroyWindow(hwnd);
            let _ = SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            drop(Rc::from_raw(raw_ptr));
            CoUninitialize();
        }
        std::process::exit(1);
    }

    unsafe {
        let _ = SetTimer(Some(hwnd), TIMER_ID, TIMER_INTERVAL_MS, None);
    }

    let (start_min, start_max, tray_active) =
        state.borrow().as_ref().map_or((false, false, false), |c| {
            (
                c.settings.start_minimized,
                c.settings.window_maximized,
                c.tray_active(),
            )
        });
    if should_hide_to_tray(start_min, tray_active) {
        if let Some(ctrl) = state.borrow().as_ref() {
            ctrl.set_webview_visible(false);
        }
    } else {
        unsafe {
            let _ = ShowWindow(hwnd, if start_max { SW_SHOWMAXIMIZED } else { SW_SHOW });
        }
        if let Some(ctrl) = state.borrow().as_ref() {
            ctrl.set_webview_visible(true);
        }
    }

    let mut msg = MSG::default();
    loop {
        let res = unsafe { GetMessageW(&mut msg, None, 0, 0) };
        if res.0 <= 0 {
            break;
        }
        unsafe {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    if let Some(ctrl) = state.borrow_mut().take() {
        if let Err(error) = ctrl.persistence.flush() {
            eprintln!("Failed to flush configuration saves: {error}");
        }
        for error in ctrl.persistence.take_errors() {
            eprintln!("Failed to save configuration during shutdown: {error}");
        }
        ctrl.shutting_down.store(true, Ordering::Release);
        match ctrl.runtime.lock() {
            Ok(mut runtime) => runtime.uninit(),
            Err(poisoned) => poisoned.into_inner().uninit(),
        }
        ctrl.shutdown_complete.store(true, Ordering::Release);
    }

    while !shutdown_complete.load(Ordering::Acquire) {
        thread::sleep(Duration::from_millis(10));
    }

    unsafe {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        let _ = Rc::from_raw(raw_ptr);
        CoUninitialize();
    }
}

unsafe fn send_message_w_icon(hwnd: HWND, slot: u32, icon: HICON) -> LRESULT {
    windows::Win32::UI::WindowsAndMessaging::SendMessageW(
        hwnd,
        WM_SETICON,
        Some(WPARAM(slot as usize)),
        Some(LPARAM(icon.0 as isize)),
    )
}

#[cfg(test)]
mod runtime_worker_tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn owner_runtime_access_and_stop_request_do_not_wait_for_worker() {
        let runtime = Arc::new(Mutex::new(EngineRuntime::new()));
        let worker_runtime = Arc::clone(&runtime);
        let (locked_tx, locked_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let worker = thread::spawn(move || {
            let _guard = worker_runtime.lock().unwrap();
            locked_tx.send(()).unwrap();
            let _ = release_rx.recv();
        });
        locked_rx.recv_timeout(Duration::from_secs(1)).unwrap();

        let owner_runtime = Arc::clone(&runtime);
        let (result_tx, result_rx) = mpsc::channel();
        let owner = thread::spawn(move || {
            let telemetry = with_runtime(&owner_runtime, EngineRuntime::telemetry).is_some();
            let config = with_runtime_mut(&owner_runtime, |runtime| {
                runtime.apply_engine_config(EngineConfig::default());
            })
            .is_some();
            result_tx.send((telemetry, config)).unwrap();
        });
        let owner_result = result_rx.recv_timeout(Duration::from_millis(250));
        release_tx.send(()).unwrap();
        owner.join().unwrap();
        worker.join().unwrap();
        assert_eq!(owner_result.unwrap(), (false, false));

        let mut stop_after_start = false;
        assert!(defer_stop_if_busy(true, &mut stop_after_start));
        assert!(stop_after_start);
    }

    #[test]
    fn ipc_batch_is_bounded_and_preserves_fifo_order() {
        let mut queue = (0..(IPC_BATCH_LIMIT + 3))
            .map(|n| n.to_string())
            .collect::<VecDeque<_>>();
        let first = take_ipc_batch(&mut queue);
        assert_eq!(first.len(), IPC_BATCH_LIMIT);
        assert_eq!(first.first().map(String::as_str), Some("0"));
        assert_eq!(first.last().map(String::as_str), Some("31"));
        assert_eq!(queue.into_iter().collect::<Vec<_>>(), ["32", "33", "34"]);
    }

    #[test]
    fn malformed_upsert_with_revision_can_be_rejected_without_orphaning_draft() {
        let raw = r#"{"type":"upsert_profile","payload":{"id":"game","client_revision":"9","scaling_type":42}}"#;
        assert_eq!(
            malformed_profile_revision(raw),
            Some(("game".to_owned(), "9".to_owned()))
        );
        assert_eq!(
            malformed_profile_revision(r#"{"type":"save_settings","payload":{}}"#),
            None
        );
        assert_eq!(
            malformed_profile_revision(
                r#"{"type":"upsert_profile","payload":{"id":"game","client_revision":""}}"#
            ),
            None
        );
    }

    #[test]
    fn persistence_worker_flushes_the_latest_ordered_snapshot() {
        let path = std::env::temp_dir()
            .join(format!("flowscale-worker-{}", std::process::id()))
            .join("settings.json");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
        let worker = PersistenceWorker::new();
        let first = AppSettings { window_width: 900, ..AppSettings::default() };
        let last = AppSettings { window_width: 1300, ..AppSettings::default() };
        worker
            .sender
            .send(PersistenceJob::Settings(path.clone(), first, None))
            .unwrap();
        worker
            .sender
            .send(PersistenceJob::Settings(path.clone(), last, None))
            .unwrap();
        worker.flush().unwrap();
        assert_eq!(
            AppSettings::load_from_path(&path).unwrap().window_width,
            1300
        );
        drop(worker);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn dropping_persistence_worker_drains_queued_save() {
        let path = std::env::temp_dir()
            .join(format!("flowscale-worker-drop-{}", std::process::id()))
            .join("settings.json");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
        let worker = PersistenceWorker::new();
        let settings = AppSettings { window_width: 1377, ..AppSettings::default() };
        worker
            .sender
            .send(PersistenceJob::Settings(path.clone(), settings, None))
            .unwrap();
        drop(worker);
        assert_eq!(
            AppSettings::load_from_path(&path).unwrap().window_width,
            1377
        );
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn delayed_writer_does_not_block_host_queue_heartbeat() {
        let path=std::env::temp_dir().join(format!("flowscale-delayed-save-{}",std::process::id())).join("settings.json");
        let worker=PersistenceWorker::new();
        let (started_tx,started_rx)=mpsc::channel();
        let (release_tx,release_rx)=mpsc::channel();
        worker.sender.send(PersistenceJob::Pause(started_tx,release_rx)).unwrap();
        started_rx.recv_timeout(Duration::from_secs(2)).unwrap();
        let before=std::time::Instant::now();
        let last = AppSettings { window_width: 1444, ..AppSettings::default() };
        worker.sender.send(PersistenceJob::Settings(path.clone(),last,None)).unwrap();
        let queued_in=before.elapsed();
        let mut heartbeat=0;
        let mut queue=(0..96).map(|n|n.to_string()).collect();
        for _ in 0..3 { heartbeat+=take_ipc_batch(&mut queue).len(); }
        let not_written=!path.exists();
        release_tx.send(()).unwrap();
        worker.flush().unwrap();
        assert_eq!(heartbeat,96);
        assert!(not_written && queued_in<Duration::from_millis(50));
        assert_eq!(AppSettings::load_from_path(&path).unwrap().window_width,1444);
        drop(worker);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn replace_hotkey_hook_installs_new_before_dropping_old_and_keeps_old_on_failure() {
        struct MockHook {
            id: u32,
            events: Rc<RefCell<Vec<String>>>,
        }
        impl Drop for MockHook {
            fn drop(&mut self) {
                self.events.borrow_mut().push(format!("drop-{}", self.id));
            }
        }

        let events = Rc::new(RefCell::new(Vec::new()));
        let mut slot = Some(MockHook {
            id: 1,
            events: Rc::clone(&events),
        });

        let err_res = replace_hotkey_hook(&mut slot, || -> Result<MockHook, &'static str> {
            events.borrow_mut().push("install-fail".to_owned());
            Err("boom")
        });
        assert!(err_res.is_err());
        assert_eq!(slot.as_ref().map(|h| h.id), Some(1));
        assert_eq!(*events.borrow(), vec!["install-fail"]);

        let ok_res = replace_hotkey_hook(&mut slot, || -> Result<MockHook, &'static str> {
            events.borrow_mut().push("install-2".to_owned());
            Ok(MockHook {
                id: 2,
                events: Rc::clone(&events),
            })
        });
        assert!(ok_res.is_ok());
        assert_eq!(slot.as_ref().map(|h| h.id), Some(2));
        assert_eq!(
            *events.borrow(),
            vec!["install-fail", "install-2", "drop-1"]
        );
    }

    #[test]
    fn startup_checks_existing_instance_before_elevation_and_reacquires_on_cancel() {
        // Already running: never prompts for elevation.
        let events = RefCell::new(Vec::new());
        let res = acquire_instance_and_maybe_elevate(
            true,
            || {
                events.borrow_mut().push("acquire");
                Ok(None::<u32>)
            },
            |_| events.borrow_mut().push("release"),
            || {
                events.borrow_mut().push("relaunch");
                Ok(())
            },
        );
        assert_eq!(res, None);
        assert_eq!(*events.borrow(), vec!["acquire"]);

        // Elevation accepted: acquires, releases mutex, relaunches, exits.
        let events = RefCell::new(Vec::new());
        let res = acquire_instance_and_maybe_elevate(
            true,
            || {
                events.borrow_mut().push("acquire");
                Ok(Some(1u32))
            },
            |_| events.borrow_mut().push("release"),
            || {
                events.borrow_mut().push("relaunch");
                Ok(())
            },
        );
        assert_eq!(res, None);
        assert_eq!(*events.borrow(), vec!["acquire", "release", "relaunch"]);

        // Elevation declined: releases before UAC, then takes mutex back and continues.
        let events = RefCell::new(Vec::new());
        let mut next = 1u32;
        let res = acquire_instance_and_maybe_elevate(
            true,
            || {
                events.borrow_mut().push("acquire");
                let id = next;
                next += 1;
                Ok(Some(id))
            },
            |_| events.borrow_mut().push("release"),
            || {
                events.borrow_mut().push("relaunch");
                Err("canceled".to_owned())
            },
        );
        assert_eq!(res, Some(2));
        assert_eq!(*events.borrow(), vec!["acquire", "release", "relaunch", "acquire"]);
    }

    #[test]
    fn profile_save_tracker_rolls_back_failed_save_without_discarding_newer_edit() {
        let mut settings = AppSettings::default();
        let p0 = GameProfile {
            id: "game".to_owned(),
            title: "Saved".to_owned(),
            ..Default::default()
        };
        settings.profiles.push(p0.clone());

        let mut tracker = ProfileSaveTracker::default();
        // Failed edit rolls back to last saved profile.
        let p1 = GameProfile { title: "Unsaved1".to_owned(), ..p0.clone() };
        settings.profiles[1] = p1.clone();
        tracker.begin("game", "1".to_owned(), Some(p0.clone()), p1);
        assert!(tracker.finish("game", "1", false, &mut settings));
        assert_eq!(settings.profiles[1].title, "Saved");

        // Newer edit supersedes failed earlier edit and is kept when it succeeds.
        let p1 = GameProfile { title: "Unsaved1".to_owned(), ..p0.clone() };
        let p2 = GameProfile { title: "Saved2".to_owned(), ..p0.clone() };
        settings.profiles[1] = p1.clone();
        tracker.begin("game", "2".to_owned(), Some(p0), p1.clone());
        settings.profiles[1] = p2.clone();
        tracker.begin("game", "3".to_owned(), Some(p1), p2.clone());
        assert!(!tracker.finish("game", "2", false, &mut settings));
        assert_eq!(settings.profiles[1].title, "Saved2");
        assert!(!tracker.finish("game", "3", true, &mut settings));
        assert_eq!(settings.profiles[1].title, "Saved2");

        // If rev 4 succeeds and rev 5 fails, rollback lands on rev 4 (last saved), not p0.
        let p3 = GameProfile { title: "Saved3".to_owned(), ..p2.clone() };
        let p4 = GameProfile { title: "Unsaved4".to_owned(), ..p3.clone() };
        settings.profiles[1] = p3.clone();
        tracker.begin("game", "4".to_owned(), Some(p2), p3.clone());
        settings.profiles[1] = p4.clone();
        tracker.begin("game", "5".to_owned(), Some(p3), p4);
        assert!(!tracker.finish("game", "4", true, &mut settings));
        assert!(tracker.finish("game", "5", false, &mut settings));
        assert_eq!(settings.profiles[1].title, "Saved3");

        // Failed creation of a brand new profile removes it.
        let fresh = GameProfile { id: "new".to_owned(), title: "New".to_owned(), ..Default::default() };
        settings.profiles.push(fresh.clone());
        tracker.begin("new", "6".to_owned(), None, fresh);
        assert!(tracker.finish("new", "6", false, &mut settings));
        assert!(settings.profiles.iter().all(|p| p.id != "new"));
    }

    #[test]
    fn engine_config_reset_clears_load_error_only_when_written() {
        let dir = std::env::temp_dir().join(format!("flowscale-reset-ini-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let blocker = dir.join("blocker");
        std::fs::write(&blocker, "file").unwrap();

        let worker = PersistenceWorker::new();
        let mut cfg = EngineConfig::default();
        cfg.lsfg.ui_detection_rate = 5;
        let mut load_err = Some("corrupt config.ini".to_owned());

        // Failed write preserves load_error and leaves in-memory config unchanged.
        let bad_path = blocker.join("config.ini");
        let failed = apply_engine_config_reset(&mut cfg, &mut load_err, |def| {
            worker.commit_engine_config_at(bad_path, def)
        });
        assert!(failed.is_err());
        assert!(load_err.is_some());
        assert_eq!(cfg.lsfg.ui_detection_rate, 5);

        // Successful write writes defaults to disk and clears load_error.
        let good_path = dir.join("config.ini");
        let ok = apply_engine_config_reset(&mut cfg, &mut load_err, |def| {
            worker.commit_engine_config_at(good_path.clone(), def)
        });
        assert!(ok.is_ok());
        assert_eq!(load_err, None);
        assert_eq!(cfg, EngineConfig::default());
        assert!(bridge::load_engine_config_checked_at(&good_path).1.is_none());

        drop(worker);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
