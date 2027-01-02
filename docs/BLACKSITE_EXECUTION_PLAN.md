# BLACKSITE — Execution Plan

**Prepared:** 2026-12-28  
**Repository:** `m3n7411yun574613/SteamInRust`  
**Branch:** `blacksite/experimental-client`  
**Starting HEAD:** `94d85b43b0410783fc45384c6f2665e97da23bc4`

This is an execution backlog, not a claim that the listed work is complete. Re-audit source and runtime before changing statuses.

## Актуальный CI-блокер (30 декабря 2026)

- Run #100 (8735fb5): cargo check --workspace прошёл; cargo clippy --workspace --all-targets обнаружил clippy::never_loop в crates/client/src/pics.rs:234.
- Исправление зафиксировано в b5a5aa64b7e893454d9564f5f0fd832d73cb8f5b: поиск первого app по AppID выполняется через .find(), пустой ответ пропускается.
- Windows build/tests/package и macOS проверки после ошибки не запускались либо были отменены. Следующий exit gate — полный CI на новом HEAD.


## Phase 0 — Environment and baseline

- [ ] Clone the feature branch into a dedicated local folder.
- [ ] Verify clean working tree, branch, and starting SHA.
- [ ] Install the exact Windows GNU toolchain and MSYS2 packages specified in `rust-toolchain.toml` and `.github/workflows/ci.yml`.
- [ ] Run format, workspace check/build, workspace tests, and package command; capture full logs.
- [ ] Record existing failures separately from regressions.
- [ ] Produce a baseline screenshot set and performance measurements on the target PC.

**Exit gate:** clean reproducible local baseline, or a written list of pre-existing blockers.

## Phase 1 — Architecture and feature audit

- [ ] Compare every item in `docs/BLACKSITE_MASTER_PLAN.md` and `docs/blacksite-design-system.md` against actual source and runtime.
- [ ] Inventory current pages, navigation, global search, keyboard shortcuts, persistence, Steam client commands/events, and feature flags.
- [ ] Mark each feature: complete / partial / missing / broken / blocked by external policy.
- [ ] Map dependencies and shared files before parallel implementation.
- [ ] Create prioritized acceptance criteria for all remaining work.

**Exit gate:** evidence-backed feature matrix with no assumed completion.

## Phase 2 — Core shell and Command Center

- [ ] Verify global search, command palette, keyboard navigation, focus handling, command execution, and empty/no-match states.
- [ ] Ensure commands navigate to real pages and pass supported page arguments.
- [ ] Check accessibility, localization, responsive layout, and shortcut conflicts.
- [ ] Add regression tests for command matching and navigation.

**Exit gate:** every visible command performs the advertised action.

## Phase 3 — Library and Game Details

- [ ] Audit owned-vs-installed game data and preserve the distinction.
- [ ] Verify search, filters, sorting, collections, recent/installed states, and view switching.
- [ ] Verify game detail navigation, launch/install/update actions, artwork loading and cache behavior.
- [ ] Cover empty, loading, offline, unavailable metadata, and error states.
- [ ] Add focused model/UI tests.

**Exit gate:** library workflows operate against real Steam/local state, not demo-only assumptions.

## Phase 4 — Downloads

- [ ] Verify active, paused, queued, update-required, completed, and failed states.
- [ ] Verify pause/resume, reorder, clear/restore, bandwidth limits, schedules, region selection, and while-playing behavior.
- [ ] Check state persistence and synchronization with the Steam client engine.
- [ ] Verify graph sampling is bounded and stops when the page is inactive.
- [ ] Add tests for state transitions and settings synchronization.

**Exit gate:** all displayed controls perform real engine actions and recover from disconnects.

## Phase 5 — Steam compatibility and integration

- [ ] Audit Steam authentication, protocol handling, library discovery, launch behavior, and steamclient DLL paths.
- [ ] Test 32-bit and 64-bit game compatibility paths where supported.
- [ ] Test with official Steam installed/running and with Steam stopped.
- [ ] Preserve VAC/EAC/BattlEye launch through supported official paths; no bypasses.
- [ ] Document unsupported cases clearly.

**Exit gate:** compatibility matrix backed by actual tests.

## Phase 6 — Performance, lifecycle, and reliability

- [ ] Measure idle/active CPU, private bytes, working set, startup, process count, and frame responsiveness.
- [ ] Audit timers, polling, background tasks, image/network caches, and shutdown behavior.
- [ ] Bound memory use and verify cache eviction under realistic library sizes.
- [ ] Test network loss, Steam restart, invalid paths, failed downloads, and corrupted persisted settings.
- [ ] Fix critical/high-severity issues.

**Exit gate:** measurements, repeatable methodology, and no known critical/high defects.

## Phase 7 — Windows packaging and release candidate

- [ ] Run `cargo xtask package` on Windows with the pinned GNU toolchain.
- [ ] Generate Setup EXE, portable ZIP, and SHA-256 files.
- [ ] Install into a clean Windows user profile and test upgrade over the previous BLACKSITE/SteamInRust install without losing user data.
- [ ] Verify uninstall behavior and preservation/removal rules.
- [ ] Scan package contents for missing files, debug artifacts, secrets, and stale branding.
- [ ] Attach artifacts to a draft release or PR; do not publish without owner approval.

**Exit gate:** verified install, launch, upgrade, uninstall, and portable workflows.

## Phase 8 — Final QA and handoff

- [ ] Run the full CI matrix on the final candidate SHA.
- [ ] Review every open issue and known limitation.
- [ ] Update master plan, architecture, decisions, performance, changelog, and handoff docs.
- [ ] Provide exact SHA, workflow links, artifact links, test results, benchmark results, and remaining limitations.

**Definition of done:** installable, tested, Steam-compatible Windows client with reproducible builds and evidence-backed performance results.

## Operating cadence

- Use one integrator as the source of truth.
- Parallelize independent audits or modules using separate worktrees.
- Integrate in cohesive batches; avoid micro-commits that cancel CI repeatedly.
- Keep a durable task ledger so a context reset does not lose decisions.
- Spend model usage on source understanding, implementation, debugging, and verification—not repeatedly re-reading the whole repository or generating redundant plans.
