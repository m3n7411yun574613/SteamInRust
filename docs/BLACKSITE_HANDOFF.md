# BLACKSITE — Session Handoff

**Updated:** 2026-12-29  
**Repository:** m3n7411yun574613/SteamInRust  
**Working branch:** `blacksite/experimental-client`  
**Pull request:** #1, targets the fork's `main`.

## Current state

- All new work remains isolated to `blacksite/experimental-client`; neither `main` nor upstream is modified.
- The current batch is based on `dbf0fd71804317b5c35801b9c155230e90bee37a`. Resolve the exact candidate SHA from the branch head before the next handoff.
- The default BLACKSITE palette was changed to a neutral graphite/charcoal dark theme. Windows screenshot comparison against the official Steam client remains outstanding.
- COMMS is no longer a static sample screen. It loads actual Steam group chats and channels, uses the existing group-history/send/read-acknowledgement commands, and joins/leaves actual Steam voice rooms through the existing client voice state machine.
- The COMMS voice view reads live call participants and their speaking/mute/deafen state, exposes global mute/deafen and per-person volume, and links to the existing microphone/device/PTT settings. It reuses the established Opus/audio engine; it does not spawn a second audio transport.
- The local participant's mute/deafen status and pre-join voice-settings access were corrected in this batch.
- Noise suppression is **not implemented yet**. A lightweight pure-Rust RNNoise option has been researched, but has not been added or benchmarked.
- Discord interoperability is **not implemented**. Repository instructions require policy, protocol and license review before connecting to Discord; do not bypass that gate or represent Steam group chat as Discord compatibility.
- The Windows CI run for the previous candidate (`dbf0fd7`, run #49) remained in `cargo build --workspace` when this batch superseded it. That run is not a pass. Check the newest workflow run for the current branch head before claiming build/test success.
- No Windows runtime screenshots, installer/portable artifacts, or fresh CPU/RAM measurements have been verified in this session.

## Product constraints

- Native Rust/egui desktop client; no Electron or embedded Chromium.
- Preserve Steam authentication, owned/installed library, game launch, downloads, Steamworks, cloud and supported compatibility paths.
- No anti-cheat bypass or deceptive compatibility claims.
- Development budget: 0 ₽; no paid APIs, subscriptions or services.
- Keep optional audio processing disabled by default until quality and CPU cost are measured.
- Do not claim low-idle CPU/RAM or startup targets without reproducible measurements on a known Windows machine.

## Next steps

1. Check the newest Windows and macOS CI jobs for the current branch head; fix concrete compiler/test/format failures.
2. Run focused COMMS tests plus `cargo fmt --all -- --check`, `cargo build --workspace` and `cargo test --workspace`.
3. Implement an optional noise-suppression stage in the existing microphone pipeline only after reviewing the crate API, writing tests and measuring per-call CPU cost.
4. Compare the neutral dark shell and COMMS layout with official Steam on Windows at common window sizes.
5. Audit authentication, Library, downloads, profile, friends and settings for real behavior and regression cases.
6. Establish startup, idle/active CPU, Private Bytes and Working Set baselines on the target Windows PC.
7. Verify Setup EXE and portable ZIP from a successful packaging workflow; keep release unpublished without owner approval.

## Verification discipline

Record the exact HEAD SHA, workflow run IDs, completed checks, artifact links and unresolved blockers after each major batch. Queued, cancelled, skipped or in-progress jobs are not passes.
