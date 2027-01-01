use murmur_core::storage::{HotkeyPreset, NotesHotkeyPreset};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Serialize)]
pub struct KeyProbeEvent {
    pub vk: u32,
    pub name: String,
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub win: bool,
    pub suggested_preset: HotkeyPreset,
}

#[derive(Debug, Clone)]
pub enum HookAction {
    StartHold,
    StopHold,
    StartHandsFree,
    StopHandsFree,
    Cancel,
    OpenNotes,
    WelcomeUseRightCtrl,
    WelcomeUseCopilot,
    KeyProbe(KeyProbeEvent),
}

/// True only while the welcome practice step is open.
static MAIN_HWND: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

pub fn set_main_hwnd(hwnd: isize) {
    MAIN_HWND.store(hwnd, Ordering::SeqCst);
}

static WELCOME_TRIAL: AtomicBool = AtomicBool::new(false);

pub fn set_welcome_trial(enabled: bool) {
    WELCOME_TRIAL.store(enabled, Ordering::SeqCst);
}

pub struct HookConfig {
    pub preset: HotkeyPreset,
    pub notes_hotkey: NotesHotkeyPreset,
    pub solo_hold_ms: u64,
}

pub struct HookHandle {
    config: Arc<Mutex<HookConfig>>,
    probe_enabled: Arc<AtomicBool>,
    dictating_external: Arc<AtomicBool>,
    debug_log_enabled: Arc<AtomicBool>,
}

impl HookHandle {
    pub fn update_config(
        &self,
        preset: HotkeyPreset,
        notes_hotkey: NotesHotkeyPreset,
        solo_hold_ms: u64,
        debug_key_log: bool,
    ) {
        if let Ok(mut cfg) = self.config.lock() {
            cfg.preset = preset;
            cfg.notes_hotkey = notes_hotkey;
            cfg.solo_hold_ms = solo_hold_ms.clamp(120, 800);
        }
        self.debug_log_enabled.store(debug_key_log, Ordering::SeqCst);
    }

    pub fn set_probe(&self, enabled: bool) {
        self.probe_enabled.store(enabled, Ordering::SeqCst);
    }

    pub fn set_dictating(&self, active: bool) {
        self.dictating_external.store(active, Ordering::SeqCst);
    }
}

pub fn vk_friendly_name(vk: u32) -> String {
    match vk {
        0x86 => "F23 (Copilot Key)".into(),
        0xA2 => "Left Ctrl".into(),
        0xA3 => "Right Ctrl".into(),
        0xA0 => "Left Shift".into(),
        0xA1 => "Right Shift".into(),
        0xA4 => "Left Alt".into(),
        0xA5 => "Right Alt".into(),
        0x5B => "Left Win".into(),
        0x5C => "Right Win".into(),
        0x20 => "Space".into(),
        0x1B => "Esc".into(),
        0x14 => "Caps Lock".into(),
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        0x30..=0x39 => format!("{}", (vk as u8) as char),
        0x41..=0x5A => format!("{}", (vk as u8) as char),
        _ => format!("Key 0x{vk:02X}"),
    }
}

pub fn suggest_preset_for_vk(vk: u32) -> HotkeyPreset {
    match vk {
        0x86 => HotkeyPreset::RawCopilot,
        0xA3 => HotkeyPreset::RightCtrlAlone,
        0xA2 => HotkeyPreset::LeftCtrlAlone,
        other => HotkeyPreset::CustomVk(other),
    }
}

