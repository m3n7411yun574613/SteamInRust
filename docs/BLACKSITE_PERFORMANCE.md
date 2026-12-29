# BLACKSITE — Performance Ledger

**Updated:** 2026-12-30  
**Current branch HEAD at audit:** `38943c08a4cbbb8843f6be017709310ed42bcd98`

## Measurement status

**Current branch baseline: NOT MEASURED.**

No fresh performance run was executed during the remote GitHub audit. No local Windows process, release executable or profiler was available. Therefore this document does not claim a current BLACKSITE RAM, CPU or startup result.

## Historical reference only

`docs/benchmarks.md` contains a release-build comparison for SteamInRust 0.21.0 dated 2026-12-19, using `--demo --page=library --no-local` on a separate Windows 11 PC (Ryzen 5 5600, 16 GB RAM, RTX 3060). It reports a median of three runs:

| Metric | Historical 0.21.0 result | Scope |
|---|---:|---|
| Private Bytes while idle | 103.7 MB | Demo/no-local |
| Working Set while idle | 177.9 MB | Demo/no-local |
| Idle CPU | 0.31% of one core | Demo/no-local |
| First window, cold / warm | 0.59 s / 0.08 s | Demo/no-local |
| Process count | 1 | Demo/no-local |

These figures are not a baseline for the 0.28.1 branch and must not be presented as current BLACKSITE performance. The same document's older 0.10.0 Steam comparison uses different conditions and is also historical.

## Existing mechanisms observed in source

- Operations samples Private Bytes, Working Set and texture-cache statistics only while its page is visible, at most once per second.
- Texture cache uses a 160 MiB estimated RGBA budget, 30 seconds of active-use retention and protects recently drawn textures.
- Image byte cache limits parallel requests and has retry/expiry behavior.
- These are implementation facts, not proof that the full app is leak-free or zero-idle.

## Required fresh baseline protocol

Record all of the following with each run:

- Machine: CPU, physical RAM, GPU, storage.
- OS build, display scale/resolution and power mode.
- Exact branch commit SHA, app version, release/debug profile and executable hash.
- Launch flags, account state, network condition and library size.
- Three or more runs; report median and range.
- Private Bytes and Working Set separately; process count and per-process CPU time.
- Cold and warm start to first window, main window and settled library.
- Idle sampling after the UI settles; record the sample duration and background activity.

### Required scenarios

1. Fresh launch to sign-in/window.
2. Demo library with no local data.
3. Signed-in library with a representative account.
4. Open and close Store, game details, Downloads, Friends and Operations.
5. Switch pages repeatedly, then return to idle.
6. Leave the client idle for at least 10 minutes.
7. Scroll a large library and image-heavy Store pages.
8. Launch and close several games; return to the client.
9. Repeat navigation and idle sampling to detect retained-memory growth.
10. Clean shutdown and relaunch.

## Optimization policy

- Profile first; identify CPU samples, allocation sites and cache retention.
- Change one logical subsystem at a time.
- Re-run the same scenarios and compare the same metrics.
- Keep a result only when the improvement is reproducible and no correctness regression appears.
- Do not force OS working-set trimming as a substitute for reducing allocations.
- Never add a background monitor solely to make Operations look live.


## CS2 headless Steam target (experimental)

The Windows-only CS2 path now records an aggregate snapshot after BLACKSITE-launched Steam reports AppID 730 as running. It requests termination of `steamwebhelper.exe` processes descended from that exact Steam PID, then logs:
- private working set (primary physical-RAM target metric),
- summed working set (resident-memory reference; shared pages can be double-counted),
- remaining WebHelper processes,
- any processes whose counters could not be queried.

The snapshot includes BLACKSITE and the allowlisted Steam runtime processes, excludes CS2, and cannot guarantee a complete sum when Windows denies access to a helper/service process. An already-running Steam session is not modified. The operation can be skipped for rollback by setting `BLACKSITE_KEEP_STEAMWEBHELPER=1`.

**150 MiB is not yet achieved or verified.** The check is runtime diagnostics, not a CI assertion. A real release-build measurement with signed-in Steam and CS2 is required before claiming the budget is met.


The CS2 report now prefers Windows `PROCESS_MEMORY_COUNTERS_EX2::PrivateWorkingSetSize` as the physical-RAM target, with ordinary Working Set and Private Commit logged separately. If EX2 is unavailable on the OS, the private-working-set metric is explicitly marked unavailable; it is not inferred from Private Bytes.


The game-side D3D11/D3D12 overlay hook startup is disabled in the Steam client DLL. The desktop overlay UI is disabled in the first-release flow, including its Big Picture toggle; screenshot controls and screenshot IPC remain. The overlay module and some lifecycle state are still compiled, so this is a UI/runtime disablement rather than a complete source/dependency deletion.
