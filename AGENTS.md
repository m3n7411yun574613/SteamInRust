# BLACKSITE — Agent Operating Instructions

These instructions apply to every coding agent working in this repository.

## Mission

Finish BLACKSITE as a reliable, installable native Windows desktop client based on the existing Rust/SteamInRust codebase. Deliver working behavior, not mockups, renamed labels, or documentation-only claims.

## Repository safety

- Work only in `m3n7411yun574613/SteamInRust`, branch `blacksite/experimental-client`.
- Never commit, push, merge, rebase, or force-update `main` or the upstream repository unless the owner explicitly authorizes it.
- Before editing, verify repository, branch, HEAD, and clean/dirty status.
- Preserve user changes. Never use destructive cleanup commands or reset/checkout over uncommitted work.
- Keep internal SteamInRust executable, DLL, protocol, and install-directory names wherever changing them could break upgrades or Steam compatibility.
- Do not publish a release or merge the PR without explicit owner approval.

## Product constraints

- Native Rust desktop application. Do not introduce Electron, Chromium, or a webview runtime.
- Preserve existing Steam functionality and compatibility unless a concrete defect requires a change.
- No anti-cheat bypass, Steam credential exfiltration, or unsupported protocol impersonation.
- COMMS / Discord is research-only until Discord terms, protocol, third-party library licenses, and technical feasibility are reviewed and documented.
- Treat design documents as specifications, not evidence that a feature exists.
- Do not invent benchmark results. Measure on a named machine and record methodology.

## Required workflow

1. Inspect the relevant implementation and tests before planning a change.
2. Identify existing functionality and reuse it; do not build a parallel implementation.
3. Write a short acceptance checklist before a substantial feature.
4. Implement one cohesive vertical slice at a time. Avoid unrelated refactors and cosmetic-only batches.
5. Add or update focused regression tests.
6. Run formatting, checks, tests, and packaging that are relevant to the change.
7. Inspect the final diff for unrelated edits, broken localization, missing assets, dead code, and accidental compatibility changes.
8. Commit logical batches with conventional commit messages.
9. Update `docs/BLACKSITE_HANDOFF.md`, `docs/BLACKSITE_CHANGELOG.md`, and the execution plan with actual state, exact SHA, checks, and blockers.

## Windows build environment

The repository currently pins `stable-x86_64-pc-windows-gnu` in `rust-toolchain.toml`. CI uses MSYS2 MINGW64 with:

- `mingw-w64-x86_64-gcc`
- `mingw-w64-x86_64-binutils`
- `mingw-w64-x86_64-cmake`
- `mingw-w64-x86_64-ninja`

CI sets `CMAKE_GENERATOR=Ninja` and runs `cargo build --workspace`, `cargo test --workspace`, then `cargo xtask package` for packaging. Match this toolchain unless a deliberate, tested migration is approved. Do not casually switch GNU to MSVC.

## Validation

Run, as applicable:

- `cargo fmt --all -- --check`
- `cargo check --workspace`
- `cargo build --workspace`
- `cargo test --workspace`
- `cargo clippy --workspace --all-targets -- -D warnings` (fix real findings; document justified existing exceptions rather than blanket-disabling lints)
- `cargo xtask package`

A command that was queued, cancelled, skipped, or never started is not a pass. Report exact commands and outcomes. If a command fails, inspect the complete relevant log, fix root causes, and rerun.

For a 16 GB Windows development PC, prefer sequential or low-parallelism builds (for example `CARGO_BUILD_JOBS=3`) if memory pressure occurs. Keep Cargo's target cache between runs.

## Performance and reliability

- Measure idle and active CPU, private bytes/working set, startup time, process count, and UI responsiveness on the actual target machine.
- Separate cold-start and warm-start measurements.
- Profile representative screens: startup, Library, game details, Downloads, Command Center, Operations.
- No polling or background workers without a documented need, lifecycle, interval, and idle behavior.
- Keep caches bounded and document eviction behavior.
- Test startup without Steam running, signed-in Steam, offline/disconnected conditions, missing library paths, and recovery from failed requests.

## UI and product completion

- Maintain BLACKSITE's original visual system consistently.
- Prioritize behavior and completeness over repeated branding changes.
- Ensure navigation, search, keyboard shortcuts, loading/empty/error states, resizing, localization, and persistence work.
- Verify with screenshots and real Windows runtime where possible; source inspection alone is not visual QA.

## Security and credentials

- Never commit tokens, passwords, cookies, personal Steam credentials, or private keys.
- Use Git Credential Manager / `gh auth login`; never paste credentials into prompts or source files.
- Keep secrets out of logs and test fixtures.
- Do not run the application elevated unless a specific operation requires it.

## Parallel agents

- Parallelize independent research or isolated modules only.
- Assign explicit file ownership to each agent/worktree.
- Never let agents concurrently edit the same file or shared project configuration.
- One integrator owns cross-module changes, merges worktrees, resolves conflicts, runs the full validation matrix, and updates handoff documents.

## Definition of done

BLACKSITE is not complete until:
- The Windows application builds from a clean checkout.
- The full workspace test suite passes, or every exception is explicitly documented.
- Setup EXE and portable ZIP are generated and install/run successfully on Windows.
- Existing Steam sign-in, library discovery, downloads, game launch, and required Steam client compatibility paths are tested.
- No critical/high-severity known defects remain open.
- Performance is measured and documented without borrowing historical upstream numbers.
- The handoff states exact commit, artifacts, tests, known limitations, and next owner actions.
