# Agent rules

## Before every task
1. Read `status.md`, then the relevant part of `BUILD_SPEC.md`.
2. Continue from "Next action". Do not redo finished work.

## Status updates
Update `status.md` when you start a task, finish a task, hit a blocker, make a decision, run tests or build. It must be true at the moment you stop. Add to the log; do not erase history.

## Approval gates
- No backend or playback work until the user writes "UI approved". Silence or "looks nice" is not approval: ask.
- Ask before changing the stack, cutting a feature, choosing a license, spending money, signing or publishing.

## Engineering
- Small commits, one topic each.
- No `unwrap()` or `expect()` on user data or file access.
- Long work runs off the UI thread.
- Database changes go through migrations.
- Before calling a task done: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, a build with the `mock` feature.
- Pin dependency versions. Record licenses in `THIRD_PARTY.md`.

## Safety
- Read media files only. Never modify or delete them.
- Scan only folders the user added.
- No telemetry or analytics in the app. Network requests are only allowed for optional, toggleable keyless artwork fetching (TVmaze, Wikimedia Commons, Cover Art Archive, CC0/permitted publisher art) with attribution and rate limits; zero outbound requests when artwork downloads are turned off.
- Test with generated or sample media, not the user's personal library, unless asked.

## Honesty
Report only what you ran. If something was not tested on Windows or macOS, say so in `status.md`.
