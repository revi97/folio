<div align="center">

# Folio

**A fast, local-only media player & library for macOS, Windows, and Linux**  
Built with Rust, `egui` / `eframe` (`glow`), `libmpv`, and SQLite (`FTS5`).

[![License: GPL-3.0-or-later](https://img.shields.io/badge/License-GPL--3.0--or--later-blue.svg)](LICENSE)
[![Platform: macOS, Windows & Linux](https://img.shields.io/badge/Platform-macOS%20%7C%20Windows%20%7C%20Linux-lightgrey.svg)](#download--install-unsigned-builds)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-orange.svg)](Cargo.toml)

<br/>

![Folio Preview](docs/images/folio-preview.gif)

</div>

---

## Highlights
- **Local-only & private:** Scans only the folders you add (recursively), once a day and on **Scan now**. Never modifies or deletes media files. Zero telemetry or analytics.
- **Editorial Paper design:** Default **Paper** theme plus **Newsprint**, **Sepia**, **Wire**, **Ink**, **Midnight**, **Forest**, and **Follow System** mode, using bundled **Fraunces** and **Inter** fonts.
- **Separate Video & Music Players:** Full-bleed video playback with minimal dark-scrim HUD controls, and a vinyl-sleeve music player with queue, shuffle/repeat, gapless, ReplayGain, 10-band EQ, synced `.lrc` lyrics, animated audio waves, and a compact **Mini Window** mode.
- **Menus & Playlists:** VLC-style top menu bar (**Media**, **Playback**, **Audio**, **Video**, **Subtitle**, **View**, **Tools**), M3U/M3U8 playlist open/save/import/export, and instant full-text search (`FTS5`).
- **Keyless artwork:** Optionally fetches thumbnails from keyless public sources (TVmaze, Cover Art Archive, Wikimedia Commons) with local disk caching, falling back to embedded art, sidecars (`poster.jpg`, `cover.jpg`, `folder.jpg`), video frame grabs, or generated typographic covers.

---

## Screenshots

| Paper Theme (Home) | Ink Theme (Home) |
|---|---|
| ![Paper Home](docs/images/paper_home.png) | ![Ink Home](docs/images/ink_home.png) |

| Wire Theme (Home) | Music Player |
|---|---|
| ![Wire Home](docs/images/wire_home.png) | ![Music Player](docs/images/paper_music_player.png) |

| Video Player |
|---|
| ![Video Player](docs/images/paper_video_player.png) |

---

## Download & Install (Unsigned Builds)

### macOS (Homebrew Tap)
```zsh
brew tap revi97/folio
brew install --cask --no-quarantine folio
```
Or download `Folio-macos-arm64.dmg` / `Folio-macos-x86_64.dmg` from [GitHub Releases](https://github.com/revi97/folio/releases) and drag `Folio.app` to **Applications**.

### Windows
Download from [GitHub Releases](https://github.com/revi97/folio/releases):
- `Folio-Setup-x86_64.exe` — Standard 5-step setup wizard (recommended)
- `Folio-windows-x86_64.msi` — MSI installer
- `Folio-windows-x86_64-portable.zip` — Portable ZIP (`folio.exe` + `libmpv-2.dll`)

On Windows, runtime and crash logs are written to `%LOCALAPPDATA%\folio\logs\folio.log`.

### Linux
Download from [GitHub Releases](https://github.com/revi97/folio/releases):
- `Folio-linux-0.1.13-amd64.deb` — Debian / Ubuntu package (`sudo apt install ./Folio-linux-0.1.13-amd64.deb`)
- `Folio-linux-x86_64.tar.gz` — Standalone binary (`libmpv` required)

> **Unsigned App Notice:** Release builds without paid Apple Developer ID or Windows Authenticode certificates will trigger **macOS Gatekeeper** or **Windows SmartScreen** (*More info → Run anyway*) on first launch.

---

## Running from Source

### Prerequisites
- **Rust** (stable toolchain)
- **macOS:** `brew install mpv pkg-config`
- **Windows:** `libmpv-2.dll` dev archive (`MPV_LIB_DIR` pointing to the directory containing `libmpv.dll.a` / `mpv.lib`)
- **Linux (Ubuntu/Debian):** `sudo apt-get install -y libmpv-dev pkg-config libxkbcommon-dev libwayland-dev libgl1-mesa-dev libdbus-1-dev`

### Commands
```zsh
# UI preview with mock data
cargo run --features mock

# Full app in release mode (recommended for fast startup)
cargo run --release

# Run unit tests
cargo test
```

---

## Keyboard Shortcuts

| Shortcut | Action |
|---|---|
| `Cmd+B` / `Ctrl+B` | Toggle sidebar |
| `Space` | Play / Pause |
| `Left` / `Right` | Seek `-10s` / `+10s` (`Shift`: `-30s` / `+30s`) |
| `J` / `L` | Seek `-10s` / `+10s` |
| `0`–`9` | Jump to `0%`–`90%` |
| `Home` / `End` | Jump to start / end |
| `[` / `]` | Decrease / increase playback speed |
| `.` | Frame step (`+1`) |
| `R` / `T` | Move subtitles up / down |
| `Up` / `Down` / Scroll | Adjust volume (`±5%`) |
| Double-click / Click video | Fullscreen / Play-Pause |
| `F` | Toggle fullscreen |
| `M` | Mute / Unmute |
| `Esc` | Exit player or close detail view |

---

## Project Structure
- `src/app.rs` — main application state, lazy `libmpv` init, shortcuts, background scanning & artwork workers
- `src/ui/` — library views, Video Player HUD, Music Player + Mini Window + audio waves, menu bar, settings
- `src/player/` — `libmpv` OpenGL render callback & audio player
- `src/scanner/` — incremental recursive media scanner & show/music folder grouping
- `src/db/` — SQLite persistence & FTS5 search index
- `src/artwork/` — keyless online artwork fetcher, embedded/sidecar extractor, `ffmpeg` frame grabber
- `src/win_log.rs` — Windows-only file logger and panic hook
- `packaging/` — Windows NSIS (`folio-installer.nsi`), WiX MSI (`folio.wxs`), and Homebrew Cask (`folio.rb`)

---

## License
Folio is licensed under **GPL-3.0-or-later** (compatible with bundled `libmpv`/FFmpeg builds and all Rust crate dependencies). See [LICENSE](LICENSE) and [THIRD_PARTY.md](THIRD_PARTY.md).

---

*Built with AI.*
