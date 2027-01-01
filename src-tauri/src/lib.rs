mod dictation;
mod win_hook;
mod win_input;

use dictation::{
    ActiveSession, DictationCallbacks, DictationTarget, MicTestHandle, NotesLivePayload,
    OverlayPayload,
};
use murmur_core::asr::{AsrEngine, ModelPaths};
use murmur_core::storage::{HistoryEntry, Note, Settings, Store};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, State, WindowEvent};
use win_hook::{HookAction, HookHandle};

const TRAY_ID: &str = "murmur-tray";

const TRAY_IDLE_DARK: &[u8] = include_bytes!("../icons/tray/tray-idle-dark-32.png");
const TRAY_IDLE_LIGHT: &[u8] = include_bytes!("../icons/tray/tray-idle-light-32.png");
const TRAY_LISTENING_DARK: &[u8] = include_bytes!("../icons/tray/tray-listening-dark-32.png");
const TRAY_LISTENING_LIGHT: &[u8] = include_bytes!("../icons/tray/tray-listening-light-32.png");
const TRAY_HANDSFREE_DARK: &[u8] = include_bytes!("../icons/tray/tray-handsfree-dark-32.png");
const TRAY_HANDSFREE_LIGHT: &[u8] = include_bytes!("../icons/tray/tray-handsfree-light-32.png");
const TRAY_ERROR_DARK: &[u8] = include_bytes!("../icons/tray/tray-error-dark-32.png");
const TRAY_ERROR_LIGHT: &[u8] = include_bytes!("../icons/tray/tray-error-light-32.png");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayState {
    Idle,
    Listening,
    HandsFree,
    Error,
}

fn tray_icon_bytes(state: TrayState, light_taskbar: bool) -> &'static [u8] {
    match (state, light_taskbar) {
        (TrayState::Idle, false) => TRAY_IDLE_DARK,
        (TrayState::Idle, true) => TRAY_IDLE_LIGHT,
        (TrayState::Listening, false) => TRAY_LISTENING_DARK,
        (TrayState::Listening, true) => TRAY_LISTENING_LIGHT,
        (TrayState::HandsFree, false) => TRAY_HANDSFREE_DARK,
        (TrayState::HandsFree, true) => TRAY_HANDSFREE_LIGHT,
        (TrayState::Error, false) => TRAY_ERROR_DARK,
        (TrayState::Error, true) => TRAY_ERROR_LIGHT,
    }
}

