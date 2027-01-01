# BLACKSITE — Session Handoff

**Updated:** 2027-01-01  
**Repository:** m3n7411yun574613/SteamInRust  
**Working branch:** `blacksite/experimental-client`  
**Pull request:** #1, targets the fork's `main`.

## Current state

- All new work remains isolated to `blacksite/experimental-client`; neither `main` nor upstream is modified.
- `OwnedSteamProcess` retains the original Steam `Child` immediately after spawn. Startup/`-applaunch`/game-start errors transfer owned Steam to the identity-checked idle watcher; a sign-in timeout detaches the process instead, leaving Steam open for manual login and a later retry. Existing player-owned Steam sessions remain external. This change is awaiting CI and Windows runtime verification.
- The latest source batch includes the PICS Clippy fix and Steam WebHelper PID-reuse hardening. The root Steam process is identified through the original `Child` handle returned by `Command::spawn`. The delayed-shutdown watcher also retains that `Child` and stops if the original process exits or the active PID changes. Nested WebHelpers are scheduled deepest-first. Steam ownership now transfers to BLACKSITE when it restarts an already-running unsigned session for a remembered account; the restart fails closed if the old process does not exit within 60 seconds.
- The default BLACKSITE palette was changed to a neutral graphite/charcoal dark theme. Windows screenshot comparison against the official Steam client remains outstanding.
- COMMS is no longer a static sample screen. It loads actual Steam group chats and channels, uses the existing group-history/send/read-acknowledgement commands, and joins/leaves actual Steam voice rooms through the existing client voice state machine.
- The COMMS voice view reads live call participants and their speaking/mute/deafen state, exposes global mute/deafen and per-person volume, and links to the existing microphone/device/PTT settings. It reuses the established Opus/audio engine; it does not spawn a second audio transport.
- The local participant's mute/deafen status and pre-join voice-settings access were corrected in this batch.
- Noise suppression is **not implemented yet**. A lightweight pure-Rust RNNoise option has been researched, but has not been added or benchmarked.
- Discord interoperability is **not implemented**. Repository instructions require policy, protocol and license review before connecting to Discord; do not bypass that gate or represent Steam group chat as Discord compatibility.
- CI run #100 on `8735fb5` passed `cargo check --workspace` but failed `cargo clippy --workspace --all-targets` on `clippy::never_loop` in `crates/client/src/pics.rs:234`; that issue is fixed. Run #107 found the nested-WebHelper ordering regression and stale UI theme assertions; fixes are in `1f66eca` and `d07219f`. Run #111 passed check, Clippy and build on Windows/macOS but failed the same stale `CardStyle::Header` assertion on both platforms; this assertion has been removed because the theme owns its card style and the full theme round-trip test already checks it. CI for this latest test adjustment is pending.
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
2. Verify the new PID-reuse regression tests and exercise WebHelper trimming on a real Windows Steam/CS2 session.
3. Run focused COMMS tests plus `cargo fmt --all -- --check`, `cargo build --workspace` and `cargo test --workspace`.
4. Implement an optional noise-suppression stage in the existing microphone pipeline only after reviewing the crate API, writing tests and measuring per-call CPU cost.
5. Compare the neutral dark shell and COMMS layout with official Steam on Windows at common window sizes.
6. Audit authentication, Library, downloads, profile, friends and settings for real behavior and regression cases.
7. Establish startup, idle/active CPU, Private Bytes and Working Set baselines on the target Windows PC.
8. Verify Setup EXE and portable ZIP from a successful packaging workflow; keep release unpublished without owner approval.

## Verification discipline

Record the exact HEAD SHA, workflow run IDs, completed checks, artifact links and unresolved blockers after each major batch. Queued, cancelled, skipped or in-progress jobs are not passes.
