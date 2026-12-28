# BLACKSITE — Session Handoff

**Updated:** 2026-12-28  
**Branch:** `blacksite/experimental-client`  
**Repository:** `m3n7411yun574613/SteamInRust`

## Last verified repository state

- Branch HEAD before the branding cleanup: `55b56f762d3bc8de6539bc7d2c33cdedac92169c`
- Commit: `ci: remove duplicate BLACKSITE packaging workflow`
- Parent: `677bd958dfdaa0950d7de71cf353834a7cd2ee28`
- Fork `main`: `8041f626e56a0af322cc5914b0d2ca4bbaaad751` at audit time.
- Branch comparison: 37 ahead / 0 behind.
- PR #1: open, draft, base `main`, head `blacksite/experimental-client`.
- Upstream was not modified.

## Current CI state (audit snapshot)

- Run #33 (`52340265120`) targets `55b56f7`. PR-title validation passed; Windows workspace build and macOS checks were still running at the last check. No build/test success is claimed yet.
- The Windows executable embeds the custom BLACKSITE `.ico`; the window and installer render the BLACKSITE SVG mark. The packaging script emits `BLACKSITE-Setup-*` and `BLACKSITE-*-portable.zip`; macOS bundle and DMG names are BLACKSITE. Internal executable/DLL names and the existing Windows install directory remain SteamInRust-compatible for upgrade safety.

- Run #30 (`52337688248`) for `392edd2` ended cancelled. Its `pr-title` job failed because the PR title at run time was `design: ...`, a type not allowed by the workflow. The PR title is now `ui: BLACKSITE Division 09 monochrome client direction`; this is a title-policy failure, not a Rust compiler failure. Windows build was cancelled before `cargo build --workspace` ran. Do not treat this run as validation.

- Latest CI run: #27, run ID `52328114407`, HEAD `e344f96e26f85574f84b526de27935c2f3a1c542`, queued.
- Its jobs `pr-title`, `test`, `test-macos` were queued; no pass/fail result existed at audit time.
- Latest listed Windows package run: #25, run ID `52328104314`, HEAD `677bd958dfdaa0950d7de71cf353834a7cd2ee28`, queued at audit time. It does not validate the current HEAD.
- The package run had no artifacts at the time checked.
- Older duplicate CI/package runs were visible in the run list; concurrency was added to CI and the separate `.github/workflows/blacksite-package.yml` was deleted in commit `e344f96`. Verify that only the intended latest runs remain active; do not assume queued means running or successful.

## Work already present

- BLACKSITE theme package: `crates/ui/themes/blacksite/theme.toml` (530 lines).
- BLACKSITE assets: `mark.svg`, `preview.svg`.
- Design brief: `docs/blacksite-design-system.md`.
- Shell changes: `apps/desktop/src/shell.rs` and related shell modules.
- Library changes: `apps/desktop/src/builtin/library.rs`, `crates/client/src/pics.rs`.
- Operations page: `apps/desktop/src/builtin/operations.rs`.
- Texture cache changes: `apps/desktop/src/texture_cache.rs`.
- Theme registry: `crates/ui/src/theme.rs`, `crates/ui/src/themes.rs`.
- Beta/demo and library asset-path regression fixes are part of earlier branch work; inspect tests before touching them.

## Known constraints / open questions

- No local checkout, compiler invocation or UI runtime was available during this remote repository audit. No local `cargo build`, `cargo test`, Windows UI run or memory profiling is claimed.
- Existing `docs/benchmarks.md` reports measurements for SteamInRust 0.21.0, not this 0.28.1 branch HEAD. Treat them as historical reference only.
- The separate BLACKSITE package workflow was removed because packaging is already a job in `.github/workflows/ci.yml`; current CI workflow has `preview` packaging after `test`.
- Package artifact names and contents must be checked from the successful run's artifacts; do not assume an installer or ZIP exists.
- Discord integration is research-only. The main app must not be modified for an unverified third-party client implementation.

## Next actions (in order)

1. Fix any compiler/test failures from run #33, then verify the Windows package artifact against the resulting head.
2. Audit remaining user-visible SteamInRust branding while retaining internal compatibility names.
3. Continue the next product feature slice: make Command Center commands actionable, then add focused tests.

3. Review the current theme and shell diff for regression risks; add focused tests before broad refactors.
4. Establish a Windows release-build performance baseline on a known machine.
5. Continue the library and downloads audit; record each workflow as verified, partial, unverified or blocked.

## Session completion rule

At the end of every major stage, update this handoff with the new HEAD SHA, CI run IDs and conclusions, tests actually executed, remaining blockers and the next concrete action. Never replace the audit snapshot with unverified claims.
