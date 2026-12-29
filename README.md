# Folio

A local-only media player and library for Windows and macOS, built in Rust with `egui`/`eframe` (`glow`), `libmpv`, and SQLite (`FTS5`).

## Features
- **Local-only & private:** Scans only the folders you add (recursively), once a day and on **Scan now**. Never modifies or deletes media files. Zero telemetry or analytics.
- **Editorial Paper design:** Default **Paper** theme plus **Newsprint**, **Sepia**, **Wire**, **Ink**, **Midnight**, **Forest**, and **Follow System** mode, using bundled **Fraunces** and **Inter** fonts.
- **Separate Video & Music Players:** Full-bleed video playback with minimal dark-scrim HUD controls, and a vinyl-sleeve music player with queue, shuffle/repeat, gapless, ReplayGain, 10-band EQ, and synced `.lrc` lyrics.
- **Keyless artwork:** Optionally fetches thumbnails from keyless public sources (TVmaze, Cover Art Archive, Wikimedia Commons) with local disk caching, falling back to embedded art, sidecars (`poster.jpg`, `cover.jpg`, `folder.jpg`), video frame grabs, or generated typographic covers.

## Install via Homebrew (macOS, Unsigned)

```zsh
brew tap <GITHUB_USER>/folio
brew install --cask --no-quarantine folio
```

The cask template is in [packaging/homebrew/Casks/folio.rb](packaging/homebrew/Casks/folio.rb).

## Running from Source

```zsh
# UI preview with mock data
cargo run --features mock

# Full app (requires libmpv installed)
cargo run
```

## Shortcuts
- `Cmd+B` / `Ctrl+B`: Toggle sidebar
- `Space`: Play / Pause
- `Left` / `Right`: Seek -10s / +10s
- `F`: Fullscreen
- `M`: Mute / Unmute
- `Esc`: Exit player or close detail view

## Unsigned Installer Notice (Gatekeeper & SmartScreen)
Release builds produced without Apple Developer ID or Windows Authenticode signing certificates will trigger **macOS Gatekeeper** ("unidentified developer") or **Windows SmartScreen** warnings on first launch. Signing is intentionally omitted until a certificate is configured.

## Third-Party Licenses
See [THIRD_PARTY.md](THIRD_PARTY.md).
