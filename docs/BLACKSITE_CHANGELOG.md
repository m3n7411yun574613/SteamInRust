# BLACKSITE — Changelog

Significant project changes only; upstream release history remains in `CHANGELOG.md`.

## 2026-12-29 — COMMS native Steam group integration

- Replaced static sample rooms with the groups and channels returned by the real Steam client.
- Connected text rooms to existing group-history loading, older-message paging, read acknowledgements and message sending.
- Connected voice rooms to the existing Steam voice state machine and Opus audio engine, including real join/leave behavior.
- Added live participant presence, speaking state, mute/deafen, per-person volume and access to microphone/device/PTT settings.
- Added a voice-settings shortcut before joining and corrected local participant mute/deafen display.
- Kept the audio transport inside the existing voice engine; no second audio process or polling loop was introduced.
- RNNoise/noise suppression and Discord interoperability remain unimplemented. Discord work stays gated by the repository's policy/protocol/license review requirement.
- Windows CI for the previous candidate was still compiling when superseded. No passing build, test, packaging or Windows visual-validation claim is made for this batch.

## 2026-12-29 — Initial Steam dark layout and COMMS shell

- Enabled the official-client layout for the header, footer, Library, Downloads, Store, Profile and Settings areas.
- Added COMMS as a main navigation section with an initial room-navigation prototype.
- At this point COMMS was UI-only; the later integration above replaced its static sample content with live Steam group and voice state.
- Changed the default palette in a later commit to a neutral graphite/charcoal dark theme.

## 2026-12-28 — Repository audit and continuity baseline

- Audited fork, working branch, Draft PR #1, commit ancestry and Actions state.
- Documented current shell, built-in page registry, Operations sampling, image cache and texture cache architecture.
- Recorded that current-branch performance has not yet been freshly measured; historical benchmark values remain reference only.
- Added continuity documentation: master plan, handoff, architecture map, decisions and performance ledger.
- No application runtime code changed in this documentation stage.

## 2026-12-28 — Command palette expansion

- Added local aliases for common destinations (games, queue, updates, diagnostics, memory, preferences, mods, captures, and more).
- Added direct navigation entries for Workshop, Broadcast, and Plugins.
- Added focused tests for command-name and alias matching.
- Command lookup remains local-only; it does not issue network requests.
