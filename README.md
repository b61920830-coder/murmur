<p align="center">
  <img src="ui/icons/murmur-app-icon-256.png" alt="Murmur icon" width="96" height="96">
</p>

<h1 align="center">Murmur</h1>

<p align="center">Offline voice typing and voice notes for Windows.</p>

Murmur lets you speak instead of type. Hold a key, say what you want, and release it to insert the text into the app you're using. You can also dictate into a built-in notes window. Everything works offline: speech recognition runs on your CPU using [TinyASR](https://huggingface.co/TelegramMessenger/TinyASR), with no account and no internet connection required.

![Murmur Notes in the dark theme](docs/screenshots/notes-dark.png)

![Murmur floating dictation overlay](docs/screenshots/overlay-listening-dark.png)

## Download

Download Murmur for 64-bit Windows from [GitHub Releases](https://github.com/b61920830-coder/murmur/releases/latest). Both downloads include the speech models, so Murmur is ready to use offline.

- **Installer (recommended):** Download `Murmur_<version>_x64-setup.exe` and run it.
- **Portable:** Download `Murmur_<version>_x64-portable.zip`, extract the whole archive, and run `Murmur.exe`. Keep the `models` folder next to the executable.

The current builds are not digitally signed, so Windows SmartScreen may show **"Windows protected your PC"**. If you downloaded the file from this repository and want to continue, click **More info**, then **Run anyway**.

Open Murmur and follow the three short welcome steps to check your microphone and try speaking. You can run the welcome guide again from **Settings → Diagnostics & About**.

## Using Murmur

| Action | Default shortcut |
| --- | --- |
| Dictate into the current text field | Hold the **Copilot key**, speak, and release |
| Start hands-free dictation | **Double-tap** the Copilot key |
| Finish hands-free dictation | Tap the dictation key again, or click **Stop** on the overlay |
| Cancel and discard the current dictation | **Esc** |
| Open Notes | **Ctrl + Alt + N** |

### Dictate into any app

Click a text field in Notepad, VS Code, your browser, a chat app, or another application. Hold the **Copilot key** while you speak. A small floating overlay shows your words as they are recognized. When you release the key, Murmur inserts the punctuated text at your cursor.

On Windows, the Copilot key sends **Win + Shift + F23**. Murmur listens for that combination and, in most cases, prevents it from opening Copilot or the Start menu. If your keyboard doesn't have a Copilot key, choose another trigger in Settings.

### Hands-free dictation

Double-tap your dictation key to record without holding it down. Tap the same key once, or click **Stop**, to finish and insert the text. Press **Esc** to cancel.

![Murmur hands-free overlay](docs/screenshots/overlay-handsfree-dark.png)

### Notes and history

Press **Ctrl + Alt + N**, or left-click the Murmur icon in the system tray, to open Notes. Click **Dictate into note**, or use your dictation key while the main Murmur window is focused, to add text at the cursor. You can search, copy, and delete notes, or export a note as a Markdown (`.md`) file.

**History** keeps a local record of your dictations. You can search it, copy an entry, re-insert it into the previous app, or delete entries.

| Light theme | Dictation history |
| --- | --- |
| ![Murmur Notes in the light theme](docs/screenshots/notes-light.png) | ![Murmur dictation history](docs/screenshots/history-dark.png) |

Closing the main window hides Murmur in the system tray. To exit completely, right-click the tray icon and choose **Quit Murmur**.

### Settings and other trigger keys

Open **Settings** from the sidebar or the tray icon menu.

![Murmur Settings](docs/screenshots/settings-dark.png)

Choose your dictation trigger under **Push-to-Talk Hotkey**:

| Trigger | How it works |
| --- | --- |
| **Copilot Key** (default) | Uses the Copilot key (`Win + Shift + F23`). |
| **Right Ctrl alone** | Hold Right Ctrl for about 250 ms. Pressing another key with it cancels dictation, so shortcuts like Ctrl+C and Ctrl+V still work. |
| **Left Ctrl alone** | Same as Right Ctrl, using Left Ctrl. |
| **Ctrl + Shift + Space** | Hold this combination. |
| **Ctrl + Win** | Hold this combination. |
| **Custom key** | Click **Press your key**, press the key you want, then click **Use this key**. |

Other settings let you:

- Select and test your microphone.
- Change the Notes shortcut to **Ctrl + Shift + N** or **Alt + Shift + N**, or disable it.
- Add custom names and vocabulary to help Murmur recognize specific words.
- Choose how text is inserted: paste through the clipboard and restore the previous clipboard text (default), or type Unicode characters directly.
- Start Murmur automatically when you sign in to Windows.
- Use the Dark, Light, or System theme.

### If the Copilot key still opens Copilot

- In Windows 11, go to **Settings → Personalization → Text input → Customize Copilot key on keyboard** and choose **Search** or another action.
- If you previously remapped the Copilot key in Microsoft PowerToys, remove that mapping, or keep it and select the matching trigger in Murmur. For example, remap Copilot to Right Ctrl and choose **Hold Right Ctrl alone**.
- For troubleshooting, turn on **Debug key log** under **Settings → Diagnostics & About**. Turn it off when you're done, because it records keyboard events to a local file.

## Privacy

Everything runs on your device. Murmur records from the microphone only while you are dictating or testing the microphone, and it transcribes speech locally. It doesn't upload audio or text, require an account, or collect telemetry. You only need internet access to download the app or, when building from source, its dependencies and models.

Murmur uses a Windows keyboard hook to detect global shortcuts. The optional debug key log is off by default.

Your notes, dictation history, and settings are stored on your PC as unencrypted JSON files in `%APPDATA%\com.fidalshad.murmur`:

- `notes.json`
- `history.json`
- `settings.json`

Audio recordings are not saved. If you enable the debug key log, it is written to `%APPDATA%\Murmur\logs\keys.log`. Delete notes and history from within the app, or open the data and log folders from Settings.

## Limitations

- Dictation is currently **English only**.
- Windows prevents normal applications from inserting text into windows running as administrator. Run Murmur as administrator only if you need to dictate into one of those windows.

## Build from source

Build on Windows. You'll need:

- [Git](https://git-scm.com/)
- [Rust](https://rustup.rs/) stable toolchain with support for Rust edition 2024, using the MSVC target
- [Node.js](https://nodejs.org/) 22 or later (the release workflow uses Node.js 22)
- The [Tauri v2 prerequisites for Windows](https://v2.tauri.app/start/prerequisites/#windows): Microsoft C++ Build Tools and WebView2

Clone the repository and open PowerShell in the repository folder:

```powershell
git clone https://github.com/b61920830-coder/murmur.git
cd murmur
```

Download and decompress the TinyASR models:

```powershell
$dir = "src-tauri/resources/models"
New-Item -ItemType Directory -Force -Path $dir | Out-Null
$base = "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models"
foreach ($name in @("en-ru-uk.tzf", "silero_vad.onnx", "tinypar.tpar")) {
    $gz = Join-Path $dir ($name + ".gz")
    Invoke-WebRequest -Uri "$base/$name.gz" -OutFile $gz
    $inputStream = [System.IO.File]::OpenRead((Resolve-Path $gz).Path)
    $outputStream = [System.IO.File]::Create((Join-Path (Resolve-Path $dir).Path $name))
    try {
        $gzip = New-Object System.IO.Compression.GzipStream($inputStream, [System.IO.Compression.CompressionMode]::Decompress)
        try { $gzip.CopyTo($outputStream) } finally { $gzip.Dispose() }
    } finally {
        $outputStream.Dispose()
        $inputStream.Dispose()
    }
    Remove-Item $gz
}
```

Run the core tests and start the app:

```powershell
cargo test -p murmur-core --release
$env:MURMUR_MODELS_DIR = (Resolve-Path "src-tauri/resources/models").Path
npx @tauri-apps/cli@2 dev
```

Build the Windows installer:

```powershell
npx @tauri-apps/cli@2 build --bundles nsis
```

The installer is written to `target/release/bundle/nsis/`. The frontend in `ui/` is plain HTML, CSS, and JavaScript and needs no separate build step. Opening `ui/index.html` directly in a browser shows a preview with sample data.

### Project structure

| Path | Contents |
| --- | --- |
| `crates/murmur-core/` | Speech recognition, audio processing, text formatting, and local storage |
| `src-tauri/` | Tauri v2 Windows app: global shortcuts, microphone capture, text insertion, and tray icon |
| `ui/` | Notes, History, Settings, welcome setup, and the dictation overlay |
| `.github/workflows/release-windows.yml` | Builds and publishes the Windows installer and portable ZIP for version tags |

See [AGENTS.md](AGENTS.md) for more development notes.

## Credits

Made by Fidalshad NS. Built with Grok Bot (Coder, Designer) and Grok Build. Speech recognition by TinyASR from Telegram.

- [TinyASR](https://github.com/dkaraush/tinyasr) code and [models](https://huggingface.co/TelegramMessenger/TinyASR)
- [Silero VAD](https://github.com/snakers4/silero-vad) for voice activity detection
- [Tauri](https://tauri.app/) for the desktop application

## License

Murmur is released under the [MIT License](LICENSE). Third-party components and models remain under their own licenses; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
