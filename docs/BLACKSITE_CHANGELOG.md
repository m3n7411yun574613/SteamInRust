# BLACKSITE — Changelog

Significant project changes only. This is a project-specific log; upstream release history remains in `CHANGELOG.md`.

## 2026-12-28 — Repository audit and continuity baseline

- Audited fork, working branch, Draft PR #1, commit ancestry and Actions state.
- Confirmed `blacksite/experimental-client` was 37 commits ahead of fork `main` and 0 behind at audit time.
- Recorded current HEAD `e344f96e26f85574f84b526de27935c2f3a1c542`.
- Documented existing shell, built-in page registry, Operations sampling, image cache and texture cache architecture.
- Recorded that current-branch performance has not yet been freshly measured; 0.21.0 benchmark values remain historical reference only.
- Added continuity documentation: master plan, handoff, architecture map, decisions and performance ledger.
- No application runtime code changed in this documentation stage.
## 2026-12-28 — Command palette expansion

- Added local aliases for common destinations (games, queue, updates, diagnostics, memory, preferences, mods, captures, and more).
- Added direct navigation entries for Workshop, Broadcast, and Plugins.
- Added focused tests for command-name and alias matching.
- Command lookup remains local-only; it does not issue network requests.
- Validation is pending on the final batch commit; an earlier CI run was cancelled when a follow-up correction superseded its commit.
