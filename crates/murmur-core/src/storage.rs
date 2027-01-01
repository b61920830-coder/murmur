use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static ID_SEQ: AtomicU64 = AtomicU64::new(1);

pub fn now_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum HotkeyPreset {
    /// Default: Hold Right Ctrl (e.g. Copilot key remapped to Right Ctrl) alone for ~250 ms.
    RightCtrlAlone,
    /// Hold Left Ctrl alone for ~250 ms (if Copilot key is remapped to Left Ctrl).
    LeftCtrlAlone,
    /// Raw Copilot hardware key (Win + Shift + F23).
    RawCopilot,
    /// Hold Ctrl + Shift + Space.
    CtrlShiftSpace,
    /// Hold Ctrl + Win.
    CtrlWin,
    /// Custom single virtual-key code (solo hold).
    CustomVk(u32),
}

impl Default for HotkeyPreset {
    fn default() -> Self {
        Self::RawCopilot
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum NotesHotkeyPreset {
    /// Default: Ctrl + Alt + N (no conflict with Windows 11 Win+N Notification Center).
    CtrlAltN,
    /// Ctrl + Shift + N.
    CtrlShiftN,
    /// Alt + Shift + N.
    AltShiftN,
    /// Disable global Notes shortcut.
    Disabled,
}

impl Default for NotesHotkeyPreset {
    fn default() -> Self {
        Self::CtrlAltN
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum InsertMethod {
    Clipboard,
    Typing,
}

impl Default for InsertMethod {
    fn default() -> Self {
        Self::Clipboard
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    System,
    Dark,
    Light,
}

impl Default for ThemeMode {
    fn default() -> Self {
        Self::System
    }
}

impl ThemeMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            ThemeMode::System => "system",
            ThemeMode::Dark => "dark",
            ThemeMode::Light => "light",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum AccentMode {
    #[default]
    Red,
    Mono,
}

impl AccentMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            AccentMode::Red => "red",
            AccentMode::Mono => "mono",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub mic_device: Option<String>,
    pub hotkey: HotkeyPreset,
    pub notes_hotkey: NotesHotkeyPreset,
    pub start_with_windows: bool,
    pub custom_names: Vec<String>,
    pub theme: ThemeMode,
    /// v3 accent: "red" (default) or "mono" fallback.
    pub accent: AccentMode,
    pub onboarding_done: bool,
    pub insert_method: InsertMethod,
    pub solo_hold_ms: u64,
    pub debug_key_log: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            mic_device: None,
            hotkey: HotkeyPreset::RawCopilot,
            notes_hotkey: NotesHotkeyPreset::CtrlAltN,
            start_with_windows: true,
            custom_names: Vec::new(),
            theme: ThemeMode::System,
            accent: AccentMode::Red,
            onboarding_done: false,
            insert_method: InsertMethod::Clipboard,
            solo_hold_ms: 250,
            debug_key_log: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    pub title: String,
    pub content: String,
    pub created_at: u64,
    pub updated_at: u64,
}

impl Note {
    pub fn derive_title(content: &str) -> String {
        for line in content.lines() {
            let trimmed = line.trim().trim_start_matches('#').trim();
            if !trimmed.is_empty() {
                let mut t: String = trimmed.chars().take(60).collect();
                if trimmed.chars().count() > 60 {
                    t.push('…');
                }
                return t;
            }
        }
        "Untitled note".to_string()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: String,
    pub text: String,
    pub timestamp: u64,
    pub duration_ms: u64,
    pub mode: String,
    #[serde(default)]
    pub target_app: Option<String>,
}

pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn new(dir: impl AsRef<Path>) -> Result<Self, String> {
        let dir = dir.as_ref().to_path_buf();
        fs::create_dir_all(&dir).map_err(|e| format!("failed to create data dir: {e}"))?;
        Ok(Self { dir })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn settings_path(&self) -> PathBuf {
        self.dir.join("settings.json")
    }

    fn notes_path(&self) -> PathBuf {
        self.dir.join("notes.json")
    }

    fn history_path(&self) -> PathBuf {
        self.dir.join("history.json")
    }

    /// Save defaults on a completely fresh install. Returns true when this was the first run.
    pub fn initialize_defaults(&self) -> Result<bool, String> {
        if self.settings_path().exists() || self.notes_path().exists() || self.history_path().exists() {
            return Ok(false);
        }
        self.save_settings(&Settings::default())?;
        Ok(true)
    }

    pub fn load_settings(&self) -> Settings {
        fs::read_to_string(self.settings_path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save_settings(&self, settings: &Settings) -> Result<(), String> {
        let json = serde_json::to_string_pretty(settings)
            .map_err(|e| format!("serialize settings: {e}"))?;
        fs::write(self.settings_path(), json).map_err(|e| format!("write settings: {e}"))
    }

    pub fn load_notes(&self) -> Vec<Note> {
        let mut notes: Vec<Note> = fs::read_to_string(self.notes_path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        notes.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        notes
    }

    pub fn save_notes(&self, notes: &[Note]) -> Result<(), String> {
        let json = serde_json::to_string_pretty(notes)
            .map_err(|e| format!("serialize notes: {e}"))?;
        fs::write(self.notes_path(), json).map_err(|e| format!("write notes: {e}"))
    }

    pub fn upsert_note(&self, id: Option<String>, content: String) -> Result<Note, String> {
        let mut notes = self.load_notes();
        let now = now_unix_ms();
        let title = Note::derive_title(&content);

        if let Some(existing_id) = id {
            if let Some(n) = notes.iter_mut().find(|n| n.id == existing_id) {
                n.title = title;
                n.content = content;
                n.updated_at = now;
                let updated = n.clone();
                self.save_notes(&notes)?;
                return Ok(updated);
            }
            let note = Note {
                id: existing_id,
                title,
                content,
                created_at: now,
                updated_at: now,
            };
            notes.insert(0, note.clone());
            self.save_notes(&notes)?;
            return Ok(note);
        }

        let note = Note {
            id: format!("note-{now}-{}", ID_SEQ.fetch_add(1, Ordering::Relaxed)),
            title,
            content,
            created_at: now,
            updated_at: now,
        };
        notes.insert(0, note.clone());
        self.save_notes(&notes)?;
        Ok(note)
    }

    pub fn delete_note(&self, id: &str) -> Result<(), String> {
        let mut notes = self.load_notes();
        notes.retain(|n| n.id != id);
        self.save_notes(&notes)
    }

    pub fn search_notes(&self, query: &str) -> Vec<Note> {
        let q = query.trim().to_lowercase();
        let notes = self.load_notes();
        if q.is_empty() {
            return notes;
        }
        notes
            .into_iter()
            .filter(|n| {
                n.title.to_lowercase().contains(&q) || n.content.to_lowercase().contains(&q)
            })
            .collect()
    }

    pub fn load_history(&self) -> Vec<HistoryEntry> {
        let mut items: Vec<HistoryEntry> = fs::read_to_string(self.history_path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        items.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
        items
    }

    pub fn add_history(
        &self,
        text: String,
        duration_ms: u64,
        mode: &str,
        target_app: Option<String>,
    ) -> Result<HistoryEntry, String> {
        let mut items = self.load_history();
        let now = now_unix_ms();
        let entry = HistoryEntry {
            id: format!("hist-{now}-{}", ID_SEQ.fetch_add(1, Ordering::Relaxed)),
            text,
            timestamp: now,
            duration_ms,
            mode: mode.to_string(),
            target_app,
        };
        items.insert(0, entry.clone());
        if items.len() > 500 {
            items.truncate(500);
        }
        let json = serde_json::to_string_pretty(&items)
            .map_err(|e| format!("serialize history: {e}"))?;
        fs::write(self.history_path(), json).map_err(|e| format!("write history: {e}"))?;
        Ok(entry)
    }

    pub fn delete_history_item(&self, id: &str) -> Result<Vec<HistoryEntry>, String> {
        let mut items = self.load_history();
        items.retain(|h| h.id != id);
        let json = serde_json::to_string_pretty(&items)
            .map_err(|e| format!("serialize history: {e}"))?;
        fs::write(self.history_path(), json).map_err(|e| format!("write history: {e}"))?;
        Ok(items)
    }

    pub fn clear_history(&self) -> Result<(), String> {
        fs::write(self.history_path(), "[]").map_err(|e| format!("clear history: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_crud_and_search() {
        let dir = std::env::temp_dir().join(format!("murmur-test-{}", now_unix_ms()));
        let store = Store::new(&dir).unwrap();

        let n1 = store
            .upsert_note(None, "Project ideas\nBuild an offline voice app".to_string())
            .unwrap();
        assert_eq!(n1.title, "Project ideas");

        let n2 = store
            .upsert_note(None, "   \n# Weekly notes\nPractice Python on Monday".to_string())
            .unwrap();
        assert_eq!(n2.title, "Weekly notes");

        let hits = store.search_notes("python");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].id, n2.id);

        store.delete_note(&n1.id).unwrap();
        assert_eq!(store.load_notes().len(), 1);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn history_target_app_delete_and_system_theme() {
        let dir = std::env::temp_dir().join(format!("murmur-hist-test-{}", now_unix_ms()));
        let store = Store::new(&dir).unwrap();

        let mut settings = store.load_settings();
        settings.theme = ThemeMode::System;
        store.save_settings(&settings).unwrap();
        assert_eq!(store.load_settings().theme, ThemeMode::System);

        let h1 = store
            .add_history("Hello world".into(), 1200, "dictation", Some("VS Code".into()))
            .unwrap();
        let h2 = store
            .add_history("Hands free note".into(), 3400, "hands_free", None)
            .unwrap();
        assert_eq!(store.load_history().len(), 2);
        assert_eq!(h1.target_app.as_deref(), Some("VS Code"));
        assert_eq!(h2.target_app, None);

        let remaining = store.delete_history_item(&h1.id).unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].id, h2.id);

        let _ = fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod accent_tests {
    use super::*;

    #[test]
    fn accent_defaults_to_red_for_old_settings() {
        let s: Settings = serde_json::from_str(r#"{"theme":"light"}"#).unwrap();
        assert_eq!(s.accent, AccentMode::Red);
        assert_eq!(s.theme, ThemeMode::Light);
    }

    #[test]
    fn accent_mono_round_trips() {
        let mut s = Settings::default();
        s.accent = AccentMode::Mono;
        let json = serde_json::to_string(&s).unwrap();
        assert!(json.contains(r#""accent":"mono""#));
        let back: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(back.accent, AccentMode::Mono);
        assert_eq!(AccentMode::Mono.as_str(), "mono");
    }
}

#[cfg(test)]
mod first_run_defaults_tests {
    use super::*;

    #[test]
    fn fresh_defaults_apply_once_and_preserve_existing_choices() {
        let dir = std::env::temp_dir().join(format!("murmur-defaults-{}", now_unix_ms()));
        let store = Store::new(&dir).unwrap();
        assert!(store.initialize_defaults().unwrap());
        let mut s = store.load_settings();
        assert!(s.start_with_windows);
        assert_eq!(s.theme, ThemeMode::System);
        assert_eq!(s.accent, AccentMode::Red);
        assert!(!s.onboarding_done);
        assert_eq!(s.mic_device, None);
        assert_eq!(s.hotkey, HotkeyPreset::RawCopilot);

        s.start_with_windows = false;
        s.theme = ThemeMode::Dark;
        s.accent = AccentMode::Mono;
        store.save_settings(&s).unwrap();
        assert!(!store.initialize_defaults().unwrap());
        let saved = store.load_settings();
        assert!(!saved.start_with_windows);
        assert_eq!(saved.theme, ThemeMode::Dark);
        assert_eq!(saved.accent, AccentMode::Mono);
        let _ = fs::remove_dir_all(&dir);
    }
}
