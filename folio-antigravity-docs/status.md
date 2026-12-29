# Project status

**Phase:** 2, playback proof (macOS OpenGL proved; waiting for Windows verification / "Playback approved")
**UI approval:** Approved by user (2026-12-29)
**Next action:** Wait for user to write "Playback approved" (and/or test on Windows), then begin Phase 3
**Blockers:** No Windows machine available in this environment; Windows OpenGL render callback not yet tested

## Progress
- [x] Phase 0: plan
- [x] Phase 1: UI preview
- [x] Gate: user wrote "UI approved"
- [x] Phase 2: playback proof (macOS OpenGL proved; Windows not yet tested)
- [ ] Phase 3: build
- [ ] Phase 4: stress test
- [ ] Phase 5: release builds (Windows / macOS)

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
