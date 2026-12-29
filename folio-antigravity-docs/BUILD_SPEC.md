# Folio: build specification

"Folio" is a working name. Folio is a local-only media player and library for Windows and macOS: a VLC alternative with a Plex-style library that looks and feels like fine paper.

Read `AGENTS.md` (rules) and `status.md` (progress) before doing anything.

## 1. Scope
**In version 1**
- Video and music playback from local files
- A library built only from folders the user adds
- Separate video and music experiences
- Spotify-style sections and navigation
- Multiple themes, Paper by default
- Installers for Windows and macOS

**Out of scope:** streaming, network shares, casting, accounts, telemetry, disc playback, transcoding. The app has no telemetry or analytics; the only optional network activity is keyless artwork fetching (which can be turned off).

**Reference:** https://github.com/videolan/vlc is a reference for expected playback behaviour only. Do not copy its code or artwork.

## 2. Stack
| Part | Choice |
|---|---|
| Language | Rust (stable) for all app code, UI included |
| UI | `egui` with `eframe`, using the `glow` (OpenGL) renderer |
| Playback | libmpv (video and audio), render API |
| Database | SQLite through `rusqlite`, with FTS5 search |
| Audio tags | `lofty` |
| File walking | `walkdir` |

No Tauri, web view, HTML, JavaScript or Node. libmpv and SQLite are C libraries, used through Rust bindings.

**Playback risk.** mpv draws into egui's OpenGL frame through a paint callback, with controls on top. Prove this on Windows and macOS in Phase 2 before building features. macOS has deprecated OpenGL, so test it carefully. If it fails, give mpv its own native video surface with `vo=gpu-next` and `gpu-api=vulkan` (MoltenVK on macOS), and draw controls in a transparent overlay window. mpv's released render API has no Vulkan backend, so Vulkan cannot simply replace OpenGL inside egui's frame. Prove embedding and overlay behaviour before relying on this. Record the decision in `status.md` and ask the user.

**Design risk.** egui does not give a polished look by default. Build a small design system first (theme tokens, fonts, cards, shelves, textures, shadows) and use it everywhere. Virtualise large grids and cache textures.

**Licensing.** mpv is GPL by default and can be built as LGPL. List the license of every bundled library in `THIRD_PARTY.md`. Ask the user to choose the app's license before the first release build.

## 3. Library and scanning
- First run: ask the user to add folders. Never pre-select or scan anything else.
- Each folder is marked Video, Music or Mixed, and recursively scans all subfolders inside it. It can be removed, excluded from, or rescanned.
- Scan once a day: on launch if the last successful scan is over 24 hours old, and on a timer while the app stays open. A "Scan now" button is always available. No background service when the app is closed.
- Scans are incremental (path, size, modified time), cancellable, low priority and never block the UI.
- Do not follow links that lead outside the chosen folders. Never modify, move or delete media files.
- A disconnected drive marks items "offline"; it does not delete them or their history.
- Video formats: mp4, mkv, mov, avi, webm, m4v, ts, wmv. Audio: mp3, flac, m4a, aac, ogg, opus, wav, aiff.
- Grouping: detect `S01E02` patterns or multi-video folders (grouping by the main folder name) for shows and seasons, `Title (Year)` for films, tags for artists and albums.
- Artwork: optionally fetch video and music thumbnails from keyless public sources (such as TVmaze, Wikimedia Commons, Cover Art Archive, and CC0 or official publisher artwork whose terms allow this use), respecting each source's attribution and rate limits (no API keys; no TMDB). Downloads can be turned off in Settings. If there is no match or downloads are off, fall back to embedded art, then `poster.jpg`, `cover.jpg` or `folder.jpg`, then a video frame grab, then a generated typographic paper cover.
- Metadata can be edited in the app and is stored in the database only.

## 4. Screens and navigation
Left sidebar, content area, persistent bottom bar for music.

| Section | Contents |
|---|---|
| Home | Continue watching, recently added, jump back in, one large featured item |
| Films | Poster grid, filters, sort |
| Shows | Show, season, episode, with watched state |
| Music | Albums, artists, songs, genres |
| Playlists | Create, reorder, import and export M3U |
| Liked | Favourited items |
| Search | Instant results grouped by type |
| Settings | Folders, scanning, themes, playback, shortcuts |

