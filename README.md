# TinyASR Desktop (Windows)

Lightweight, offline-first Windows speech-to-text desktop app built in **Rust** (`tao` + `wry` WebView2 + Windows 11 DWM Acrylic) with the **Liquid Glass v3** UI.

## Cloud Build (GitHub Actions — Zero Local Downloads)

1. Create a GitHub repository (e.g. `TinyASR-Desktop`).
2. Push this folder to `main`.
3. Open **Actions → Build Windows Desktop App**.
4. Download the **`TinyASR-Desktop-Windows`** artifact (`TinyASR-Desktop.exe`).

## What Works Out of the Box

- **Real translucent Windows 11 Acrylic window** with custom frameless **Minimize / Maximize / Close** controls and **Reduce transparency** toggle.
- **All 12 Liquid Glass v3 screens** embedded directly inside the `.exe` (no Node.js, no Electron, no external asset folders):
  - Home & Quick Dictate (`Hold Ctrl + Space` + `Last dictation #256`)
  - History & Transcripts (search, language filters, pin, delete + 5s Undo, copy, paste)
  - Trace & Latency Inspector *(behind **Advanced** toggle in Settings)*
  - Models & Language Packs *(real downloads from `TelegramMessenger/TinyASR` with gzip check, SHA-256, and Strict offline mode guard)*
  - File Transcription (drag-and-drop queue, `TXT`/`SRT`/`VTT`/`JSON` export)
  - Audio & Microphone *(real `cpal` device enumeration + live dB meter + Silero VAD sliders)*
  - Settings & Shortcuts (`Hold to dictate`, `Double-tap Ctrl` lock, `Reduce transparency`, `Strict offline mode`, `Show Trace in sidebar`)
  - Live Dictation Preview-First Overlay (single card, `Stop & paste`, `Esc` to cancel)
  - First-Run Onboarding, System Tray & Floating HUD states, Empty/Error states, and Recovery/Edge states
- **Global hotkey**: `Ctrl + Space` (hold to dictate) and `Ctrl + Shift + V` (paste last transcript).
- **Real clipboard & auto-paste**: Uses Windows `SendInput` (`Ctrl+V`) and detects failure (e.g., elevated Administrator target windows).
- **Local storage**: Config and history saved under `%APPDATA%\TinyASR\`.

## Real `tinyasr` Engine Feature

To compile with the upstream `dkaraush/tinyasr` crate enabled:

```bash
cargo build --release --features real-engine
```

> Requires Windows 10/11 (WebView2 runtime is pre-installed on Windows 11).
