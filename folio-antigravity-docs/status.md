# Project status

**Phase:** 1, UI preview (waiting for user approval)
**UI approval:** Requested
**Next action:** Wait for user to write "UI approved", then begin Phase 2 (playback proof)
**Blockers:** None (macOS tested; Windows not yet tested)

## Progress
- [x] Phase 0: plan
- [x] Phase 1: UI preview
- [ ] Gate: user wrote "UI approved"
- [ ] Phase 2: playback proof (Windows / macOS)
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

## Test and build results
- `cargo fmt --check`: passed (2026-12-29)
- `cargo clippy --all-targets --features mock -- -D warnings`: passed (2026-12-29)
- `cargo test --features mock`: 1 passed (`all_themes_meet_wcag_aa_contrast`), 0 failed (2026-12-29)
- `cargo build --features mock`: passed (2026-12-29)
- `cargo run --features mock -- --screenshots ...`: captured 22 screenshots (10 screens × Paper & Ink + Paper/Ink Home with sidebar closed) on macOS arm64; not yet tested on Windows

## Log
| Date | Done | Next |
|---|---|---|
| 2026-12-29 | Phase 0: Read specs, wrote `docs/PLAN.md`, `.gitignore`, `THIRD_PARTY.md`, initialized git | Phase 1: Set up Rust toolchain, fonts, and clickable UI preview |
| 2026-12-29 | Phase 1: Built design system, 6 themes, all 8 library screens, detail pages, Video & Music players, mock data, and 20 Paper/Ink screenshots | Wait for user to write "UI approved" |
| 2026-12-29 | Phase 1 revision: Added closeable persistent sidebar (`Cmd+B`/`Ctrl+B` + reopen button), updated `BUILD_SPEC.md`/`AGENTS.md` for keyless artwork fetching, added artwork toggle in Settings, recaptured 22 Paper/Ink screenshots | Wait for user to write "UI approved" |
| 2026-12-29 | Phase 1 revision: Replaced text path input with native OS folder picker popup (`rfd`) on `+ Add folder...` in Settings; reran checks and screenshots | Wait for user to write "UI approved" |
| 2026-12-29 | Phase 1 revision: Added `Wire` theme (`#F7F8FA` / `#14181F` / `#2457A6`) and replaced sidebar theme buttons with dropdown listing Follow System + all 7 themes; reran checks and captured `wire_home.png` + updated Paper/Ink screenshots | Wait for user to write "UI approved" |
