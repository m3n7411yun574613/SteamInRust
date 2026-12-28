# BLACKSITE — Session Handoff

**Updated:** 2026-12-28
**Repository:** m3n7411yun574613/SteamInRust
**Branch:** blacksite/experimental-client
**Base:** `main` — do not modify directly.

## Current state

- HEAD before this handoff update: cd690cdd4bd3c5e6bf7a1577ee48796a15b7632c.
- PR #1 is open and targets the fork's `main`.
- The current code batch expands the `>` command palette with local aliases and direct Workshop, Broadcast, and Plugins navigation. Focused command-matching tests were added.
- The CI run for the preceding code commit was cancelled after a follow-up icon correction superseded it. The current HEAD has not yet been validated by a completed workflow.
- No local checkout, compiler, Windows runtime, or performance profiler is available in this session. Do not claim a build, UI test, or performance result.

## Product constraints

- Native Rust desktop client; no Electron/Chromium.
- Preserve existing Steam features, compatibility, internal executable/DLL names, and the existing install directory where required for upgrade safety.
- COMMS / Discord remains research-only pending policy, protocol, and license review.
- Treat Zero Idle and low-memory goals as targets until measured on a known machine.

## Next work

1. Validate the latest head in CI and fix only concrete failures from job logs.
2. Continue with the next cohesive functional slice in Library and Downloads, not more cosmetic renames.
3. Add focused regression tests alongside behavior changes.
4. Verify Windows installer and portable ZIP artifacts from a successful package job.
5. Record real idle/active CPU and memory measurements.

## Verification discipline

Record the exact HEAD SHA, workflow run IDs, completed checks, artifact links, and unresolved blockers after each major batch. Queued, cancelled, or in-progress jobs are not passes.