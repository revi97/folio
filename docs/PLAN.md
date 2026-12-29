# Folio — Implementation Plan & Folder Structure

## Overview
Folio is a local-only media player and library for Windows and macOS, built in Rust with `egui`/`eframe` (`glow` OpenGL renderer) and `libmpv`, SQLite (`rusqlite` + FTS5), `lofty` (audio tags), and `walkdir` (file scanning). No Tauri, web views, HTML, JavaScript, Node, or outbound network requests.

## Folder Structure
```text
folio/
├── Cargo.toml                  # Crate manifest with pinned versions & `mock` feature
├── Cargo.lock
├── THIRD_PARTY.md              # Licenses of all Rust crates, C libs (libmpv, SQLite), & fonts
├── README.md                   # Build, run, and user guide
├── .gitignore
├── assets/
│   └── fonts/                  # Bundled Fraunces (serif) and Inter (sans) font files
├── docs/
│   ├── PLAN.md                 # This implementation plan
│   └── STRESS_REPORT.md        # Phase 4 stress test results
├── folio-antigravity-docs/     # Source-of-truth specs & status log
│   ├── AGENTS.md
│   ├── BUILD_SPEC.md
│   └── status.md
├── src/
│   ├── main.rs                 # Entry point, window setup, CLI/Open-with args
│   ├── app.rs                  # Top-level eframe::App state, navigation, keyboard shortcuts
│   ├── theme/
│   │   ├── mod.rs              # Theme enum, follow-system detection, token loader
│   │   └── tokens.rs           # Paper, Newsprint, Sepia, Ink, Midnight, Forest tokens
│   ├── design/
│   │   ├── mod.rs              # Design system exports
│   │   ├── typography.rs       # Fraunces + Inter font setup & text styles
│   │   ├── grain.rs            # Subtle paper grain texture generator (cached)
│   │   ├── cards.rs            # Poster/album/episode cards, shadows, hover states
│   │   ├── shelves.rs          # Spotify-style horizontal shelves & featured hero
│   │   ├── states.rs           # Empty, loading, scanning, error state components
│   │   └── wash.rs             # Soft color wash extracted from artwork for detail pages
│   ├── model/
│   │   ├── mod.rs              # MediaItem, Film, Show, Season, Episode, Album, Artist, Track, Playlist, Folder
│   │   └── mock.rs             # Rich mock library & playback state (compiled with `mock` feature)
│   ├── ui/
│   │   ├── mod.rs              # Screen router & layout (sidebar, content area, music bar)
│   │   ├── sidebar.rs          # Left navigation rail & theme quick-switch
│   │   ├── home.rs             # Home screen (featured hero + horizontal shelves)
│   │   ├── films.rs            # Films grid, filters, sort, film detail page
│   │   ├── shows.rs            # Shows grid, show/season/episode drill-down, watched state
│   │   ├── music.rs            # Albums, artists, songs, genres, album detail page
│   │   ├── playlists.rs        # Playlists list, detail, reorder, M3U import/export
│   │   ├── liked.rs            # Favourited items across video & music
│   │   ├── search.rs           # Instant search grouped by type
│   │   ├── settings.rs         # Folders, scanning schedule, themes, playback, shortcuts
│   │   ├── video_player.rs     # Full-bleed video player UI + idle-fading HUD controls
│   │   └── music_player.rs     # Vinyl-sleeve music player, queue, EQ, synced .lrc lyrics, mini bar
│   ├── db/                     # (Phase 3) SQLite + FTS5 + migrations
│   ├── scanner/                # (Phase 3) Incremental folder walker, tagger, artwork extractor
│   └── player/                 # (Phase 2/3) libmpv OpenGL render callback (or Vulkan fallback)
└── .github/
    └── workflows/
        └── release.yml         # (Phase 5) Windows & macOS (arm64 + x86_64) installer builds
```

## Phase Breakdown & Gates