fn apply_tray_icon(app: &AppHandle, state: TrayState) {
    let shared = app.state::<Arc<SharedState>>();
    *shared.tray_state.lock().unwrap() = state;
    let light = shared.taskbar_light.load(Ordering::Relaxed);
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        if let Ok(img) = Image::from_bytes(tray_icon_bytes(state, light)) {
            let _ = tray.set_icon(Some(img));
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct EngineStatus {
    pub ready: bool,
    pub loading: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AppStateSnapshot {
    pub settings: Settings,
    pub notes: Vec<Note>,
    pub history: Vec<HistoryEntry>,
    pub mics: Vec<String>,
    pub engine: EngineStatus,
    pub data_dir: String,
    pub log_path: String,
}

pub struct SharedState {
    pub store: Store,
    pub log_dir: PathBuf,
    pub engine: Mutex<Option<Arc<AsrEngine>>>,
    pub engine_status: Mutex<EngineStatus>,
    pub active_session: Mutex<Option<ActiveSession>>,
    pub mic_test: Mutex<Option<MicTestHandle>>,
    pub hook: Mutex<Option<HookHandle>>,
    pub tray_state: Mutex<TrayState>,
    pub taskbar_light: AtomicBool,
    pub overlay_gen: AtomicU64,
}

fn resolve_models_dir(app: &AppHandle) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(res_dir) = app.path().resource_dir() {
        candidates.push(res_dir.join("models"));
        candidates.push(res_dir.join("resources").join("models"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            candidates.push(parent.join("models"));
            candidates.push(parent.join("resources").join("models"));
        }
    }
    if let Ok(env_dir) = std::env::var("MURMUR_MODELS_DIR") {
        candidates.push(PathBuf::from(env_dir));
    }
    candidates.into_iter().find(|p| p.join("en-ru-uk.tzf").exists())
}

fn show_main_window(app: &AppHandle, tab: Option<&str>) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
        let _ = win.emit("main-shown", ());
        if let Some(t) = tab {
            let _ = win.emit("navigate-tab", t);
            let _ = app.emit("navigate-tab", t);
            let js = format!(
                "if (window.__murmurNavigate) {{ window.__murmurNavigate({t:?}); }}"
            );
            let _ = win.eval(&js);
        }
    }
}

fn is_main_window_focused(app: &AppHandle) -> bool {
    if let Some(win) = app.get_webview_window("main") {
        if !win.is_visible().unwrap_or(false) {
            return false;
        }
        #[cfg(windows)]
        {
            if let Ok(hwnd) = win.hwnd() {
                if win_input::is_window_foreground(hwnd.0 as isize) {
                    return true;
                }
            }
        }
        return win.is_focused().unwrap_or(false);
    }
    false
}

fn sync_overlay_accent(app: &AppHandle, accent: &str) {
    if let Some(win) = app.get_webview_window("overlay") {
        let _ = win.emit("accent-changed", accent);
        let js = format!("if (window.__murmurSetAccent) {{ window.__murmurSetAccent({accent:?}); }}");
        let _ = win.eval(&js);
    }
}

fn sync_overlay_theme(app: &AppHandle, theme_str: &str) {
    if let Some(win) = app.get_webview_window("overlay") {
        let _ = win.emit("theme-changed", theme_str);
        let js = format!(
            "if (window.__murmurSetTheme) {{ window.__murmurSetTheme({theme_str:?}); }}"
        );
        let _ = win.eval(&js);
    }
}

/// Reliably shows the bottom-center floating overlay pill (560 × 96 px transparent canvas)
/// on the primary monitor's work area with DPI scaling, calling Tauri's win.show() so WebView2
/// renders AND keeping WS_EX_NOACTIVATE so focus is never stolen from the user's active app.
fn show_overlay(app: &AppHandle) -> u64 {
    let shared = app.state::<Arc<SharedState>>();
    let ov_gen = shared.overlay_gen.fetch_add(1, Ordering::SeqCst) + 1;
    let settings = shared.store.load_settings();
    sync_overlay_theme(app, settings.theme.as_str());
    sync_overlay_accent(app, settings.accent.as_str());

    let Some(win) = app.get_webview_window("overlay") else {
        return ov_gen;
    };

    let scale = win
        .primary_monitor()
        .ok()
        .flatten()
        .map(|m| m.scale_factor())
        .or_else(|| win.scale_factor().ok())
        .unwrap_or(1.0);

    let phys_w = (560.0 * scale).round() as i32;
    let phys_h = (96.0 * scale).round() as i32;
    let margin_bottom = (20.0 * scale).round() as i32;

    let (x, y) = if let Some((left, _top, right, bottom)) = win_input::primary_work_area() {
        let work_w = right - left;
        (left + (work_w - phys_w) / 2, (bottom - phys_h - margin_bottom).max(0))
    } else if let Ok(Some(mon)) = win.primary_monitor() {
        let size = mon.size();
        let pos = mon.position();
        (
            pos.x + (size.width as i32 - phys_w) / 2,
            (pos.y + size.height as i32 - phys_h - (70.0 * scale).round() as i32).max(0),
        )
    } else {
        (400, 600)
    };

    #[cfg(windows)]
    if let Ok(hwnd) = win.hwnd() {
        win_input::prepare_overlay_no_activate(hwnd.0 as isize);
    }

    let _ = win.set_size(PhysicalSize::new(phys_w as u32, phys_h as u32));
    let _ = win.set_position(PhysicalPosition::new(x, y));
    let _ = win.set_always_on_top(true);
    // CRITICAL: win.show() sets WebView2's ICoreWebView2Controller::IsVisible = TRUE so the pill paints!
    let _ = win.show();

    #[cfg(windows)]
    if let Ok(hwnd) = win.hwnd() {
        win_input::position_overlay_topmost_no_activate(hwnd.0 as isize, x, y, phys_w, phys_h);
    }

    ov_gen
}

fn hide_overlay_if_gen(app: &AppHandle, expected_gen: u64) {
    let shared = app.state::<Arc<SharedState>>();
    if shared.overlay_gen.load(Ordering::SeqCst) != expected_gen {
        return;
    }
    if let Some(win) = app.get_webview_window("overlay") {
        let _ = win.hide();
    }
}

#[allow(dead_code)]
fn hide_overlay(app: &AppHandle) {
    let shared = app.state::<Arc<SharedState>>();
    shared.overlay_gen.fetch_add(1, Ordering::SeqCst);
    if let Some(win) = app.get_webview_window("overlay") {
        let _ = win.hide();
    }
}

fn emit_overlay_state(app: &AppHandle, payload: &OverlayPayload) {
    if let Some(win) = app.get_webview_window("overlay") {
        let _ = win.emit("overlay-state", payload);
        if let Ok(json) = serde_json::to_string(payload) {
            let js = format!(
                "if (window.__murmurOverlayUpdate) {{ window.__murmurOverlayUpdate({json}); }}"
            );
            let _ = win.eval(&js);
        }
    }
}

fn begin_dictation(app: &AppHandle, target: DictationTarget, hands_free: bool) -> Result<(), String> {
    let state = app.state::<Arc<SharedState>>();

    if state.active_session.lock().unwrap().is_some() {
        return Ok(());
    }
    if target == DictationTarget::Welcome && WELCOME_MODE.load(Ordering::SeqCst) != 2 {
        return Ok(());
    }

    // Stop any active mic test before capturing for dictation
    if let Some(mt) = state.mic_test.lock().unwrap().take() {
        mt.stop();
    }

    // Capture foreground process name BEFORE showing overlay or touching anything
    let target_app = if target == DictationTarget::Global {
        win_input::foreground_process_name()
    } else {
        None
    };
    let result = begin_dictation_inner(app, target, hands_free, target_app);
    if target == DictationTarget::Welcome {
        if let Err(ref e) = result {
            eprintln!("Welcome dictation could not start: {e}");
            let loading = state.engine_status.lock().unwrap().loading;
            welcome_message(app, if loading {
                "Murmur is still getting ready. Please wait a moment and try again.".into()
            } else {
                "We couldn't start listening. Check your microphone, or go back and choose another one.".into()
            });
        }
    }
    result
}

fn begin_dictation_inner(app: &AppHandle, target: DictationTarget, hands_free: bool, target_app: Option<String>) -> Result<(), String> {
    let state = app.state::<Arc<SharedState>>();

    let engine = match state.engine.lock().unwrap().clone() {
        Some(e) => e,
        None => {
            let msg = state
                .engine_status
                .lock()
                .unwrap()
                .error
                .clone()
                .unwrap_or_else(|| "Speech engine is still loading…".to_string());
            if target == DictationTarget::Global {
                let ov_gen = show_overlay(app);
                apply_tray_icon(app, TrayState::Error);
                emit_overlay_state(
                    app,
                    &OverlayPayload {
                        state: "error".into(),
                        text: msg.clone(),
                        bars: vec![0.0; 8],
                        hint: "Wait a moment and try again".into(),
                    },
                );
                let app2 = app.clone();
                thread::spawn(move || {
                    thread::sleep(Duration::from_millis(3200));
                    hide_overlay_if_gen(&app2, ov_gen);
                    let st = app2.state::<Arc<SharedState>>();
                    if st.active_session.lock().unwrap().is_none() {
                        apply_tray_icon(&app2, TrayState::Idle);
                    }
                });
            }
            return Err(msg);
        }
    };

    let settings = state.store.load_settings();
    let overlay_gen = if target == DictationTarget::Global {
        let ov_gen = show_overlay(app);
        emit_overlay_state(
            app,
            &OverlayPayload {
                state: if hands_free { "hands_free".into() } else { "listening".into() },
                text: String::new(),
                bars: vec![0.12; 8],
                hint: if hands_free {
                    "Tap key or Stop to finish · Esc to cancel".into()
                } else {
                    "Release to type · Esc to cancel".into()
                },
            },
        );
        ov_gen
    } else {
        state.overlay_gen.load(Ordering::SeqCst)
    };

    apply_tray_icon(
        app,
        if hands_free {
            TrayState::HandsFree
        } else {
            TrayState::Listening
        },
    );

    if let Some(ref h) = *state.hook.lock().unwrap() {
        h.set_dictating(true);
    }

    let app_ov = app.clone();
    let app_notes = app.clone();
    let app_done = app.clone();
    let app_cancel = app.clone();
    let app_err = app.clone();

    let session = dictation::start_session(
        engine,
        settings.mic_device.clone(),
        settings.custom_names.clone(),
        target,
        hands_free,
        DictationCallbacks {
            on_overlay: Box::new(move |payload| {
                emit_overlay_state(&app_ov, &payload);
            }),
            on_notes_live: Box::new({
                // The target is known for the whole session.
                let is_welcome = target == DictationTarget::Welcome;
                move |mut payload: NotesLivePayload| {
                    if is_welcome {
                        if let Some(ref err) = payload.error {
                            eprintln!("Welcome dictation error: {err}");
                            payload.error = Some("We couldn't hear your microphone. Go back and try another microphone.".into());
                        }
                        let _ = app_notes.emit("welcome-dictation", payload);
                    } else {
                        let _ = app_notes.emit("notes-live", payload);
                    }
                }
            }}),
            on_complete: Box::new(move |tgt, text, duration_ms| {
                let st = app_done.state::<Arc<SharedState>>();
                *st.active_session.lock().unwrap() = None;
                if let Some(ref h) = *st.hook.lock().unwrap() {
                    h.set_dictating(false);
                }
                apply_tray_icon(&app_done, TrayState::Idle);

                // Practice dictation stays in the welcome screen and isn't saved or pasted.
                if tgt == DictationTarget::Welcome {
                    return;
                }
                let trimmed = text.trim();
                if !trimmed.is_empty() {
                    let mode_name = if tgt == DictationTarget::Notes {
                        "notes"
                    } else if hands_free {
                        "hands_free"
                    } else {
                        "dictation"
                    };
                    let _ = st.store.add_history(
                        trimmed.to_string(),
                        duration_ms,
                        mode_name,
                        target_app.clone(),
                    );
                    let _ = app_done.emit("history-updated", st.store.load_history());

                    if tgt == DictationTarget::Global {
                        let cur_settings = st.store.load_settings();
                        if let Err(e) = win_input::insert_text(trimmed, &cur_settings.insert_method) {
                            eprintln!("Text insertion failed: {e}");
                        }
                        emit_overlay_state(
                            &app_done,
                            &OverlayPayload {
                                state: "inserted".into(),
                                text: "Inserted".into(),
                                bars: vec![],
                                hint: "Saved to History".into(),
                            },
                        );
                        let app2 = app_done.clone();
                        thread::spawn(move || {
                            thread::sleep(Duration::from_millis(650));
                            hide_overlay_if_gen(&app2, overlay_gen);
                        });
                    }
                } else if tgt == DictationTarget::Global {
                    hide_overlay_if_gen(&app_done, overlay_gen);
                }
            }),
            on_cancelled: Box::new(move |tgt| {
                let st = app_cancel.state::<Arc<SharedState>>();
                *st.active_session.lock().unwrap() = None;
                if let Some(ref h) = *st.hook.lock().unwrap() {
                    h.set_dictating(false);
                }
                apply_tray_icon(&app_cancel, TrayState::Idle);

                if tgt == DictationTarget::Global {
                    emit_overlay_state(
                        &app_cancel,
                        &OverlayPayload {
                            state: "cancelled".into(),
                            text: "Cancelled".into(),
                            bars: vec![],
                            hint: "Nothing typed".into(),
                        },
                    );
                    let app2 = app_cancel.clone();
                    thread::spawn(move || {
                        thread::sleep(Duration::from_millis(550));
                        hide_overlay_if_gen(&app2, overlay_gen);
                    });
                }
            }),
            on_error: Box::new(move |tgt, err| {
                let st = app_err.state::<Arc<SharedState>>();
                *st.active_session.lock().unwrap() = None;
                if let Some(ref h) = *st.hook.lock().unwrap() {
                    h.set_dictating(false);
                }
                apply_tray_icon(&app_err, TrayState::Error);

                if tgt == DictationTarget::Global {
                    emit_overlay_state(
                        &app_err,
                        &OverlayPayload {
                            state: "error".into(),
                            text: err,
                            bars: vec![],
                            hint: "Open Settings → Microphone to pick a device".into(),
                        },
                    );
                    let app2 = app_err.clone();
                    thread::spawn(move || {
                        thread::sleep(Duration::from_millis(3200));
                        hide_overlay_if_gen(&app2, overlay_gen);
                        let st2 = app2.state::<Arc<SharedState>>();
                        if st2.active_session.lock().unwrap().is_none() {
                            apply_tray_icon(&app2, TrayState::Idle);
                        }
                    });
                } else {
                    let _ = app_err.emit(
                        if tgt == DictationTarget::Welcome { "welcome-dictation" } else { "notes-live" },
                        NotesLivePayload {
                            active: false,
                            phase: "idle".into(),
                            live_text: String::new(),
                            committed_delta: None,
                            final_text: None,
                            bars: vec![0.0; 8],
                            error: Some(if tgt == DictationTarget::Welcome {
                                eprintln!("Welcome dictation error: {err}");
                                "We couldn't hear your microphone. Go back and try another microphone.".into()
                            } else {
                                err
                            }),
                        },
                    );
                    let app2 = app_err.clone();
                    thread::spawn(move || {
                        thread::sleep(Duration::from_millis(3200));
                        let st2 = app2.state::<Arc<SharedState>>();
                        if st2.active_session.lock().unwrap().is_none() {
                            apply_tray_icon(&app2, TrayState::Idle);
                        }
                    });
                }
            }),
        },
    )?;

    *state.active_session.lock().unwrap() = Some(session);
    Ok(())
}

