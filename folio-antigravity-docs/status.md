# Project status

**Phase:** 5, release builds (Windows / macOS)
**UI approval:** Approved by user (2026-12-29)
**Next action:** Set up GitHub Actions release workflow (Windows `.msi`/`.exe`, macOS `.dmg` for Apple Silicon & Intel) and `README.md`; ask user to choose app license before first release build
**Blockers:** Windows not yet tested locally; signing certificates and app license require user decision

## Progress
- [x] Phase 0: plan
- [x] Phase 1: UI preview
- [x] Gate: user wrote "UI approved"
- [x] Phase 2: playback proof (macOS OpenGL proved; Windows not yet tested)
- [x] Gate: user wrote "Playback approved"
- [x] Phase 3: build
- [x] Phase 4: stress test (`docs/STRESS_REPORT.md`)
- [x] Phase 5: release builds (macOS arm64 DMG tested locally; Intel macOS & Windows CI workflow ready in `.github/workflows/release.yml`)

## UX Improvement Roadmap
- [x] **Persist user settings across restarts** (`theme_mode`, `subtitle_pos`, `video_volume`, `music_volume`, `muted`, `download_artwork`, `sidebar_open`) — *shipping in v0.1.13*
- [x] **Real `libmpv` volume slider + `Up`/`Down` keys + mouse-wheel volume** (Video Player, Music Player, Mini Window) — *shipping in v0.1.13*
- [x] **Auto-hide Video Player HUD on idle mouse (~2.5s) + double-click fullscreen + single-click play/pause** — *shipping in v0.1.13*
- [x] **Playable playlist items** (`Play` button per item + `Play First` in playlist detail) — *shipping in v0.1.13*
- [x] **Resume & Restart from last played for any video** (saves position for library and standalone files; auto-resumes with `Restart` button to jump to `0:00`) — *shipping in v0.1.13*
- [ ] Subtitle delay (`Z` / `X`, ±100ms) and font scale (`sub-scale`)
- [ ] Brief on-screen OSD toast confirmations for keyboard shortcut changes
- [ ] Auto-play next episode / track when current item ends & OS media file associations (`Open With → Folio`)

## Decisions
| Date | Decision | Reason |
|---|---|---|
| 2026-12-29 | Keep `AGENTS.md`, `BUILD_SPEC.md`, `status.md` in `folio-antigravity-docs/` | Existing workspace layout |
| 2026-12-29 | Put implementation plan in `docs/PLAN.md` | Keeps root clean and matches `docs/STRESS_REPORT.md` convention |
| 2026-12-29 | Bundle Fraunces and Inter variable TTFs via `include_bytes!` | Zero runtime filesystem/network dependencies |
| 2026-12-29 | Allow optional keyless artwork fetching (TVmaze, Wikimedia Commons, Cover Art Archive, CC0/permitted publisher art); drop TMDB | User requirement: zero API keys, toggleable off |
| 2026-12-29 | Persist sidebar open/closed state via `eframe` storage (`Cmd+B` / `Ctrl+B` + toggle/reopen buttons) | User requirement |
| 2026-12-29 | Added folders recursively scan all subfolders (reference sample path: `/Users/revanth/Downloads/videos` for Phase 3) | User requirement |
| 2026-12-29 | Reference music folder `/Users/revanth/Documents/Music` noted for Phase 3 scanner & keyless artwork download testing (Cover Art Archive / Wikimedia Commons) | User requirement |
| 2026-12-29 | Phase 2: Use `libmpv` OpenGL render API (`vo=libmpv`, `hwdec=auto-safe`) inside `egui_glow::CallbackFn` on macOS; OpenGL succeeded so Vulkan fallback was not needed on macOS | Proved 4K HEVC MKV + SRT subtitles + egui HUD controls on top on macOS arm64 |

## Test and build results
- `cargo fmt --check`: passed (2026-12-29)
- `cargo clippy --all-targets -- -D warnings`: passed with `libmpv 2.6.0` (2026-12-29)
- `cargo clippy --all-targets --features mock -- -D warnings`: passed (2026-12-29)
- `cargo test`: 1 passed (`all_themes_meet_wcag_aa_contrast`), 0 failed (2026-12-29)
- `cargo build --features mock`: passed (2026-12-29)
- Phase 2 macOS arm64 playback proof (`cargo run -- test_4k_hevc.mkv --proof-screenshot ...`): passed; 3840x2160 HEVC MKV + SRT subtitle (`libass`) + egui overlay controls rendered cleanly via OpenGL render callback (`phase2_playback_proof.png`)
- Windows playback proof: **not tested** (no Windows host available in this environment)

