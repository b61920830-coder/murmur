# AGENTS.md — Murmur

Guide for continuing development of **Murmur** with Grok Build on Windows.

## Architecture

- `crates/murmur-core/` — Cross-platform Rust core library (no GUI dependencies; unit-testable anywhere):
  - `src/asr.rs` — Wraps Telegram's `tinyasr` (`Models`, `Session`, `set_context_phrases`, streaming partial + final pass).
  - `src/audio.rs` — Streaming linear resampler (any mic rate/channels → 16 kHz mono f32) + RMS/waveform bars.
  - `src/format.rs` — Formats TinyASR `Word` streams (handles `word.join` and `tinypar` `\n\n` breaks).
  - `src/storage.rs` — Local JSON persistence for `notes.json`, `history.json`, and `settings.json`.
- `src-tauri/` — Tauri v2 Windows desktop shell:
  - `src/win_hook.rs` — Win32 `WH_KEYBOARD_LL` low-level keyboard hook (Copilot `F23`, solo Right/Left Ctrl with 250ms hold & cancel-on-combo, custom combos, double-tap hands-free, `Esc` cancel, `Ctrl+Win+N` notes, and live key-probe mode).
  - `src/win_input.rs` — Win32 `SendInput` (clipboard paste + restore, Unicode typing fallback), no-focus-steal `WS_EX_NOACTIVATE` overlay positioning, and `HKCU\...\Run` startup toggle.
  - `src/dictation.rs` — `cpal` microphone capture + streaming TinyASR worker thread.
  - `src/lib.rs` — Tauri commands, tray icon & menu, background model loader.
- `ui/` — Vanilla HTML/CSS/JS frontend (zero build step needed):
  - `index.html`, `styles.css`, `app.js` — Main Notes / History / Settings / Welcome window.
  - `overlay.html` — Floating always-on-top dictation pill.

## Local Development on Windows

1. Download the 3 TinyASR model files from Hugging Face `TelegramMessenger/TinyASR` and gunzip them into `src-tauri/resources/models/`:
   - `en-ru-uk.tzf`
   - `silero_vad.onnx`
   - `tinypar.tpar`
2. Run core tests:
   ```powershell
   cargo test -p murmur-core --release
   ```
3. Run the app in dev mode:
   ```powershell
   npx @tauri-apps/cli@2 dev
   ```
4. Build the Windows installer (`.exe`):
   ```powershell
   npx @tauri-apps/cli@2 build --bundles nsis
   ```

## Releases

GitHub Actions (`.github/workflows/release-windows.yml`) automatically downloads the models, runs `murmur-core` tests, builds the NSIS `.exe` installer + portable `.zip`, and attaches them to a GitHub Release on `v*` tags or manual workflow dispatch.