### Phase 0: Plan & Git Setup (Current)
- Write `docs/PLAN.md` with architecture and folder layout.
- Initialize git repository, `.gitignore`, and `THIRD_PARTY.md`.
- Update `folio-antigravity-docs/status.md`.

### Phase 1: Clickable UI Preview (`--features mock`)
- Install/verify Rust toolchain and bundle Fraunces & Inter fonts locally.
- Build the design system: 6 themes (Paper default, Newsprint, Sepia, Ink, Midnight, Forest) with WCAG AA contrast, follow-system mode, paper grain, typography, cards, horizontal shelves, and state views (empty, loading, scanning, error).
- Build all 8 library screens (Home, Films, Shows, Music, Playlists, Liked, Search, Settings), detail pages with soft color wash, and both separate Video Player and Music Player screens + persistent bottom music bar.
- Populate rich mock data behind `#[cfg(feature = "mock")]` so `cargo run --features mock` launches a full interactive prototype.
- Verify `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, and `cargo build --features mock`.
- Capture screenshots of every screen in Paper and Ink themes.
- **GATE:** Stop and wait for the user to write `"UI approved"`.

### Phase 2: Playback Proof (Windows & macOS)
- Integrate `libmpv` render API into `egui`/`eframe` `glow` OpenGL paint callback.
- Test 4K HEVC MKV with subtitles and controls drawn on top on both macOS and Windows.
- If OpenGL fails on either platform, evaluate `vo=gpu-next` + `gpu-api=vulkan` (MoltenVK on macOS) with transparent overlay controls, document in `status.md`, and ask the user.
- **GATE:** Stop and wait for the user to write `"Playback approved"`.

### Phase 3: Full App Build (Tests at Every Step)
1. **Database:** SQLite via `rusqlite`, migrations, FTS5 search index, playback history, playlists, custom metadata edits.
2. **Folder Picker & Scanner:** Native folder picker, Video/Music/Mixed classification, 24h auto-scan + timer + "Scan now", incremental `(path, size, mtime)`, cancellable background worker, symlink-escape protection, offline drive handling, `S01E02` / `Title (Year)` / `lofty` grouping, artwork pipeline (embedded -> sidecar -> frame grab -> typographic paper cover).
3. **Library Screens:** Wire all 8 screens and detail pages to SQLite; virtualize large grids; async texture cache.
4. **Video Player:** Full-bleed playback, idle-fading controls, thumbnail seek preview, resume, next episode, audio/subtitle tracks, external subtitles, delay & style, 0.25x–4x speed, frame step, chapters, A-B loop, aspect ratio, screenshot, PiP, hardware decoding.
5. **Music Player:** Queue, shuffle, repeat, gapless playback, ReplayGain, 10-band EQ, `.lrc` synced lyrics, mini player, persistent playback while browsing.
6. **System Integration:** Media keys, OS now-playing, drag-and-drop, "Open with", VLC shortcuts.
7. **Playlists, Search & Settings:** M3U import/export, instant FTS5 search, theme/shortcut/folder settings.

### Phase 4: Stress Testing
- Run all 12 stress tests in `BUILD_SPEC.md` §8 on release builds (50k file scan, <60s no-op rescan, 10k grid 60fps scroll, <200ms search, <3s cold start, 500 file switches, 4h video/music playback, 1,000 rapid seeks, malformed/long/Unicode paths, drive unplug, mid-scan kill, network traffic monitoring).
- Fix failures, rerun, and save `docs/STRESS_REPORT.md` with hardware specs.

### Phase 5: Release Builds & Installers
- Ask user to choose the app's license before first release build.
- Set up GitHub Actions for Windows (`.msi`, `.exe`) and macOS (`.dmg` for Apple Silicon & Intel), bundling `libmpv` and all dependencies without requiring Homebrew.
- Document Gatekeeper/SmartScreen behavior (ask before buying/using signing certificates).
