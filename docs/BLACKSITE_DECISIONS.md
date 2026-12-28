# BLACKSITE — Architecture & Product Decisions

**Updated:** 2026-12-28

## Accepted decisions

| ID | Decision | Rationale / boundary |
|---|---|---|
| D-001 | Work only on `blacksite/experimental-client` | Protects fork `main` and upstream from experimental work. |
| D-002 | Keep the native Rust/egui application | Avoids Electron/embedded Chromium overhead and preserves the existing runtime. |
| D-003 | BLACKSITE is an original product identity, not a reskin-only deliverable | Design system, shell and workflows must be coherent while retaining Steam capability. |
| D-004 | Preserve existing Steam functionality by default | Visual simplification must not remove working account, store, download, community or game-launch behavior. |
| D-005 | Measure before optimizing | Prevents speculative changes and performance regressions. |
| D-006 | Keep Operations on-demand | Current page samples memory/cache at one-second intervals only while visible. |
| D-007 | Retain separate downloaded-image and GPU-texture cache layers | They represent different resource lifetimes and must be measured independently. |
| D-008 | Keep Discord/COMMS research isolated | Third-party client policy, licensing and API compatibility are unresolved; do not destabilize the primary client. |
| D-009 | No anti-cheat bypass or deceptive compatibility claims | Unsupported launch routes must be explained, not circumvented. |
| D-010 | Use the existing CI packaging path | A duplicate standalone BLACKSITE package workflow was removed; packaging already exists in the CI preview job. |

## Design decisions

- Visual language: near-black graphite, cool greys, restrained semantic color, editorial typography, fine rules and compact spacing.
- Avoid neon cyberpunk, decorative HUD, gratuitous glow/gradients and excessive card chrome.
- Preserve colorful game artwork and community content; keep application chrome monochrome.
- Theme tokens and shared widgets are the source of truth; pages should not hard-code visual values.
- Keep Store/Community functionality and Friends & Chat behavior; do not force a permanent social dashboard into the main shell.

## Deferred decisions

- Exact memory/CPU/startup targets: defer until a current release-build baseline is measured on a documented Windows machine.
- Whether to add new shell abstractions: defer until current shell modules and rendering costs are profiled.
- Discord gateway/voice implementation: defer pending current Discord terms/policy review, library license review and protocol feasibility.
- Any reduction/removal of Steam pages: not approved; requires compatibility audit and explicit rationale.

## Rejected approaches

- Rewriting working modules solely for stylistic consistency.
- Polling or repainting hidden pages continuously.
- Treating texture-cache estimates as total GPU memory.
- Adding heavy dependencies without measured benefit.
- Claiming Steam replacement readiness from a successful compile alone.
- Integrating unofficial Discord client code without license and policy review.