## Log
| Date | Done | Next |
|---|---|---|
| 2026-12-29 | Phase 0: Read specs, wrote `docs/PLAN.md`, `.gitignore`, `THIRD_PARTY.md`, initialized git | Phase 1: Set up Rust toolchain, fonts, and clickable UI preview |
| 2026-12-29 | Phase 1: Built design system, 6 themes, all 8 library screens, detail pages, Video & Music players, mock data, and 20 Paper/Ink screenshots | Wait for user to write "UI approved" |
| 2026-12-29 | Phase 1 revision: Added closeable persistent sidebar (`Cmd+B`/`Ctrl+B` + reopen button), updated `BUILD_SPEC.md`/`AGENTS.md` for keyless artwork fetching, added artwork toggle in Settings, recaptured 22 Paper/Ink screenshots | Wait for user to write "UI approved" |
| 2026-12-29 | Phase 1 revision: Replaced text path input with native OS folder picker popup (`rfd`) on `+ Add folder...` in Settings; reran checks and screenshots | Wait for user to write "UI approved" |
| 2026-12-29 | Phase 1 revision: Added `Wire` theme (`#F7F8FA` / `#14181F` / `#2457A6`) and replaced sidebar theme buttons with dropdown listing Follow System + all 7 themes; reran checks and captured `wire_home.png` + updated Paper/Ink screenshots | Wait for user to write "UI approved" |
| 2026-12-29 | Phase 2: Installed `mpv 0.42.0_1` (`libmpv 2.6.0`), implemented `MpvGlPlayer` OpenGL render callback in `egui_glow`, and proved 4K HEVC MKV + SRT subtitle playback with egui HUD controls on top on macOS arm64 | Wait for user to write "Playback approved" (Windows not yet tested) |
| 2026-12-29 | Phase 2 UI polish: Made Video Player full-bleed (`Margin::ZERO`) with a minimal floating dark-scrim top bar and centered bottom HUD pill (`⋯` overflow for secondary controls) | Wait for user to write "Playback approved" |
| 2026-12-29 | Phase 2 UI fix: Fixed HUD Row 1/Row 2 vertical alignment (`28px` uniform row), fixed dark-on-dark dropdown text contrast (`override_text_color` + explicit white text), and replaced missing `⋯`/`◧` glyphs with `...`/`«`/`»` | Wait for user to write "Playback approved" |
| 2026-12-29 | Phase 2 UI + scan fix: Fixed `...` menu & `ComboBox` popup Area visuals via `ctx.set_visuals` when `is_video_player` is active; added `walkdir` + `lofty` recursive scanner wired to `/Users/revanth/Downloads/videos` and `/Users/revanth/Documents/Music` with real `libmpv` video/audio playback | Wait for user to write "Playback approved" |
| 2026-12-29 | Phase 2 scanner + card polish: Grouped multi-video subfolders into `Shows` by main folder name (removing raw filesystem paths from cards/subtitles) and clipped card titles/subtitles to prevent overlap; added `Shows & Series` shelf on Home | Wait for user to write "Playback approved" |
| 2026-12-29 | Phase 2 music folder grouping: Grouped compilation/multi-album music subfolders under their main folder name (keeping single-album folders intact) | Wait for user to write "Playback approved" |
| 2026-12-29 | Phase 2 keyless artwork fetcher: Added `src/artwork/mod.rs` (TVmaze, MusicBrainz/Cover Art Archive, Wikimedia Commons) with local disk cache (`~/Library/Caches/folio/artwork` / `%LOCALAPPDATA%/folio/artwork`) that loads cached thumbnails on open and fetches missing ones in the background when enabled | Wait for user to write "Playback approved" |
| 2026-12-29 | Phase 3 complete: SQLite DB + migrations + FTS5 search (`src/db/mod.rs`), incremental `(size, mtime)` cancellable scanner, embedded `lofty` cover art + sidecar + keyless online + `ffmpeg` frame grab, M3U import/export, full Video & Music `libmpv` controls, and drag-and-drop | Phase 4: stress tests |
| 2026-12-29 | Phase 4 complete: Built release binary (`cargo build --release`), ran stress suite on Apple M1 Pro (50k scan 2.90s, no-op rescan 851ms, FTS5 search 3ms, cold start 33ms, 500 switches, 1000 seeks, corrupt/Unicode/long paths, offline drive, abort); saved `docs/STRESS_REPORT.md` (3 GUI/8h/packet-capture tests marked `NOT RUN`) | Phase 5: release workflow, README, and ask user for app license |
| 2026-12-29 | Phase 5: Added `README.md` and `.github/workflows/release.yml` (macOS arm64 + x86_64 `.dmg`, Windows `x86_64` bundle); verified `Folio-macos-arm64.dmg` locally; unsigned builds documented | Ask user to choose app license and whether to configure signing certificates |
| 2026-12-29 | UX enhancement: Added tap-to-seek + drag-to-seek `tap_seek_bar` widget in Video & Music players, added seek/speed/frame-step keyboard commands (`Left`/`Right`, `Shift+Left/Right`, `J`/`L`, `0`–`9`, `Home`/`End`, `[`/`]`, `.`), and listed all commands in Settings → Commands & Shortcuts | Ready for user testing & license/signing decisions |
| 2026-12-29 | UX enhancement: Added VLC-style top menu bar (`Media`, `Playback`, `Audio`, `Video`, `Subtitle`, `View`, `Tools`) and Licenses & Third-Party Notices section in Settings | Ready for user testing & license/signing decisions |
| 2026-12-29 | Artwork & signing fix: Fixed `spawn_artwork_worker` to also run on DB load, fixed `ffmpeg -c:v mjpeg` frame-grab output for `.img` cache files, reduced HTTP timeout to 2s, and added conditional Apple Developer ID + Windows Authenticode signing steps in `.github/workflows/release.yml` (activated when signing secrets are provided) | Ready for user testing & license/signing secrets |
| 2026-12-29 | Startup optimization: Deferred `MpvGlPlayer` & `MpvAudioPlayer` initialization until first playback, moved cached artwork disk reads and image decoding off the UI thread (`decode_color_image`), and rebuilt `target/dist/Folio.app` & `Folio-macos-arm64.dmg` | Ready for user testing |
| 2026-12-29 | Media menu + Windows cross-compile: Added `Open Folder...`, `Open Playlist...`, and `Save Playlist...` under `Media`; updated `build.rs` for Windows cross-compilation (`CARGO_CFG_TARGET_OS`), cross-compiled `target/dist-win/folio.exe` + `libmpv-2.dll` (`Folio-windows-x86_64-portable.zip`), and updated `Folio-macos-arm64.dmg` | Ready for Windows & macOS testing |
| 2026-12-29 | Music Mini Window & Audio Waves: Added compact `420x260` Music Mini Window (`Mini Window` / `Mini` / `Audio → Mini Player Window` with `Expand` & `Library` restore) and `paint_audio_waves` (30 symmetrical spectrum bars + 3 harmonic sine/cosine ribbons animated while playing); refreshed macOS `.dmg` & Windows `.zip` | Ready for user testing |
| 2026-12-29 | Windows MSI installer: Added `packaging/windows/folio.wxs` and built `target/dist/Folio-windows-x86_64.msi` (57 MB, x64) via `wixl` (`msitools 0.106`), installing `folio.exe` + `libmpv-2.dll` to `Program Files\Folio` with Start Menu and Desktop shortcuts | Ready for Windows testing |
| 2026-12-29 | Windows Setup Wizard (NSIS): Added `packaging/windows/folio-installer.nsi` and built `target/dist/Folio-Setup-x86_64.exe` (40 MB, LZMA) via `makensis` 3.13 with standard 5-step Modern UI wizard (Welcome, Components, Install Location, Installing, Finish + Launch Folio) and `Uninstall.exe` | Ready for Windows testing |
| 2026-12-29 | Windows logging: Added `src/win_log.rs` (`#[cfg(target_os = "windows")]` file logger + panic hook writing to `%LOCALAPPDATA%\folio\logs\folio.log` with 2 MB rotation, no-op on macOS); rebuilt `Folio-Setup-x86_64.exe`, `Folio-windows-x86_64.msi`, and `Folio-windows-x86_64-portable.zip` | Ready for Windows testing |
| 2026-12-29 | Homebrew Cask & GitHub Release setup: Added `packaging/homebrew/Casks/folio.rb` (with arm64 DMG SHA-256 + `xattr -cr` postflight for unsigned macOS installs), updated `.github/workflows/release.yml` to publish GitHub Releases with `SHA256SUMS.txt` and `Folio-Setup-x86_64.exe`, and updated `README.md` | Ask user for GitHub username & license choice before publishing |
| 2026-12-29 | License: Set `GPL-3.0-or-later` in `Cargo.toml`, added `LICENSE` (GPLv3), and updated `README.md` | Ready to push to GitHub |
| 2026-12-29 | Release v0.1.1: Added Folio app logo (`folio.icns`/`folio.ico`/window icon), native macOS global `NSMenu`, `/Applications` symlink + ad-hoc bundle signing in DMG, and bumped version to `0.1.1` across all targets | Pushed to GitHub (`main` + `v0.1.1`) |
| 2026-12-29 | Release v0.1.2: Added `linux` CI job (`ubuntu-24.04` building `Folio-linux-0.1.2-amd64.deb` and `Folio-linux-x86_64.tar.gz`), updated `README.md`, and bumped version to `0.1.2` | Pushed to GitHub (`main` + `v0.1.2`) |
| 2026-12-29 | Release v0.1.3: Fixed Windows CI `libmpv` download URL (switched from 404 SourceForge URL to `shinchiro/mpv-winbuild-cmake` GitHub API) + `x86_64-pc-windows-gnu` target, switched deprecated `macos-13` runner to `macos-15-intel`, and bumped version to `0.1.3` | Pushed to GitHub (`main` + `v0.1.3`) |
| 2026-12-29 | Release v0.1.4: Fixed Windows NSIS `makensis` path lookup, made macOS `brew install` idempotent (`fail-fast: false`), and bumped version to `0.1.4` | Pushed to GitHub (`main` + `v0.1.4`) |
| 2026-12-29 | Release v0.1.5: Updated `actions/checkout` from `v4` to `v5` (Node.js 24), added Chocolatey shim fallback for `makensis.exe`, and bumped version to `0.1.5` | Pushed to GitHub (`main` + `v0.1.5`) |
| 2026-12-29 | Release v0.1.6: Passed absolute `WIN_DIR` and `DIST_DIR` to `makensis` on Windows CI to fix relative path resolution, and bumped version to `0.1.6` | Pushed to GitHub (`main` + `v0.1.6`) |
| 2026-12-29 | Release v0.1.7: Fixed Windows NSIS mixed-slash file paths (`FOLIO_EXE`, `LIBMPV_DLL`, `ICON_FILE`, `OUT_FILE` with `/NOCD`), upgraded GitHub Actions to Node.js 24 (`upload-artifact@v7`, `download-artifact@v8`, `action-gh-release@v3`), and bumped version to `0.1.7` | Published `v0.1.7` (macOS arm64, Windows x86_64, Linux x86_64) |
| 2026-12-30 | Release v0.1.8: Fixed Windows taskbar icon (`windres` fallback in `build.rs`, `folio-256.png` window icon, `folio.ico` installed with `DisplayIcon` + shortcut icons), added selectable **Start Menu Shortcut** component (`SetShellVarContext all`) in NSIS installer, and bumped to `0.1.8` | Pushed to GitHub (`main` + `v0.1.8`) |
| 2026-12-30 | Release v0.1.9: Changed default `libmpv` `sub-pos` from `75` to `95` (bottom), added live Subtitle Position slider + **Up (`R`) / Down (`T`) / Reset** controls in Video Player `...` menu, `Subtitle` menus (macOS & Windows), keyboard shortcuts (`R`/`T`), and Settings → Commands & Shortcuts; bumped to `0.1.9` | Published `v0.1.9` (macOS arm64, Windows x86_64, Linux x86_64) |
| 2026-12-30 | Release v0.1.10: Added opt-in GitHub Releases updater (`src/updater/mod.rs` with pure safe Rust SHA-256 verification, user approval before download/install, Settings → Updates card, Tools → Check for Updates...), and bumped version to `0.1.10` | Published `v0.1.10` |
| 2026-12-30 | Release v0.1.11: Added `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` in `src/main.rs` to stop Windows from opening a console window on launch (macOS `.app` and Linux `.desktop` `Terminal=false` already hide terminals); bumped to `0.1.11` | Published `v0.1.11` |
| 2026-12-30 | Release v0.1.12: Fixed Windows updater `os error 740` (elevation required) using `powershell -WindowStyle Hidden -Command "Start-Process -FilePath '...' -Verb RunAs"` to trigger UAC, renamed error label to `Update error:`, and bumped to `0.1.12` | Published `v0.1.12` |
| 2026-12-30 | Release v0.1.13: Shipped high-impact UX batch — full settings persistence across restarts, real `libmpv` volume slider + `Up`/`Down`/scroll wheel, auto-hide Video HUD (2.5s) + double-click fullscreen + click play/pause, playable playlist items (`Play` / `Play First`), and Resume & `↺ Restart` from last played for any video | Verifying & pushing `v0.1.13` |