#[cfg(windows)]
mod imp {
    use super::*;
    use crate::win_input::{mask_win_key, replay_vk_down, MURMUR_EXTRA_INFO};
    use std::fs::{self, OpenOptions};
    use std::io::Write;
    use std::sync::mpsc::Sender;
    use std::sync::OnceLock;
    use std::thread;
    use std::time::{Duration, Instant};
    use windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, DispatchMessageW, GetMessageW, SetWindowsHookExW, TranslateMessage,
        KBDLLHOOKSTRUCT, MSG, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
    };

    const VK_LCONTROL: u32 = 0xA2;
    const VK_RCONTROL: u32 = 0xA3;
    const VK_LSHIFT: u32 = 0xA0;
    const VK_RSHIFT: u32 = 0xA1;
    const VK_LMENU: u32 = 0xA4;
    const VK_RMENU: u32 = 0xA5;
    const VK_LWIN: u32 = 0x5B;
    const VK_RWIN: u32 = 0x5C;
    const VK_SPACE: u32 = 0x20;
    const VK_ESCAPE: u32 = 0x1B;
    const VK_F23: u32 = 0x86;
    const VK_N: u32 = 0x4E;
    const VK_NONAME: u32 = 0xFF;
    const LLKHF_INJECTED_BIT: u32 = 0x10;

    /// Buffer window (ms) to catch LWin + LShift -> F23 Copilot hardware chord before forwarding Win/Shift.
    const COPILOT_BUFFER_MS: u64 = 60;
    /// Hold threshold for Copilot/custom single keys so tap 1 of a double-tap never starts an empty dictation.
    const COPILOT_HOLD_MS: u64 = 160;
    /// Max gap between tap 1 release and tap 2 press for double-tap hands-free.
    const DOUBLE_TAP_MS: u64 = 380;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Mode {
        Idle,
        PendingSoloHold,
        PendingCopilotHold,
        Holding,
        HandsFree,
    }

    struct HookState {
        lctrl: bool,
        rctrl: bool,
        lshift: bool,
        rshift: bool,
        lalt: bool,
        ralt: bool,
        lwin: bool,
        rwin: bool,
        f23: bool,
        space: bool,
        custom_down: bool,

        mode: Mode,
        press_started: Option<Instant>,
        last_tap_up: Option<Instant>,
        solo_tainted: bool,
        suppress_win_release_until: Option<Instant>,
        notes_hotkey_fired: bool,

        // Copilot chord buffering (LWin + LShift + F23, handles out-of-order ups & autorepeat)
        pending_lwin: Option<Instant>,
        pending_lshift: Option<Instant>,
        copilot_chord_active: bool,
        swallow_copilot_lshift_up: bool,
        swallow_copilot_lwin_up: bool,
        swallow_copilot_ups_until: Option<Instant>,
        welcome_rctrl_started: Option<Instant>,
    }

    impl HookState {
        fn new() -> Self {
            Self {
                lctrl: false,
                rctrl: false,
                lshift: false,
                rshift: false,
                lalt: false,
                ralt: false,
                lwin: false,
                rwin: false,
                f23: false,
                space: false,
                custom_down: false,
                mode: Mode::Idle,
                press_started: None,
                last_tap_up: None,
                solo_tainted: false,
                suppress_win_release_until: None,
                notes_hotkey_fired: false,
                pending_lwin: None,
                pending_lshift: None,
                copilot_chord_active: false,
                swallow_copilot_lshift_up: false,
                swallow_copilot_lwin_up: false,
                swallow_copilot_ups_until: None,
                welcome_rctrl_started: None,
            }
        }

        fn ctrl(&self) -> bool { self.lctrl || self.rctrl }
        fn shift(&self) -> bool { self.lshift || self.rshift }
        fn alt(&self) -> bool { self.lalt || self.ralt }
        fn win(&self) -> bool { self.lwin || self.rwin }

        /// Take any buffered LWin/LShift keys to replay if F23 didn't follow.
        fn take_buffered_chord(&mut self) -> Vec<u32> {
            let mut out = Vec::new();
            if self.pending_lwin.take().is_some() {
                out.push(VK_LWIN);
            }
            if self.pending_lshift.take().is_some() {
                out.push(VK_LSHIFT);
            }
            out
        }
    }

    struct GlobalHookCtx {
        tx: Sender<HookAction>,
        log_tx: Sender<String>,
        started_at: Instant,
        config: Arc<Mutex<HookConfig>>,
        probe_enabled: Arc<AtomicBool>,
        dictating_external: Arc<AtomicBool>,
        debug_log_enabled: Arc<AtomicBool>,
        state: Mutex<HookState>,
    }

    static HOOK_CTX: OnceLock<Arc<GlobalHookCtx>> = OnceLock::new();

    fn is_modifier_vk(vk: u32) -> bool {
        matches!(
            vk,
            VK_LCONTROL | VK_RCONTROL | VK_LSHIFT | VK_RSHIFT | VK_LMENU | VK_RMENU | VK_LWIN | VK_RWIN
        )
    }

    fn update_modifiers(st: &mut HookState, vk: u32, is_down: bool) {
        match vk {
            VK_LCONTROL => st.lctrl = is_down,
            VK_RCONTROL => st.rctrl = is_down,
            VK_LSHIFT => st.lshift = is_down,
            VK_RSHIFT => st.rshift = is_down,
            VK_LMENU => st.lalt = is_down,
            VK_RMENU => st.ralt = is_down,
            VK_LWIN => st.lwin = is_down,
            VK_RWIN => st.rwin = is_down,
            VK_F23 => st.f23 = is_down,
            VK_SPACE => st.space = is_down,
            _ => {}
        }
    }

    unsafe extern "system" fn ll_keyboard_proc(
        code: i32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if code < 0 {
            return unsafe { CallNextHookEx(None, code, wparam, lparam) };
        }

        let Some(ctx) = HOOK_CTX.get() else {
            return unsafe { CallNextHookEx(None, code, wparam, lparam) };
        };

        let kb = unsafe { *(lparam.0 as *const KBDLLHOOKSTRUCT) };
        let vk = kb.vkCode;

        // Ignore our own SendInput events (tagged with MURMUR_EXTRA_INFO) and VK_NONAME mask pulses.
        // Do NOT ignore LLKHF_INJECTED events from keyboard firmware/drivers (Copilot key arrives injected!).
        if kb.dwExtraInfo == MURMUR_EXTRA_INFO || vk == VK_NONAME {
            return unsafe { CallNextHookEx(None, code, wparam, lparam) };
        }

        let msg = wparam.0 as u32;
        let is_down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
        let is_up = msg == WM_KEYUP || msg == WM_SYSKEYUP;
        if !is_down && !is_up {
            return unsafe { CallNextHookEx(None, code, wparam, lparam) };
        }

        let (mut preset, notes_hotkey, solo_hold_ms) = ctx
            .config
            .lock()
            .map(|c| (c.preset.clone(), c.notes_hotkey.clone(), c.solo_hold_ms))
            .unwrap_or((HotkeyPreset::RawCopilot, NotesHotkeyPreset::CtrlAltN, 250));

        let mut swallow = false;
        let mut actions: Vec<HookAction> = Vec::new();
        let mut need_mask_win = false;
        let mut replay_keys: Vec<u32> = Vec::new();
        let now = Instant::now();

        if let Ok(mut st) = ctx.state.lock() {
            let prev_ctrl = st.ctrl();
            let prev_shift = st.shift();
            let prev_alt = st.alt();
            let prev_win = st.win();

            // Key probe mode for First-Run / Settings key detector
            if is_down && ctx.probe_enabled.load(Ordering::Relaxed) {
                actions.push(HookAction::KeyProbe(KeyProbeEvent {
                    vk,
                    name: vk_friendly_name(vk),
                    ctrl: prev_ctrl || vk == VK_LCONTROL || vk == VK_RCONTROL,
                    shift: prev_shift || vk == VK_LSHIFT || vk == VK_RSHIFT,
                    alt: prev_alt || vk == VK_LMENU || vk == VK_RMENU,
                    win: prev_win || vk == VK_LWIN || vk == VK_RWIN,
                    suggested_preset: suggest_preset_for_vk(vk),
                }));
                if vk == VK_F23 {
                    swallow = true;
                    need_mask_win = true;
                }
            }

            // During welcome practice only, Right Ctrl can become the dictation key.
            if WELCOME_TRIAL.load(Ordering::SeqCst) && !ctx.probe_enabled.load(Ordering::Relaxed) {
                let front = crate::win_input::is_window_foreground(MAIN_HWND.load(Ordering::SeqCst));
                if preset == HotkeyPreset::RawCopilot {
                    if vk == VK_RCONTROL && is_down && !st.rctrl {
                        if front && st.mode == Mode::Idle && !st.lctrl && !st.shift() && !st.alt() && !st.win() {
                            st.welcome_rctrl_started = Some(now);
                            st.last_tap_up = None;
                        }
                    } else if (vk == VK_RCONTROL && is_up) || (vk != VK_RCONTROL && is_down) {
                        st.welcome_rctrl_started = None;
                    }
                } else if preset == HotkeyPreset::RightCtrlAlone
                    && front
                    && vk == VK_F23
                    && is_down
                    && !st.f23
                    && st.mode == Mode::Idle
                {
                    // Let the user switch back to the Copilot key during practice.
                    if let Ok(mut cfg) = ctx.config.lock() {
                        cfg.preset = HotkeyPreset::RawCopilot;
                        preset = HotkeyPreset::RawCopilot;
                        st.last_tap_up = None;
                        actions.push(HookAction::WelcomeUseCopilot);
                    }
                }
            } else {
                st.welcome_rctrl_started = None;
            }

            // Global Esc cancels active dictation
            if is_down && vk == VK_ESCAPE {
                if matches!(
                    st.mode,
                    Mode::Holding | Mode::HandsFree | Mode::PendingSoloHold | Mode::PendingCopilotHold
                ) || ctx.dictating_external.load(Ordering::Relaxed)
                {
                    st.mode = Mode::Idle;
                    st.press_started = None;
                    st.last_tap_up = None;
                    actions.push(HookAction::Cancel);
                }
            }

            // Global Open Notes shortcut (default Ctrl + Alt + N, avoids reserved Windows 11 Win+N)
            if is_down && vk == VK_N && !st.notes_hotkey_fired {
                let matched = match notes_hotkey {
                    NotesHotkeyPreset::CtrlAltN => st.ctrl() && st.alt() && !st.win(),
                    NotesHotkeyPreset::CtrlShiftN => st.ctrl() && st.shift() && !st.alt() && !st.win(),
                    NotesHotkeyPreset::AltShiftN => st.alt() && st.shift() && !st.ctrl() && !st.win(),
                    NotesHotkeyPreset::Disabled => false,
                };
                if matched {
                    st.notes_hotkey_fired = true;
                    swallow = true;
                    actions.push(HookAction::OpenNotes);
                }
            }
            if is_up && vk == VK_N {
                st.notes_hotkey_fired = false;
            }

            // If a Copilot F23 sequence ran after LWin passed through, mask LWin up so Start Menu doesn't pop
            if is_up && (vk == VK_LWIN || vk == VK_RWIN) {
                if let Some(until) = st.suppress_win_release_until {
                    if now <= until {
                        need_mask_win = true;
                    }
                }
            }

            let double_tap_window = Duration::from_millis(DOUBLE_TAP_MS);

            match preset {
                // DEFAULT: Raw Copilot key (Windows 11 firmware sends LWin + LShift + F23)
                // Every single part of the chord — including a single short tap — is swallowed completely.
                HotkeyPreset::RawCopilot => {
                    if vk == VK_F23 {
                        // ALWAYS swallow F23 down (including autorepeat) and F23 up!
                        swallow = true;
                        if is_down {
                            st.copilot_chord_active = true;
                            if st.pending_lwin.take().is_some() {
                                st.swallow_copilot_lwin_up = true;
                            } else if st.lwin && !st.swallow_copilot_lwin_up {
                                // LWin had already passed through; mask it so Start Menu doesn't pop
                                need_mask_win = true;
                                st.suppress_win_release_until = Some(now + Duration::from_millis(500));
                            }
                            if st.pending_lshift.take().is_some() {
                                st.swallow_copilot_lshift_up = true;
                            }
                            st.swallow_copilot_ups_until = Some(now + Duration::from_secs(60));

                            if !st.f23 {
                                // Fresh F23 press (ignore keyboard autorepeat while held)
                                if st.mode == Mode::HandsFree {
                                    st.mode = Mode::Idle;
                                    st.last_tap_up = None;
                                    actions.push(HookAction::StopHandsFree);
                                } else if st.last_tap_up.is_some_and(|t| now.duration_since(t) <= double_tap_window) {
                                    st.mode = Mode::HandsFree;
                                    st.last_tap_up = None;
                                    st.press_started = None;
                                    actions.push(HookAction::StartHandsFree);
                                } else if st.mode == Mode::Idle {
                                    st.mode = Mode::PendingCopilotHold;
                                    st.press_started = Some(now);
                                }
                            }
                        } else if is_up {
                            // Keep swallowing trailing LShift up / LWin up for 500ms after F23 up
                            st.copilot_chord_active = false;
                            st.swallow_copilot_ups_until = Some(now + Duration::from_millis(500));
                            match st.mode {
                                Mode::PendingCopilotHold => {
                                    // Single short tap (< 160ms): completely swallowed no-op!
                                    // Record tap time in case a 2nd tap arrives within 380ms for HandsFree.
                                    st.mode = Mode::Idle;
                                    st.press_started = None;
                                    st.last_tap_up = Some(now);
                                }
                                Mode::Holding => {
                                    st.mode = Mode::Idle;
                                    st.press_started = None;
                                    st.last_tap_up = None;
                                    actions.push(HookAction::StopHold);
                                }
                                _ => {}
                            }
                        }
                    } else if vk == VK_LWIN && is_down {
                        if st.copilot_chord_active || st.pending_lwin.is_some() {
                            // Ignore LWin autorepeat while chord is buffered or active
                            swallow = true;
                        } else if !st.lwin && !st.ctrl() && !st.alt() {
                            // Buffer LWin down for ~60ms to see if LShift+F23 follows
                            st.pending_lwin = Some(now);
                            swallow = true;
                        }
                    } else if (vk == VK_LSHIFT || vk == VK_RSHIFT) && is_down {
                        if st.copilot_chord_active || st.pending_lshift.is_some() {
                            // Ignore Shift autorepeat while chord is buffered or active
                            swallow = true;
                        } else if st.pending_lwin.is_some() {
                            // LShift down right after buffered LWin down -> buffer it too!
                            st.pending_lshift = Some(now);
                            swallow = true;
                        }
                    } else if is_up && (vk == VK_LSHIFT || vk == VK_RSHIFT) {
                        if st.copilot_chord_active || st.swallow_copilot_lshift_up {
                            // Swallow LShift up whether it arrives BEFORE F23 up or AFTER F23 up!
                            st.swallow_copilot_lshift_up = false;
                            if st.copilot_chord_active || st.swallow_copilot_ups_until.is_some_and(|u| now <= u) {
                                swallow = true;
                            }
                        } else if st.pending_lshift.take().is_some() {
                            // Shift released before F23 ever arrived: swallow its orphan up since its down was buffered
                            swallow = true;
                        }
                    } else if is_up && vk == VK_LWIN {
                        if st.copilot_chord_active || st.swallow_copilot_lwin_up {
                            // Swallow LWin up whether it arrives BEFORE F23 up or AFTER F23 up!
                            st.swallow_copilot_lwin_up = false;
                            if st.copilot_chord_active || st.swallow_copilot_ups_until.is_some_and(|u| now <= u) {
                                swallow = true;
                            }
                        } else if st.pending_lwin.is_some() {
                            // User did a quick normal Win tap without F23 -> replay buffered Win down so Start opens normally
                            replay_keys = st.take_buffered_chord();
                        }
                    } else if st.pending_lwin.is_some() {
                        // Any other key (e.g. Win+E, Win+D, Win+Shift+S) arrived -> flush buffered keys immediately!
                        replay_keys = st.take_buffered_chord();
                    }
                }

                // Secondary: Hold Right Ctrl alone or Left Ctrl alone (NEVER swallow Ctrl!)
                HotkeyPreset::RightCtrlAlone | HotkeyPreset::LeftCtrlAlone => {
                    let target_vk = if preset == HotkeyPreset::RightCtrlAlone {
                        VK_RCONTROL
                    } else {
                        VK_LCONTROL
                    };
                    let already_down = if target_vk == VK_RCONTROL { st.rctrl } else { st.lctrl };

                    if vk == target_vk {
                        if is_down && !already_down {
                            if st.mode == Mode::HandsFree {
                                st.mode = Mode::Idle;
                                st.last_tap_up = None;
                                actions.push(HookAction::StopHandsFree);
                            } else if st.mode == Mode::Idle && !st.shift() && !st.alt() && !st.win() {
                                if st.last_tap_up.is_some_and(|t| now.duration_since(t) <= double_tap_window) {
                                    st.mode = Mode::HandsFree;
                                    st.last_tap_up = None;
                                    st.press_started = None;
                                    st.solo_tainted = false;
                                    actions.push(HookAction::StartHandsFree);
                                } else {
                                    st.mode = Mode::PendingSoloHold;
                                    st.press_started = Some(now);
                                    st.solo_tainted = false;
                                }
                            }
                        } else if is_up {
                            match st.mode {
                                Mode::PendingSoloHold => {
                                    let held_ms = st
                                        .press_started
                                        .map(|t| now.duration_since(t).as_millis() as u64)
                                        .unwrap_or(0);
                                    let tainted = st.solo_tainted;
                                    st.mode = Mode::Idle;
                                    st.press_started = None;
                                    st.solo_tainted = false;
                                    if !tainted && held_ms < solo_hold_ms {
                                        st.last_tap_up = Some(now);
                                    }
                                }
                                Mode::Holding => {
                                    st.mode = Mode::Idle;
                                    st.press_started = None;
                                    st.solo_tainted = false;
                                    st.last_tap_up = None;
                                    actions.push(HookAction::StopHold);
                                }
                                _ => {}
                            }
                        }
                    } else if is_down {
                        if matches!(st.mode, Mode::PendingSoloHold | Mode::Holding) {
                            let was_holding = st.mode == Mode::Holding;
                            st.solo_tainted = true;
                            st.mode = Mode::Idle;
                            st.press_started = None;
                            st.last_tap_up = None;
                            if was_holding {
                                actions.push(HookAction::Cancel);
                            }
                        }
                    }
                }

                // Secondary: Hold Ctrl + Shift + Space
                HotkeyPreset::CtrlShiftSpace => {
                    if vk == VK_SPACE && st.ctrl() && st.shift() {
                        swallow = true;
                        if is_down && !st.space {
                            if st.mode == Mode::HandsFree {
                                st.mode = Mode::Idle;
                                st.last_tap_up = None;
                                actions.push(HookAction::StopHandsFree);
                            } else if st.last_tap_up.is_some_and(|t| now.duration_since(t) <= double_tap_window) {
                                st.mode = Mode::HandsFree;
                                st.last_tap_up = None;
                                actions.push(HookAction::StartHandsFree);
                            } else if st.mode == Mode::Idle {
                                st.mode = Mode::PendingCopilotHold;
                                st.press_started = Some(now);
                            }
                        } else if is_up {
                            match st.mode {
                                Mode::PendingCopilotHold => {
                                    st.mode = Mode::Idle;
                                    st.press_started = None;
                                    st.last_tap_up = Some(now);
                                }
                                Mode::Holding => {
                                    st.mode = Mode::Idle;
                                    st.press_started = None;
                                    actions.push(HookAction::StopHold);
                                }
                                _ => {}
                            }
                        }
                    } else if is_up && st.mode == Mode::Holding && (vk == VK_LCONTROL || vk == VK_RCONTROL || vk == VK_LSHIFT || vk == VK_RSHIFT) {
                        st.mode = Mode::Idle;
                        st.press_started = None;
                        actions.push(HookAction::StopHold);
                    }
                }

                // Secondary: Hold Ctrl + Win
                HotkeyPreset::CtrlWin => {
                    let is_ctrl_or_win = matches!(vk, VK_LCONTROL | VK_RCONTROL | VK_LWIN | VK_RWIN);
                    if is_ctrl_or_win {
                        let next_ctrl = if vk == VK_LCONTROL { is_down || st.rctrl } else if vk == VK_RCONTROL { is_down || st.lctrl } else { st.ctrl() };
                        let next_win = if vk == VK_LWIN { is_down || st.rwin } else if vk == VK_RWIN { is_down || st.lwin } else { st.win() };
                        let combo_now = next_ctrl && next_win;
                        if combo_now && is_down {
                            need_mask_win = true;
                            st.suppress_win_release_until = Some(now + Duration::from_millis(300));
                            if st.mode == Mode::HandsFree {
                                st.mode = Mode::Idle;
                                st.last_tap_up = None;
                                actions.push(HookAction::StopHandsFree);
                            } else if st.last_tap_up.is_some_and(|t| now.duration_since(t) <= double_tap_window) {
                                st.mode = Mode::HandsFree;
                                st.last_tap_up = None;
                                actions.push(HookAction::StartHandsFree);
                            } else if st.mode == Mode::Idle {
                                st.mode = Mode::PendingCopilotHold;
                                st.press_started = Some(now);
                            }
                        } else if !combo_now && is_up {
                            match st.mode {
                                Mode::PendingCopilotHold => {
                                    st.mode = Mode::Idle;
                                    st.press_started = None;
                                    st.last_tap_up = Some(now);
                                }
                                Mode::Holding => {
                                    st.mode = Mode::Idle;
                                    st.press_started = None;
                                    actions.push(HookAction::StopHold);
                                }
                                _ => {}
                            }
                        }
                    }
                }

                // Custom single VK captured via "Press your key"
                HotkeyPreset::CustomVk(custom_vk) => {
                    if vk == custom_vk {
                        let is_mod = is_modifier_vk(custom_vk);
                        if !is_mod {
                            swallow = true;
                        }
                        if is_down && !st.custom_down {
                            st.custom_down = true;
                            if st.mode == Mode::HandsFree {
                                st.mode = Mode::Idle;
                                st.last_tap_up = None;
                                actions.push(HookAction::StopHandsFree);
                            } else if st.last_tap_up.is_some_and(|t| now.duration_since(t) <= double_tap_window) {
                                st.mode = Mode::HandsFree;
                                st.last_tap_up = None;
                                actions.push(HookAction::StartHandsFree);
                            } else if st.mode == Mode::Idle {
                                if is_mod {
                                    st.mode = Mode::PendingSoloHold;
                                    st.press_started = Some(now);
                                    st.solo_tainted = false;
                                } else {
                                    st.mode = Mode::PendingCopilotHold;
                                    st.press_started = Some(now);
                                }
                            }
                        } else if is_up {
                            st.custom_down = false;
                            match st.mode {
                                Mode::PendingSoloHold => {
                                    let held_ms = st
                                        .press_started
                                        .map(|t| now.duration_since(t).as_millis() as u64)
                                        .unwrap_or(0);
                                    let tainted = st.solo_tainted;
                                    st.mode = Mode::Idle;
                                    st.press_started = None;
                                    st.solo_tainted = false;
                                    if !tainted && held_ms < solo_hold_ms {
                                        st.last_tap_up = Some(now);
                                    }
                                }
                                Mode::PendingCopilotHold => {
                                    st.mode = Mode::Idle;
                                    st.press_started = None;
                                    st.last_tap_up = Some(now);
                                }
                                Mode::Holding => {
                                    st.mode = Mode::Idle;
                                    st.press_started = None;
                                    actions.push(HookAction::StopHold);
                                }
                                _ => {}
                            }
                        }
                    } else if is_down && matches!(st.mode, Mode::PendingSoloHold | Mode::Holding) && is_modifier_vk(custom_vk) {
                        let was_holding = st.mode == Mode::Holding;
                        st.solo_tainted = true;
                        st.mode = Mode::Idle;
                        st.press_started = None;
                        st.last_tap_up = None;
                        if was_holding {
                            actions.push(HookAction::Cancel);
                        }
                    }
                }
            }

            update_modifiers(&mut st, vk, is_down);
        }

        // Non-blocking debug key log
        if ctx.debug_log_enabled.load(Ordering::Relaxed) {
            let t_ms = ctx.started_at.elapsed().as_millis();
            let dir = if is_down { "DOWN" } else { "UP  " };
            let inj = if (kb.flags.0 & LLKHF_INJECTED_BIT) != 0 { "INJ" } else { "HW " };
            let dec = if swallow { "SWALLOW" } else { "PASS   " };
            let line = format!(
                "[{t_ms:>9}ms] {dir} vk=0x{vk:02X} ({:<18}) scan=0x{:02X} flags=0x{:02X} [{inj}] -> {dec} actions={:?}",
                vk_friendly_name(vk),
                kb.scanCode,
                kb.flags.0,
                actions
            );
            let _ = ctx.log_tx.send(line);
        }

        for rvk in replay_keys {
            replay_vk_down(rvk);
        }
        if need_mask_win {
            mask_win_key();
        }
        for act in actions {
            let _ = ctx.tx.send(act);
        }

        if swallow {
            LRESULT(1)
        } else {
            unsafe { CallNextHookEx(None, code, wparam, lparam) }
        }
    }

    pub fn start_hook(
        initial_preset: HotkeyPreset,
        initial_notes_hotkey: NotesHotkeyPreset,
        solo_hold_ms: u64,
        debug_key_log: bool,
        log_dir: PathBuf,
        on_action: impl Fn(HookAction) + Send + 'static,
    ) -> HookHandle {
        let (tx, rx) = std::sync::mpsc::channel::<HookAction>();
        let (log_tx, log_rx) = std::sync::mpsc::channel::<String>();
        let config = Arc::new(Mutex::new(HookConfig {
            preset: initial_preset,
            notes_hotkey: initial_notes_hotkey,
            solo_hold_ms,
        }));
        let probe_enabled = Arc::new(AtomicBool::new(false));
        let dictating_external = Arc::new(AtomicBool::new(false));
        let debug_log_enabled = Arc::new(AtomicBool::new(debug_key_log));

        let ctx = Arc::new(GlobalHookCtx {
            tx: tx.clone(),
            log_tx,
            started_at: Instant::now(),
            config: config.clone(),
            probe_enabled: probe_enabled.clone(),
            dictating_external: dictating_external.clone(),
            debug_log_enabled: debug_log_enabled.clone(),
            state: Mutex::new(HookState::new()),
        });
        let _ = HOOK_CTX.set(ctx.clone());

        // Background non-blocking debug key logger thread
        thread::spawn(move || {
            let log_path = log_dir.join("keys.log");
            while let Ok(line) = log_rx.recv() {
                let _ = fs::create_dir_all(&log_dir);
                if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&log_path) {
                    let _ = writeln!(f, "{line}");
                }
            }
        });

        // Fast watcher thread (15 ms):
        // 1. Flushes buffered LWin/LShift after 60ms if F23 didn't follow (normal Win shortcuts)
        // 2. Promotes PendingCopilotHold -> Holding after 160ms
        // 3. Promotes PendingSoloHold -> Holding after solo_hold_ms (~250ms)
        let watcher_ctx = ctx.clone();
        thread::spawn(move || loop {
            thread::sleep(Duration::from_millis(15));
            let hold_ms = watcher_ctx
                .config
                .lock()
                .map(|c| c.solo_hold_ms)
                .unwrap_or(250);
            let mut fire_hold = false;
            let mut replay_keys: Vec<u32> = Vec::new();

            if let Ok(mut st) = watcher_ctx.state.lock() {
                if let Some(t0) = st.pending_lwin {
                    if t0.elapsed() >= Duration::from_millis(COPILOT_BUFFER_MS) {
                        replay_keys = st.take_buffered_chord();
                    }
                }
                if let Some(started) = st.welcome_rctrl_started {
                    if !WELCOME_TRIAL.load(Ordering::SeqCst) || !st.rctrl {
                        st.welcome_rctrl_started = None;
                    } else if started.elapsed() >= Duration::from_millis(hold_ms) {
                        st.welcome_rctrl_started = None;
                        if let Ok(mut cfg) = watcher_ctx.config.lock() {
                            if cfg.preset == HotkeyPreset::RawCopilot && st.mode == Mode::Idle {
                                cfg.preset = HotkeyPreset::RightCtrlAlone;
                                st.mode = Mode::Holding;
                                st.solo_tainted = false;
                                st.press_started = None;
                                let _ = watcher_ctx.tx.send(HookAction::WelcomeUseRightCtrl);
                                let _ = watcher_ctx.tx.send(HookAction::StartHold);
                            }
                        }
                    }
                }
                match st.mode {
                    Mode::PendingSoloHold if !st.solo_tainted => {
                        if let Some(started) = st.press_started {
                            if started.elapsed() >= Duration::from_millis(hold_ms) {
                                st.mode = Mode::Holding;
                                fire_hold = true;
                            }
                        }
                    }
                    Mode::PendingCopilotHold => {
                        if let Some(started) = st.press_started {
                            if started.elapsed() >= Duration::from_millis(COPILOT_HOLD_MS) {
                                st.mode = Mode::Holding;
                                fire_hold = true;
                            }
                        }
                    }
                    _ => {}
                }
            }
            for rvk in replay_keys {
                replay_vk_down(rvk);
            }
            if fire_hold {
                let _ = watcher_ctx.tx.send(HookAction::StartHold);
            }
        });

        // Action dispatch thread
        thread::spawn(move || {
            while let Ok(act) = rx.recv() {
                on_action(act);
            }
        });

        // Dedicated Windows message-loop thread for WH_KEYBOARD_LL
        thread::spawn(move || unsafe {
            let hinst: HINSTANCE = GetModuleHandleW(None)
                .map(Into::into)
                .unwrap_or_default();
            let hook = SetWindowsHookExW(
                WH_KEYBOARD_LL,
                Some(ll_keyboard_proc),
                hinst,
                0,
            );
            if let Err(e) = hook {
                eprintln!("SetWindowsHookExW failed: {e:?}");
                return;
            }
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        });

        HookHandle {
            config,
            probe_enabled,
            dictating_external,
            debug_log_enabled,
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;

    pub fn start_hook(
        initial_preset: HotkeyPreset,
        initial_notes_hotkey: NotesHotkeyPreset,
        solo_hold_ms: u64,
        debug_key_log: bool,
        _log_dir: PathBuf,
        _on_action: impl Fn(HookAction) + Send + 'static,
    ) -> HookHandle {
        HookHandle {
            config: Arc::new(Mutex::new(HookConfig {
                preset: initial_preset,
                notes_hotkey: initial_notes_hotkey,
                solo_hold_ms,
            })),
            probe_enabled: Arc::new(AtomicBool::new(false)),
            dictating_external: Arc::new(AtomicBool::new(false)),
            debug_log_enabled: Arc::new(AtomicBool::new(debug_key_log)),
        }
    }
}

pub use imp::start_hook;