// 0 = welcome closed, 1 = welcome open, 2 = welcome practice step.
static WELCOME_MODE: AtomicU8 = AtomicU8::new(0);

fn hotkey_target(app: &AppHandle) -> DictationTarget {
    if is_main_window_focused(app) {
        if WELCOME_MODE.load(Ordering::SeqCst) != 0 {
            DictationTarget::Welcome
        } else {
            DictationTarget::Notes
        }
    } else {
        DictationTarget::Global
    }
}

fn welcome_message(app: &AppHandle, error: String) {
    let _ = app.emit(
        "welcome-dictation",
        NotesLivePayload {
            active: false,
            phase: "idle".into(),
            live_text: String::new(),
            committed_delta: None,
            final_text: None,
            bars: vec![],
            error: Some(error),
        },
    );
}

fn cancel_welcome_dictation(app: &AppHandle) {
    let state = app.state::<Arc<SharedState>>();
    if let Some(sess) = state.active_session.lock().unwrap().as_ref() {
        if sess.target == DictationTarget::Welcome {
            sess.cancel();
        }
    }
}

#[tauri::command]
fn set_welcome_mode(step: u8, app: AppHandle) {
    let mode = match step {
        0 => 0,
        2 => 2,
        _ => 1,
    };
    let prev = WELCOME_MODE.swap(mode, Ordering::SeqCst);
    win_hook::set_welcome_trial(mode == 2);
    if prev == 2 && mode != 2 {
        cancel_welcome_dictation(&app);
    }
}

