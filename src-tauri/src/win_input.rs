use murmur_core::storage::InsertMethod;
use std::path::Path;

/// Tag placed in KEYBDINPUT.dwExtraInfo on all SendInput events synthesized by Murmur,
/// so our WH_KEYBOARD_LL hook ignores our own injected events while still handling
/// hardware/firmware LLKHF_INJECTED events (such as the Windows 11 Copilot key).
pub const MURMUR_EXTRA_INFO: usize = 0x4D55_524D;

#[cfg(windows)]
mod imp {
    use super::*;
    use std::path::PathBuf;
    use std::thread;
    use std::time::Duration;
    use windows::core::{PCWSTR, PWSTR};
    use windows::Win32::Foundation::{CloseHandle, HWND, RECT};
    use windows::Win32::System::Registry::{
        RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
        HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_DWORD, REG_SZ, REG_VALUE_TYPE,
    };
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS,
        KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, VIRTUAL_KEY, VK_CONTROL, VK_LCONTROL, VK_LMENU,
        VK_LSHIFT, VK_LWIN, VK_MENU, VK_NONAME, VK_RCONTROL, VK_RMENU, VK_RSHIFT, VK_RWIN,
        VK_SHIFT, VK_V,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowLongPtrW, GetWindowThreadProcessId, SetWindowLongPtrW,
        SetWindowPos, ShowWindow, SystemParametersInfoW, GWL_EXSTYLE, HWND_TOPMOST,
        SPI_GETWORKAREA, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_SHOWNOACTIVATE,
        SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    };

    fn to_wide_null(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0u16)).collect()
    }

    fn make_vk_input(vk: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS) -> INPUT {
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    wScan: 0,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: MURMUR_EXTRA_INFO,
                },
            },
        }
    }

    /// Mask Start Menu activation by sending a harmless VK_NONAME tap while Win is held.
    pub fn mask_win_key() {
        let inputs = [
            make_vk_input(VK_NONAME, KEYBD_EVENT_FLAGS(0)),
            make_vk_input(VK_NONAME, KEYEVENTF_KEYUP),
        ];
        unsafe {
            SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
        }
    }

    /// Replay a buffered keydown (tagged with MURMUR_EXTRA_INFO so our hook passes it straight through).
    pub fn replay_vk_down(vk: u32) {
        let input = [make_vk_input(VIRTUAL_KEY(vk as u16), KEYBD_EVENT_FLAGS(0))];
        unsafe {
            SendInput(&input, std::mem::size_of::<INPUT>() as i32);
        }
    }

    /// Returns true if the given HWND is currently the Windows foreground window.
    pub fn is_window_foreground(raw_hwnd: isize) -> bool {
        unsafe {
            let fg = GetForegroundWindow();
            (fg.0 as isize) == raw_hwnd
        }
    }

    fn friendly_app_name(stem: &str) -> String {
        match stem.to_ascii_lowercase().as_str() {
            "code" | "code - insiders" => "VS Code".to_string(),
            "cursor" => "Cursor".to_string(),
            "windowsterminal" => "Terminal".to_string(),
            "powershell" | "pwsh" => "PowerShell".to_string(),
            "cmd" => "Command Prompt".to_string(),
            "chrome" => "Chrome".to_string(),
            "msedge" => "Edge".to_string(),
            "firefox" => "Firefox".to_string(),
            "brave" => "Brave".to_string(),
            "whatsapp" | "whatsapp.root" => "WhatsApp".to_string(),
            "telegram" => "Telegram".to_string(),
            "discord" => "Discord".to_string(),
            "slack" => "Slack".to_string(),
            "notepad" => "Notepad".to_string(),
            "notion" => "Notion".to_string(),
            "obsidian" => "Obsidian".to_string(),
            "winword" => "Word".to_string(),
            "excel" => "Excel".to_string(),
            "explorer" => "Explorer".to_string(),
            _ => {
                let mut chars = stem.chars();
                match chars.next() {
                    Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                    None => stem.to_string(),
                }
            }
        }
    }

    /// Best-effort friendly name of the current foreground application process.
    pub fn foreground_process_name() -> Option<String> {
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.0.is_null() {
                return None;
            }
            let mut pid: u32 = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid == 0 {
                return None;
            }
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
            let mut buf = vec![0u16; 1024];
            let mut len = buf.len() as u32;
            let res = QueryFullProcessImageNameW(
                handle,
                PROCESS_NAME_WIN32,
                PWSTR(buf.as_mut_ptr()),
                &mut len,
            );
            let _ = CloseHandle(handle);
            res.ok()?;
            let full = String::from_utf16_lossy(&buf[..len as usize]);
            let stem = PathBuf::from(&full)
                .file_stem()
                .and_then(|s| s.to_str())
                .map(|s| s.to_string())?;
            if stem.eq_ignore_ascii_case("murmur") {
                return None;
            }
            Some(friendly_app_name(&stem))
        }
    }

    /// Reads HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\SystemUsesLightTheme.
    /// Returns true if the Windows taskbar is using the light theme (black tray icons needed).
    pub fn system_uses_light_theme() -> bool {
        let subkey = to_wide_null(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
        let value_name = to_wide_null("SystemUsesLightTheme");
        unsafe {
            let mut hkey = HKEY::default();
            if RegOpenKeyExW(
                HKEY_CURRENT_USER,
                PCWSTR(subkey.as_ptr()),
                0,
                KEY_QUERY_VALUE,
                &mut hkey,
            )
            .is_err()
            {
                return false;
            }
            let mut reg_type = REG_VALUE_TYPE(0);
            let mut data = [0u8; 4];
            let mut data_len = data.len() as u32;
            let ok = RegQueryValueExW(
                hkey,
                PCWSTR(value_name.as_ptr()),
                None,
                Some(&mut reg_type),
                Some(data.as_mut_ptr()),
                Some(&mut data_len),
            )
            .is_ok();
            let _ = RegCloseKey(hkey);
            if ok && reg_type == REG_DWORD && data_len == 4 {
                u32::from_le_bytes(data) != 0
            } else {
                false
            }
        }
    }

    /// Watches Windows taskbar theme changes (SystemUsesLightTheme) and calls `on_change(is_light)`.
    pub fn spawn_taskbar_theme_watcher(on_change: impl Fn(bool) + Send + 'static) {
        thread::spawn(move || {
            let mut last = system_uses_light_theme();
            loop {
                thread::sleep(Duration::from_millis(1500));
                let cur = system_uses_light_theme();
                if cur != last {
                    last = cur;
                    on_change(cur);
                }
            }
        });
    }

    /// Returns the primary monitor's work area (left, top, right, bottom) in physical pixels,
    /// excluding the Windows taskbar.
    pub fn primary_work_area() -> Option<(i32, i32, i32, i32)> {
        unsafe {
            let mut rect = RECT::default();
            let ok = SystemParametersInfoW(
                SPI_GETWORKAREA,
                0,
                Some(&mut rect as *mut RECT as *mut core::ffi::c_void),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            );
            if ok.is_ok() && rect.right > rect.left && rect.bottom > rect.top {
                Some((rect.left, rect.top, rect.right, rect.bottom))
            } else {
                None
            }
        }
    }

    /// Ensure the overlay HWND has WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST
    /// so showing it via Tauri never steals focus from the user's active window.
    pub fn prepare_overlay_no_activate(raw_hwnd: isize) {
        unsafe {
            let hwnd = HWND(raw_hwnd as *mut core::ffi::c_void);
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let new_ex = ex
                | (WS_EX_NOACTIVATE.0 as isize)
                | (WS_EX_TOOLWINDOW.0 as isize)
                | (WS_EX_TOPMOST.0 as isize);
            if new_ex != ex {
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_ex);
            }
        }
    }

    /// Position the overlay window at (x, y, w, h) topmost without activating it.
    pub fn position_overlay_topmost_no_activate(raw_hwnd: isize, x: i32, y: i32, w: i32, h: i32) {
        unsafe {
            let hwnd = HWND(raw_hwnd as *mut core::ffi::c_void);
            prepare_overlay_no_activate(raw_hwnd);
            let _ = SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                x,
                y,
                w,
                h,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }
    }

    fn release_modifiers() {
        let mods = [
            VK_LCONTROL,
            VK_RCONTROL,
            VK_CONTROL,
            VK_LSHIFT,
            VK_RSHIFT,
            VK_SHIFT,
            VK_LMENU,
            VK_RMENU,
            VK_MENU,
            VK_LWIN,
            VK_RWIN,
        ];
        let inputs: Vec<INPUT> = mods
            .iter()
            .map(|&vk| make_vk_input(vk, KEYEVENTF_KEYUP))
            .collect();
        unsafe {
            SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
        }
    }

    fn send_ctrl_v() {
        let inputs = [
            make_vk_input(VK_CONTROL, KEYBD_EVENT_FLAGS(0)),
            make_vk_input(VK_V, KEYBD_EVENT_FLAGS(0)),
            make_vk_input(VK_V, KEYEVENTF_KEYUP),
            make_vk_input(VK_CONTROL, KEYEVENTF_KEYUP),
        ];
        unsafe {
            SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
        }
    }

    fn send_unicode_text(text: &str) {
        let mut inputs: Vec<INPUT> = Vec::new();
        for unit in text.encode_utf16() {
            inputs.push(INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VIRTUAL_KEY(0),
                        wScan: unit,
                        dwFlags: KEYEVENTF_UNICODE,
                        time: 0,
                        dwExtraInfo: MURMUR_EXTRA_INFO,
                    },
                },
            });
            inputs.push(INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VIRTUAL_KEY(0),
                        wScan: unit,
                        dwFlags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                        time: 0,
                        dwExtraInfo: MURMUR_EXTRA_INFO,
                    },
                },
            });
        }
        if !inputs.is_empty() {
            unsafe {
                SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
            }
        }
    }

    pub fn insert_text(text: &str, method: &InsertMethod) -> Result<(), String> {
        if text.is_empty() {
            return Ok(());
        }
        release_modifiers();
        thread::sleep(Duration::from_millis(25));

        match method {
            InsertMethod::Clipboard => {
                let mut cb = arboard::Clipboard::new()
                    .map_err(|e| format!("Clipboard unavailable: {e}"))?;
                let previous = cb.get_text().ok();
                cb.set_text(text.to_string())
                    .map_err(|e| format!("Clipboard write failed: {e}"))?;
                thread::sleep(Duration::from_millis(30));
                send_ctrl_v();
                if let Some(prev) = previous {
                    thread::spawn(move || {
                        thread::sleep(Duration::from_millis(180));
                        if let Ok(mut cb2) = arboard::Clipboard::new() {
                            let _ = cb2.set_text(prev);
                        }
                    });
                }
                Ok(())
            }
            InsertMethod::Typing => {
                send_unicode_text(text);
                Ok(())
            }
        }
    }

    pub fn set_start_with_windows(enabled: bool) -> Result<(), String> {
        let subkey = to_wide_null(r"Software\Microsoft\Windows\CurrentVersion\Run");
        let value_name = to_wide_null("Murmur");
        unsafe {
            let mut hkey = HKEY::default();
            let status = RegOpenKeyExW(
                HKEY_CURRENT_USER,
                PCWSTR(subkey.as_ptr()),
                0,
                KEY_SET_VALUE,
                &mut hkey,
            );
            if status.is_err() {
                return Err(format!("Failed to open Run registry key: {status:?}"));
            }
            let result = if enabled {
                let exe = std::env::current_exe()
                    .map_err(|e| format!("current_exe failed: {e}"))?;
                let cmd_str = format!("\"{}\" --minimized", exe.display());
                let wide = to_wide_null(&cmd_str);
                let bytes = std::slice::from_raw_parts(
                    wide.as_ptr() as *const u8,
                    wide.len() * 2,
                );
                let s = RegSetValueExW(
                    hkey,
                    PCWSTR(value_name.as_ptr()),
                    0,
                    REG_SZ,
                    Some(bytes),
                );
                if s.is_err() {
                    Err(format!("RegSetValueExW failed: {s:?}"))
                } else {
                    Ok(())
                }
            } else {
                let _ = RegDeleteValueW(hkey, PCWSTR(value_name.as_ptr()));
                Ok(())
            };
            let _ = RegCloseKey(hkey);
            result
        }
    }

    pub fn open_folder(path: &Path) -> Result<(), String> {
        let _ = std::fs::create_dir_all(path);
        std::process::Command::new("explorer.exe")
            .arg(path)
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("Failed to open Explorer: {e}"))
    }
    /// Reads HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\EnableTransparency.
    /// Returns true when the value is missing (Windows default is transparency on).
    pub fn transparency_effects_enabled() -> bool {
        let subkey =
            to_wide_null(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
        let value_name = to_wide_null("EnableTransparency");
        unsafe {
            let mut hkey = HKEY::default();
            if RegOpenKeyExW(
                HKEY_CURRENT_USER,
                PCWSTR(subkey.as_ptr()),
                0,
                KEY_QUERY_VALUE,
                &mut hkey,
            )
            .is_err()
            {
                return true;
            }
            let mut reg_type = REG_VALUE_TYPE(0);
            let mut data = [0u8; 4];
            let mut data_len = data.len() as u32;
            let ok = RegQueryValueExW(
                hkey,
                PCWSTR(value_name.as_ptr()),
                None,
                Some(&mut reg_type),
                Some(data.as_mut_ptr()),
                Some(&mut data_len),
            )
            .is_ok();
            let _ = RegCloseKey(hkey);
            if !ok || reg_type != REG_DWORD {
                return true;
            }
            u32::from_le_bytes(data) != 0
        }
    }

    /// Clips the overlay window to a rounded rectangle (physical pixels, relative to the
    /// window) so the desktop acrylic blur only shows behind the pill, not as a rectangle.
    pub fn set_overlay_round_region(
        raw_hwnd: isize,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        radius: i32,
    ) {
        use windows::Win32::Graphics::Gdi::{CreateRoundRectRgn, DeleteObject, SetWindowRgn, HGDIOBJ};
        if w <= 0 || h <= 0 {
            return;
        }
        let hwnd = HWND(raw_hwnd as *mut _);
        unsafe {
            let rgn = CreateRoundRectRgn(x, y, x + w + 1, y + h + 1, radius * 2, radius * 2);
            if rgn.0.is_null() {
                return;
            }
            // On success the system owns the region; on failure we must free it.
            if SetWindowRgn(hwnd, rgn, true) == 0 {
                let _ = DeleteObject(HGDIOBJ(rgn.0));
            }
        }
    }

    /// Removes any window region so the pill's CSS drop shadow is visible again.
    pub fn clear_overlay_region(raw_hwnd: isize) {
        use windows::Win32::Graphics::Gdi::SetWindowRgn;
        let hwnd = HWND(raw_hwnd as *mut _);
        unsafe {
            let _ = SetWindowRgn(hwnd, windows::Win32::Graphics::Gdi::HRGN::default(), true);
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;

    #[allow(dead_code)]
    pub fn mask_win_key() {}

    #[allow(dead_code)]
    pub fn replay_vk_down(_vk: u32) {}

    #[allow(dead_code)]
    pub fn is_window_foreground(_raw_hwnd: isize) -> bool {
        false
    }

    pub fn foreground_process_name() -> Option<String> {
        None
    }

    pub fn system_uses_light_theme() -> bool {
        false
    }

    pub fn spawn_taskbar_theme_watcher(_on_change: impl Fn(bool) + Send + 'static) {}

    pub fn primary_work_area() -> Option<(i32, i32, i32, i32)> {
        None
    }

    #[allow(dead_code)]
    pub fn prepare_overlay_no_activate(_raw_hwnd: isize) {}

    #[allow(dead_code)]
    pub fn position_overlay_topmost_no_activate(_raw_hwnd: isize, _x: i32, _y: i32, _w: i32, _h: i32) {}

    pub fn insert_text(_text: &str, _method: &InsertMethod) -> Result<(), String> {
        Err("Global text insertion is only supported on Windows.".to_string())
    }

    pub fn set_start_with_windows(_enabled: bool) -> Result<(), String> {
        Ok(())
    }

    pub fn open_folder(path: &Path) -> Result<(), String> {
        let _ = std::fs::create_dir_all(path);
        let cmd = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
        std::process::Command::new(cmd)
            .arg(path)
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("Failed to open folder: {e}"))
    }
    pub fn transparency_effects_enabled() -> bool {
        true
    }
    pub fn set_overlay_round_region(_raw_hwnd: isize, _x: i32, _y: i32, _w: i32, _h: i32, _radius: i32) {}
    pub fn clear_overlay_region(_raw_hwnd: isize) {}
}

pub use imp::*;
