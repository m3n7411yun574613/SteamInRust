# BLACKSITE — Changelog

Significant project changes only. This is a project-specific log; upstream release history remains in `CHANGELOG.md`.

## 2026-12-29 — Steam Dark test build and COMMS UI prototype

- Switched the default BLACKSITE theme to inherit the existing Steam-client layout and component styling, with a dark Steam-like blue/charcoal palette.
- Enabled the official-client layout for the header, footer, Library, Downloads, Store, Profile and Settings areas.
- Added COMMS as a main navigation section.
- Added an initial COMMS screen with voice-space navigation, room view, member panel and disabled voice controls.
- COMMS is explicitly UI-only: no Discord connection, microphone capture or voice transport is implemented. Protocol, policy and license review remain prerequisites for a real integration.
- Runtime build and Windows UI validation are pending; no successful build is claimed.

## 2026-12-28 — Repository audit and continuity baseline

- Audited fork, working branch, Draft PR #1, commit ancestry and Actions state.
- Confirmed `blacksite/experimental-client` was 37 commits ahead of fork `main` and 0 behind at audit time.
- Documented current shell, built-in page registry, Operations sampling, image cache and texture cache architecture.
- Recorded that current-branch performance has not yet been freshly measured; 0.21.0 benchmark values remain historical reference only.
- Added continuity documentation: master plan, handoff, architecture map, decisions and performance ledger.
- No application runtime code changed in this documentation stage.

## 2026-12-28 — Command palette expansion

- Added local aliases for common destinations (games, queue, updates, diagnostics, memory, preferences, mods, captures, and more).
- Added direct navigation entries for Workshop, Broadcast, and Plugins.
- Added focused tests for command-name and alias matching.
- Command lookup remains local-only; it does not issue network requests.
- Validation is pending on the final batch commit; an earlier CI run was cancelled when a follow-up correction superseded its commit.