#[tauri::command]
fn change_welcome_options(
    mic_device: Option<String>,
    change_mic: bool,
    hotkey: Option<murmur_core::storage::HotkeyPreset>,
    state: State<'_, Arc<SharedState>>,
) -> Result<Settings, String> {
    let mut settings = state.store.load_settings();
    if change_mic {
        settings.mic_device = mic_device;
    }
    if let Some(h) = hotkey {
        settings.hotkey = h;
        if let Some(ref hook) = *state.hook.lock().unwrap() {
            hook.update_config(
                settings.hotkey.clone(),
                settings.notes_hotkey.clone(),
                settings.solo_hold_ms,
                settings.debug_key_log,
            );
        }
    }
    state.store.save_settings(&settings)?;
    Ok(settings)
}

fn save_welcome_hotkey(app: &AppHandle, hotkey: murmur_core::storage::HotkeyPreset) {
    let state = app.state::<Arc<SharedState>>();
    let mut settings = state.store.load_settings();
    settings.hotkey = hotkey;
    match state.store.save_settings(&settings) {
        Ok(()) => {
            let _ = app.emit("welcome-settings", settings);
        }
        Err(e) => {
            eprintln!("Could not save welcome settings: {e}");
            let _ = app.emit("welcome-settings", settings);
        }
    }
}

