# BLACKSITE — Master Plan

**Project:** Division 09  
**Status:** active development / experimental fork  
**Last audited:** 2026-12-28  
**Working branch:** `blacksite/experimental-client`

## Product objective

Turn SteamInRust into BLACKSITE: a native Rust desktop game client with an original industrial-minimal interface, low idle activity, fast startup and broad Steam compatibility. Preserve existing functionality unless an audit demonstrates that a change is safe and necessary.

## Non-negotiable boundaries

- All implementation work goes to `blacksite/experimental-client`.
- Never modify the fork's `main` or upstream `madonchik123/SteamInRust` without explicit authorization.
- Preserve Steam authentication, ownership, library, downloads, game launch, Steamworks, cloud and other existing paths.
- No Electron, embedded Chromium, separate Discord process, anti-cheat bypass or deceptive compatibility claims.
- Measure before performance changes. Keep measurements reproducible and label estimates.
- Do not call a build or feature verified until the corresponding check has actually passed.

## Current repository baseline

- Fork: `m3n7411yun574613/SteamInRust`
- Upstream: `madonchik123/SteamInRust`
- Branch: `blacksite/experimental-client`
- Audited HEAD: `e344f96e26f85574f84b526de27935c2f3a1c542`
- Comparison with fork `main`: 37 commits ahead, 0 behind at audit time.
- Draft PR: #1, open, base `main`.
- Workspace: Rust 2024, minimum Rust 1.85; desktop app uses eframe/egui 0.37.
- License declared by workspace: GPL-3.0; repository also contains historical MIT license material. Re-check the exact license of any reused third-party code.

## Phase roadmap

| Phase | Scope | Status |
|---|---|---|
| 01 | Repository, architecture, CI and unfinished-work audit | In progress; remote audit completed, local build not available in this session |
| 02 | BLACKSITE design system and component consistency | Existing theme and design brief present; visual regression not verified |
| 03 | Core shell, navigation, keyboard behavior and state restoration | Existing shell changes present; needs focused review |
| 04 | Library and game details | Existing library page and fixes present; scale/performance tests pending |
| 05 | Downloads | Existing implementation retained; behavior audit pending |
| 06 | Zero Idle and memory management | Existing texture cache / Operations diagnostics; fresh baseline and profiling pending |
| 07 | Startup | Startup path identified; profiling pending |
| 08 | Steam compatibility | Existing compatibility documentation and implementation; matrix validation pending |
| 09 | COMMS research | Not started; research-only until protocol, policy and license review |
| 10 | Reliability | Audit and failure-path tests pending |
| 11 | Windows packaging | CI packaging job exists; latest artifacts not yet verified |
| 12 | Final audit | Not started |

## Execution order and acceptance

1. Keep the repository state and CI pipeline understandable; validate the current PR head.
2. Establish repeatable Windows release-build baselines for startup, Private Bytes, Working Set and idle CPU.
3. Review shell/theme changes and add regression coverage before expanding UI scope.
4. Audit library and downloads against existing Steam behavior; test large libraries and failure states.
5. Profile zero-idle and memory behavior; optimize only measured bottlenecks.
6. Audit startup and Steam compatibility with explicit verified/partial/unknown labels.
7. Research COMMS independently; no production integration until legal, policy and technical feasibility are established.
8. Complete Windows installer/portable packaging and reliability tests.

## Measurement rules

- Record OS, CPU, RAM, GPU, app version, commit SHA, build profile, launch flags, account/network conditions and sample count.
- Use medians and ranges; distinguish Private Bytes from Working Set.
- Separate cold and warm startup; distinguish first window from library fully loaded.
- Do not compare numbers from different machines or app versions as if they were controlled.
- Keep estimates (for example texture-cache RGBA bytes) separate from OS/driver measurements.

## Exit criteria

BLACKSITE is not considered a Steam replacement merely because it builds. Each core workflow must be tested on Windows: sign-in, owned/installed library, game launch, update/download controls, Steamworks path, cloud where supported, recovery after network loss, settings persistence, clean shutdown, installer and portable deployment. Unsupported cases must be disclosed.
