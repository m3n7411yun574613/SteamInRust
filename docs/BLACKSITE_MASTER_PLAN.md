# BLACKSITE — Master Plan

**Project:** BLACKSITE  
**Status:** active development / experimental fork  
**Last audited:** 2026-12-29  
**Working branch:** `blacksite/experimental-client`

## Product objective

Build BLACKSITE as a native Rust desktop client that follows the official Steam desktop client's layout and interaction patterns, with a coherent neutral graphite/charcoal dark theme, preserved Steam functionality, low idle activity and fast startup.

## Non-negotiable boundaries

- All implementation work goes to `blacksite/experimental-client`.
- Never modify the fork's `main` or upstream `madonchik123/SteamInRust` without explicit authorization.
- Preserve Steam authentication, ownership, library, downloads, game launch, Steamworks, cloud and other existing paths.
- No Electron, embedded Chromium, separate Discord process, anti-cheat bypass or deceptive compatibility claims.
- Measure before performance changes. Keep measurements reproducible and label estimates.
- Do not call a build or feature verified until the corresponding check has actually passed.
- Development budget: 0 ₽. No paid APIs, subscriptions or paid services.

## Current repository baseline

- Fork: `m3n7411yun574613/SteamInRust`
- Upstream: `madonchik123/SteamInRust`
- Branch: `blacksite/experimental-client`
- Audited predecessor head for this implementation batch: `dbf0fd71804317b5c35801b9c155230e90bee37a`
- Draft PR: #1, open, base `main`.
- Workspace: Rust 2024, minimum Rust 1.85; desktop app uses eframe/egui 0.37.
- Declared repository license: GPL-3.0; check exact licenses before reusing third-party code.

## Phase roadmap

| Phase | Scope | Status |
|---|---|---|
| 01 | Repository, architecture, CI and unfinished-work audit | Remote audit completed; current candidate CI pending |
| 02 | Steam-like dark theme and client layout | Neutral graphite palette committed; Windows visual comparison pending |
| 03 | Core shell, navigation, keyboard behavior and state restoration | Existing shell retained; review and regression tests pending |
| 04 | Library and game details | Existing implementation retained; behavior audit, visual comparison and regression tests pending |
| 05 | Downloads | Existing implementation retained; behavior audit and regression tests pending |
| 06 | Zero Idle and memory management | Existing texture cache / Operations diagnostics; fresh baseline and profiling pending |
| 07 | Startup | Startup path identified; profiling pending |
| 08 | Steam compatibility | Existing compatibility implementation; matrix validation pending |
| 09 | COMMS | Live Steam group/text/voice integration committed; Windows CI/runtime validation pending. Optional RNNoise and Discord interoperability are not implemented |
| 10 | Reliability | Audit and failure-path tests pending |
| 11 | Windows packaging | CI packaging job exists; latest artifacts not yet verified |
| 12 | Final audit | Not started |

## COMMS implementation boundary

- COMMS uses real Steam group chats, actual text/voice channel metadata, group history and message commands.
- Voice join/leave, participants, mute/deafen, per-person volume and PTT/device settings reuse the existing Steam client voice state machine and Opus engine.
- It does not claim interoperability with Discord. The repository's policy/protocol/license review requirement remains in force before any Discord connection work.
- Noise suppression is a separate pending task. The researched RNNoise option must remain optional/off by default until correctness and CPU cost are tested.

## Execution order and acceptance

1. Validate the latest branch head in Windows and macOS CI; run formatting, workspace build and tests.
2. Compare header, footer, Store, Library, Downloads, Profile, Settings and COMMS against the official Steam desktop client.
3. Correct layout and interaction mismatches without removing existing functionality.
4. Establish repeatable Windows release-build baselines for startup, Private Bytes, Working Set and idle CPU.
5. Audit authentication, library and downloads against existing Steam behavior; test large libraries and failure states.
6. Add optional RNNoise to the existing audio path only after TDD and CPU/quality measurements.
7. Complete Windows installer/portable packaging and reliability tests.

## Measurement rules

- Record OS, CPU, RAM, GPU, app version, commit SHA, build profile, launch flags, account/network conditions and sample count.
- Use medians and ranges; distinguish Private Bytes from Working Set.
- Separate cold and warm startup; distinguish first window from library fully loaded.
- Do not compare numbers from different machines or app versions as if they were controlled.
- Keep estimates separate from OS/driver measurements.

## Exit criteria

A Steam-like appearance is not enough to call BLACKSITE a Steam replacement. Core workflows must be tested on Windows: sign-in, owned/installed library, game launch, download controls, Steamworks path, cloud where supported, recovery after network loss, settings persistence, clean shutdown, installer and portable deployment. Unsupported cases must be disclosed.