#[tauri::command]
fn finish_welcome(hide_to_tray: bool, app: AppHandle, state: State<'_, Arc<SharedState>>) -> Result<Settings, String> {
    let mut settings = state.store.load_settings();
    settings.onboarding_done = true;
    state.store.save_settings(&settings)?;

    WELCOME_MODE.store(0, Ordering::SeqCst);
    win_hook::set_welcome_trial(false);
    cancel_welcome_dictation(&app);
    if let Some(mt) = state.mic_test.lock().unwrap().take() {
        mt.stop();
    }
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let key = match &settings.hotkey {
            murmur_core::storage::HotkeyPreset::RawCopilot => "the Copilot key".to_string(),
            murmur_core::storage::HotkeyPreset::RightCtrlAlone => "Right Ctrl".to_string(),
            murmur_core::storage::HotkeyPreset::LeftCtrlAlone => "Left Ctrl".to_string(),
            murmur_core::storage::HotkeyPreset::CtrlShiftSpace => "Ctrl+Shift+Space".to_string(),
            murmur_core::storage::HotkeyPreset::CtrlWin => "Ctrl+Win".to_string(),
            murmur_core::storage::HotkeyPreset::CustomVk(_) => "your dictation key".to_string(),
        };
        let _ = tray.set_tooltip(Some(format!("Murmur is running — hold {key} and speak")));
    }
    if hide_to_tray {
        if let Some(win) = app.get_webview_window("main") {
            win.hide().map_err(|e| e.to_string())?;
        }
    }
    Ok(settings)
}

fn finish_dictation(app: &AppHandle) {
    let state = app.state::<Arc<SharedState>>();
    if let Some(sess) = state.active_session.lock().unwrap().as_ref() {
        sess.finish();
    }
}

fn cancel_dictation(app: &AppHandle) {
    let state = app.state::<Arc<SharedState>>();
    if let Some(sess) = state.active_session.lock().unwrap().as_ref() {
        sess.cancel();
    }
}

#[tauri::command]
fn get_app_state(state: State<'_, Arc<SharedState>>) -> AppStateSnapshot {
    AppStateSnapshot {
        settings: state.store.load_settings(),
        notes: state.store.load_notes(),
        history: state.store.load_history(),
        mics: dictation::list_input_devices(),
        engine: state.engine_status.lock().unwrap().clone(),
        data_dir: state.store.dir().display().to_string(),
        log_path: state.log_dir.join("keys.log").display().to_string(),
    }
}

