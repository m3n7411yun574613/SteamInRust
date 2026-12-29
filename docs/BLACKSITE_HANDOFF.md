# BLACKSITE — Session Handoff

**Updated:** 2026-12-29  
**Repository:** m3n7411yun574613/SteamInRust  
**Branch:** blacksite/experimental-client  
**Base:** `main` — do not modify directly.

## Current state

- Previous implementation head: `b5ae8f981040360bd7a4ccb606802fcb746e7188`.
- Steam Dark + COMMS prototype implementation commit: `ddef1e3b8a236d08636227352ea98dd95bf3e622`.
- PR #1 remains open and targets the fork's `main`.
- The default BLACKSITE theme now inherits the official-client layout and component styling, with a dark Steam-like blue/charcoal palette.
- COMMS is registered as a main navigation section. Its first screen includes voice-space navigation, a room view, member panel and disabled voice controls.
- COMMS is UI-only: no Discord connection, microphone capture or voice transport is implemented.
- GitHub Actions CI run #41 (`52490705288`) for the implementation commit was queued when last checked; it is not a pass.
- No Windows build or runtime UI validation has been run in this session. Do not claim compilation or packaging success until CI completes.

## Product constraints

- Native Rust desktop client; no Electron/Chromium.
- Preserve existing Steam features, authentication, game launch, compatibility, internal executable/DLL names and install directory where required.
- COMMS remains a UI prototype until Discord policy, protocol and license review are complete.
- No anti-cheat bypass or deceptive compatibility claims.
- Development budget: 0 ₽; no paid APIs, subscriptions or services.
- Zero-idle and low-memory goals remain targets until measured on a known machine.

## Next steps

1. Check Windows CI for the latest branch head and fix concrete compiler/test failures.
2. Inspect Steam Dark layout in the actual Windows app at common window sizes.
3. Adjust visible mismatches against the official Steam client.
4. Keep COMMS voice transport disabled until the integration review is complete.
5. Verify Setup EXE and portable ZIP from a successful package workflow.

## Verification discipline

Record the exact HEAD SHA, workflow run IDs, completed checks, artifact links and unresolved blockers after each major batch. Queued, cancelled or in-progress jobs are not passes.