Horizontal shelves on Home, Spotify-style. Detail pages use large artwork with a soft colour wash taken from it. Every screen needs empty, loading, scanning and error states.

## 5. Players
**Video:** full-bleed, controls fade when idle. Seek bar with thumbnail preview, resume position, next episode, audio and subtitle tracks, external subtitles, subtitle delay and style, speed 0.25x to 4x, frame step, chapters, A-B loop, aspect ratio, screenshot, picture-in-picture, hardware decoding.

**Music:** deliberately different. Large album art like a record sleeve, queue, shuffle, repeat, gapless playback, ReplayGain, 10-band equaliser, synced lyrics from local `.lrc` files, mini player. Keeps playing while the user browses.

**Both:** media keys, system now-playing controls, drag and drop, "Open with", and VLC-like shortcuts (Space, arrows, F, M).

## 6. Design
The bar is "more beautiful than Plex": calm, editorial, artwork first.

- Serif headings (Fraunces), sans body (Inter), both bundled locally.
- Paper theme: subtle grain, warm off-white, ink text, thin rules, soft shadows.
- Motion 150 to 250 ms; respect reduced-motion.

| Theme | Background | Text | Accent |
|---|---|---|---|
| Paper (default) | #F4EFE6 | #26221C | #B4532A |
| Newsprint | #E9E7E1 | #1B1B1B | #A3262A |
| Sepia | #EADCC3 | #3B2F20 | #8A5A2B |
| Wire | #F7F8FA | #14181F | #2457A6 |
| Ink (dark) | #15171A | #E8E3D8 | #D98E5F |
| Midnight | #0D1020 | #E4E7F5 | #8C9EFF |
| Forest | #142019 | #E3EBDD | #A8C686 |

Themes are token files, so adding one needs no component changes. Offer "follow system" light and dark. Text contrast meets WCAG AA. Everything works by keyboard. Layout holds from 960x600 upward.

## 7. Phases and gates
**Phase 0, plan.** Write the implementation plan and folder structure. Set up git and `status.md`.

**Phase 1, UI preview.** Build every screen and both players as a clickable prototype with mock data, running natively with `cargo run --features mock`. All themes switchable. Provide screenshots of each screen in Paper and Ink.
**STOP. Ask for approval. Do not start Phase 2 until the user writes "UI approved".** Revise and ask again if changes are requested.

**Phase 2, playback proof.** Play a 4K HEVC MKV with subtitles inside the app on Windows and macOS, with controls drawn on top.

**Phase 3, build.** In order: database, folder picker and scanner, library screens, video player, music player, playlists and search, settings. Tests with each step.

**Phase 4, stress test.** See section 8. Fix failures and rerun.

**Phase 5, release build.** Windows `.msi` and `.exe`; macOS `.dmg` for Apple Silicon and Intel. Use GitHub Actions with Windows and macOS runners. All libraries are bundled; users must not need Homebrew. Without signing certificates, builds will trigger Gatekeeper and SmartScreen warnings: document this and ask before buying or using any certificate.

## 8. Stress test
Targets are measured on release builds. Report the hardware used.

| Test | Pass condition |
|---|---|
| Scan 50,000 generated files | Completes; UI stays responsive |
| Rescan with no changes | Under 60 s on SSD |
| Scroll a 10,000-item grid | No visible stutter; target 60 fps |
| Search that library | Under 200 ms |
| Cold start with that library | Under 3 s |
| Switch files 500 times | No crash; memory settles |
| Play video and music 4 hours each | No crash or audio drift |
| Seek rapidly 1,000 times | No hang |
| Corrupt, zero-byte, huge, Unicode and very long paths | Skipped or shown as errors, no crash |
| Unplug a drive during scan and playback | Clear message, data kept |
| Kill the app during a scan | Database intact on restart |
| Monitor network traffic | No telemetry; zero outbound requests when artwork downloads are off |

Save results to `docs/STRESS_REPORT.md`. If a test cannot be run on this machine, mark it "not run" with the reason. Never mark it passed.

## 9. Done means
- UI matches the approved preview
- All section 8 tests pass, or the user has accepted each exception
- Installers install and play media on a clean Windows and a clean macOS system (primary Mac target: macOS Tahoe)
- `README.md`, `THIRD_PARTY.md` and `status.md` are current