#[tauri::command]
fn get_engine_status(state: State<'_, Arc<SharedState>>) -> EngineStatus {
    state.engine_status.lock().unwrap().clone()
}

#[tauri::command]
fn list_mics() -> Vec<String> {
    dictation::list_input_devices()
}

#[tauri::command]
fn save_settings(
    settings: Settings,
    app: AppHandle,
    state: State<'_, Arc<SharedState>>,
) -> Result<Settings, String> {
    let prev = state.store.load_settings();
    state.store.save_settings(&settings)?;
    if let Some(ref h) = *state.hook.lock().unwrap() {
        h.update_config(
            settings.hotkey.clone(),
            settings.notes_hotkey.clone(),
            settings.solo_hold_ms,
            settings.debug_key_log,
        );
    }
    if prev.start_with_windows != settings.start_with_windows {
        let _ = win_input::set_start_with_windows(settings.start_with_windows);
    }
    if prev.theme != settings.theme {
        sync_overlay_theme(&app, settings.theme.as_str());
    }
    if prev.accent != settings.accent {
        sync_overlay_accent(&app, settings.accent.as_str());
    }
    Ok(settings)
}

#[tauri::command]
fn save_note(
    id: Option<String>,
    content: String,
    state: State<'_, Arc<SharedState>>,
) -> Result<Note, String> {
    state.store.upsert_note(id, content)
}

#[tauri::command]
fn delete_note(id: String, state: State<'_, Arc<SharedState>>) -> Result<Vec<Note>, String> {
    state.store.delete_note(&id)?;
    Ok(state.store.load_notes())
}

#[tauri::command]
fn search_notes(query: String, state: State<'_, Arc<SharedState>>) -> Vec<Note> {
    state.store.search_notes(&query)
}

#[tauri::command]
fn list_history(state: State<'_, Arc<SharedState>>) -> Vec<HistoryEntry> {
    state.store.load_history()
}

#[tauri::command]
fn delete_history_item(
    id: String,
    state: State<'_, Arc<SharedState>>,
) -> Result<Vec<HistoryEntry>, String> {
    state.store.delete_history_item(&id)
}

#[tauri::command]
fn reinsert_history_text(
    text: String,
    app: AppHandle,
    state: State<'_, Arc<SharedState>>,
) -> Result<(), String> {
    let trimmed = text.trim().to_string();
    if trimmed.is_empty() {
        return Ok(());
    }
    let method = state.store.load_settings().insert_method;
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.hide();
    }
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(180));
        if let Err(e) = win_input::insert_text(&trimmed, &method) {
            eprintln!("Re-insert text failed: {e}");
        }
    });
    Ok(())
}

#[tauri::command]
fn clear_history(state: State<'_, Arc<SharedState>>) -> Result<(), String> {
    state.store.clear_history()
}

#[tauri::command]
fn copy_text(text: String) -> Result<(), String> {
    let mut cb = arboard::Clipboard::new().map_err(|e| format!("Clipboard error: {e}"))?;
    cb.set_text(text).map_err(|e| format!("Clipboard write error: {e}"))
}

#[tauri::command]
fn start_notes_dictation(app: AppHandle) -> Result<(), String> {
    begin_dictation(&app, DictationTarget::Notes, true)
}

#[tauri::command]
fn stop_notes_dictation(app: AppHandle) {
    finish_dictation(&app);
}

#[tauri::command]
fn stop_dictation(app: AppHandle) {
    finish_dictation(&app);
}

#[tauri::command]
fn toggle_global_dictation(app: AppHandle) -> Result<bool, String> {
    let state = app.state::<Arc<SharedState>>();
    let active = state.active_session.lock().unwrap().is_some();
    if active {
        finish_dictation(&app);
        Ok(false)
    } else {
        let target = hotkey_target(&app);
        begin_dictation(&app, target, true)?;
        Ok(true)
    }
}

#[tauri::command]
fn start_mic_test(
    device: Option<String>,
    app: AppHandle,
    state: State<'_, Arc<SharedState>>,
) -> Result<(), String> {
    if let Some(prev) = state.mic_test.lock().unwrap().take() {
        prev.stop();
    }
    let app_cb = app.clone();
    let handle = dictation::start_mic_test(device, move |level| {
        let _ = app_cb.emit("mic-level", level);
    })?;
    *state.mic_test.lock().unwrap() = Some(handle);
    Ok(())
}

#[tauri::command]
fn stop_mic_test(state: State<'_, Arc<SharedState>>) {
    if let Some(mt) = state.mic_test.lock().unwrap().take() {
        mt.stop();
    }
}

#[tauri::command]
fn open_folder(kind: String, state: State<'_, Arc<SharedState>>) -> Result<(), String> {
    let path = match kind.as_str() {
        "logs" => state.log_dir.as_path(),
        "data" => state.store.dir(),
        _ => state.store.dir(),
    };
    win_input::open_folder(path)
}

