# BLACKSITE — Session Handoff

**Updated:** 2026-12-28  
**Repository:** `m3n7411yun574613/SteamInRust`  
**Active branch:** `blacksite/experimental-client`  
**Base branch:** `main` (do not modify directly)

## Current verified state

- Branch HEAD before this batch: `d27fa029a5808cc04e956320b3f60961119cfcda`.
- PR #1 remains open; base is `main`; all work stays on the active feature branch.
- Latest CI run observed: `52340595134` for `d27fa029a5808cc04e956320b3f60961119cfcda`. PR-title check passed; Windows test job was in progress; macOS job queued. No successful build/test/package is claimed.
- No local checkout, compiler, Windows runtime, or performance profiler is available in this session. Runtime behavior and memory claims remain unverified.

## Product direction and constraints

- Native Rust desktop client; no Electron/Chromium.
- Preserve Steam compatibility and existing features. Keep internal executable/DLL names and the existing Windows install directory where required for upgrade compatibility.
- BLACKSITE visual identity is in progress; branding edits are not a substitute for core product functionality.
- COMMS / Discord remains research-only pending ToS, protocol, and license review.
- Performance targets must be measured on a known machine; historical `docs/benchmarks.md` data is not a BLACKSITE branch baseline.

## Implemented / present on this branch

- BLACKSITE theme and brand assets, shell lockup, Operations diagnostics page, library behavior improvements, PICS parser fixes, Windows package workflow, and project design/architecture documents.
- Command palette is opened through the existing global search and `>` prefix; Ctrl+K focuses search. It currently navigates locally and performs no network lookup.
- New feature specifications in `docs/blacksite-design-system.md` are not automatically implemented features.

## Next execution order

1. Finish CI validation and fix concrete compiler/test failures from logs, not guesses.
2. Ship focused functional slices in batches: Command Center, Library, Downloads.
3. Add focused regression tests with each behavior change.
4. Verify Windows installer/portable artifacts from a successful workflow.
5. Establish actual idle/active CPU and memory measurements before claiming Zero Idle or low-memory results.

## Verification rule

Record exact HEAD SHA, workflow run IDs, completed checks, artifact links, and unresolved blockers after each major batch. Never mark queued/in-progress as passed.