#[tauri::command]
fn set_key_probe(enabled: bool, state: State<'_, Arc<SharedState>>) {
    if let Some(ref h) = *state.hook.lock().unwrap() {
        h.set_probe(enabled);
    }
}

#[tauri::command]
fn test_overlay(app: AppHandle) {
    let ov_gen = show_overlay(&app);
    emit_overlay_state(
        &app,
        &OverlayPayload {
            state: "listening".into(),
            text: "Overlay pill is working cleanly".into(),
            bars: vec![0.30, 0.62, 0.90, 0.55, 0.85, 0.45, 0.72, 0.38],
            hint: "Release to type · Esc to cancel".into(),
        },
    );
    let app2 = app.clone();
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(2400));
        let st = app2.state::<Arc<SharedState>>();
        if st.active_session.lock().unwrap().is_none() {
            hide_overlay_if_gen(&app2, ov_gen);
        }
    });
}

pub fn run() {
    let start_minimized = std::env::args().any(|a| a == "--minimized");

    tauri::Builder::default()
        .setup(move |app| {
            let app_handle = app.handle().clone();

            let data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::env::temp_dir().join("Murmur"));
            let log_dir = std::env::var("APPDATA")
                .map(|p| PathBuf::from(p).join("Murmur").join("logs"))
                .unwrap_or_else(|_| data_dir.join("logs"));

            let store = Store::new(&data_dir).expect("failed to initialize Murmur storage");
            match store.initialize_defaults() {
                Ok(true) => {
                    if let Err(e) = win_input::set_start_with_windows(true) {
                        eprintln!("Could not enable start with Windows: {e}");
                        let mut defaults = store.load_settings();
                        defaults.start_with_windows = false;
                        let _ = store.save_settings(&defaults);
                    }
                }
                Ok(false) => {}
                Err(e) => eprintln!("Could not save default settings: {e}"),
            }
            let initial_settings = store.load_settings();
            if !initial_settings.onboarding_done {
                WELCOME_MODE.store(1, Ordering::SeqCst);
            }
            let initial_light_taskbar = win_input::system_uses_light_theme();

            let shared = Arc::new(SharedState {
                store,
                log_dir: log_dir.clone(),
                engine: Mutex::new(None),
                engine_status: Mutex::new(EngineStatus {
                    ready: false,
                    loading: true,
                    error: None,
                }),
                active_session: Mutex::new(None),
                mic_test: Mutex::new(None),
                hook: Mutex::new(None),
                tray_state: Mutex::new(TrayState::Idle),
                taskbar_light: AtomicBool::new(initial_light_taskbar),
                overlay_gen: AtomicU64::new(0),
            });
            app.manage(shared.clone());

            // Pre-apply WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST on the overlay window
            #[cfg(windows)]
            if let Some(ov) = app.get_webview_window("overlay") {
                if let Ok(hwnd) = ov.hwnd() {
                    win_input::prepare_overlay_no_activate(hwnd.0 as isize);
                }
            }

            #[cfg(windows)]
            if let Some(win) = app.get_webview_window("main") {
                if let Ok(hwnd) = win.hwnd() {
                    win_hook::set_main_hwnd(hwnd.0 as isize);
                }
            }

            // Sync initial theme to overlay window
            sync_overlay_theme(&app_handle, initial_settings.theme.as_str());
            sync_overlay_accent(&app_handle, initial_settings.accent.as_str());

            if start_minimized && initial_settings.onboarding_done {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.hide();
                }
            }

            // Build system tray with taskbar-theme-aware monochrome icon
            let open_notes = MenuItem::with_id(app, "open_notes", "Open Notes  (Ctrl+Alt+N)", true, None::<&str>)?;
            let open_history = MenuItem::with_id(app, "open_history", "History", true, None::<&str>)?;
            let open_settings = MenuItem::with_id(app, "open_settings", "Settings", true, None::<&str>)?;
            let toggle_rec = MenuItem::with_id(app, "toggle_rec", "Start / Stop Dictation", true, None::<&str>)?;
            let sep = PredefinedMenuItem::separator(app)?;
            let quit = MenuItem::with_id(app, "quit", "Quit Murmur", true, None::<&str>)?;

            let tray_menu = Menu::with_items(
                app,
                &[&open_notes, &open_history, &open_settings, &sep, &toggle_rec, &sep, &quit],
            )?;

            let mut tray_builder = TrayIconBuilder::with_id(TRAY_ID)
                .tooltip("Murmur is running — ready to type what you say")
                .menu(&tray_menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open_notes" => show_main_window(app, Some("notes")),
                    "open_history" => show_main_window(app, Some("history")),
                    "open_settings" => show_main_window(app, Some("settings")),
                    "toggle_rec" => {
                        let _ = toggle_global_dictation(app.clone());
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_main_window(tray.app_handle(), None);
                    }
                });

            if let Ok(icon) = Image::from_bytes(tray_icon_bytes(TrayState::Idle, initial_light_taskbar)) {
                tray_builder = tray_builder.icon(icon);
            } else if let Some(icon) = app.default_window_icon().cloned() {
                tray_builder = tray_builder.icon(icon);
            }
            let _ = tray_builder.build(app);

            // Watch Windows taskbar theme (SystemUsesLightTheme) and swap tray icon automatically
            let theme_app = app_handle.clone();
            win_input::spawn_taskbar_theme_watcher(move |is_light| {
                let st = theme_app.state::<Arc<SharedState>>();
                st.taskbar_light.store(is_light, Ordering::Relaxed);
                let cur_state = *st.tray_state.lock().unwrap();
                if let Some(tray) = theme_app.tray_by_id(TRAY_ID) {
                    if let Ok(img) = Image::from_bytes(tray_icon_bytes(cur_state, is_light)) {
                        let _ = tray.set_icon(Some(img));
                    }
                }
            });

            // Start Windows low-level keyboard hook
            let hook_app = app_handle.clone();
            let hook_handle = win_hook::start_hook(
                initial_settings.hotkey.clone(),
                initial_settings.notes_hotkey.clone(),
                initial_settings.solo_hold_ms,
                initial_settings.debug_key_log,
                log_dir,
                move |action| match action {
                    HookAction::StartHold => {
                        let target = hotkey_target(&hook_app);
                        let _ = begin_dictation(&hook_app, target, false);
                    }
                    HookAction::StartHandsFree => {
                        let target = hotkey_target(&hook_app);
                        let _ = begin_dictation(&hook_app, target, true);
                    }
                    HookAction::StopHold | HookAction::StopHandsFree => finish_dictation(&hook_app),
                    HookAction::Cancel => cancel_dictation(&hook_app),
                    HookAction::OpenNotes => show_main_window(&hook_app, Some("notes")),
                    HookAction::WelcomeUseRightCtrl => save_welcome_hotkey(&hook_app, murmur_core::storage::HotkeyPreset::RightCtrlAlone),
                    HookAction::WelcomeUseCopilot => save_welcome_hotkey(&hook_app, murmur_core::storage::HotkeyPreset::RawCopilot),
                    HookAction::KeyProbe(ev) => {
                        let _ = hook_app.emit("hotkey-probe", ev);
                    }
                },
            );
            *shared.hook.lock().unwrap() = Some(hook_handle);

            // Load TinyASR models on a background thread so UI appears immediately
            let load_app = app_handle.clone();
            let load_shared = shared.clone();
            thread::spawn(move || {
                let result = match resolve_models_dir(&load_app) {
                    Some(dir) => match ModelPaths::from_dir(&dir) {
                        Ok(paths) => {
                            let threads = std::thread::available_parallelism()
                                .map(|n| n.get().clamp(2, 4))
                                .unwrap_or(4);
                            AsrEngine::load(&paths, threads).map(Arc::new)
                        }
                        Err(e) => Err(e),
                    },
                    None => Err("Bundled TinyASR models not found in app resources.".to_string()),
                };

                let new_status = match result {
                    Ok(engine) => {
                        *load_shared.engine.lock().unwrap() = Some(engine);
                        EngineStatus {
                            ready: true,
                            loading: false,
                            error: None,
                        }
                    }
                    Err(err) => EngineStatus {
                        ready: false,
                        loading: false,
                        error: Some(err),
                    },
                };
                *load_shared.engine_status.lock().unwrap() = new_status.clone();
                let _ = load_app.emit("engine-status", new_status);
            });

            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    // Stop the microphone if the user closes the window during setup.
                    if WELCOME_MODE.load(Ordering::SeqCst) != 0 {
                        let app = window.app_handle();
                        cancel_welcome_dictation(app);
                        let state = app.state::<Arc<SharedState>>();
                        if let Some(mt) = state.mic_test.lock().unwrap().take() {
                            mt.stop();
                        }
                        let _ = app.emit("welcome-hidden", ());
                    }
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_app_state,
            list_mics,
            save_settings,
            save_note,
            delete_note,
            search_notes,
            list_history,
            delete_history_item,
            reinsert_history_text,
            clear_history,
            copy_text,
            start_notes_dictation,
            stop_notes_dictation,
            stop_dictation,
            toggle_global_dictation,
            start_mic_test,
            stop_mic_test,
            open_folder,
            set_key_probe,
            set_welcome_mode,
            change_welcome_options,
            finish_welcome,
            get_engine_status,
            test_overlay,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Murmur");
}
