# BLACKSITE — Architecture Map

**Audited:** 2026-12-28  
**Reference HEAD:** `e344f96e26f85574f84b526de27935c2f3a1c542`

## Workspace

Root `Cargo.toml` defines a Rust 2024 workspace with members `apps/desktop`, `apps/installer`, `crates/*` and `xtask`. Default members are the desktop app and `crates/steamclient`. Workspace minimum Rust version is 1.85.

The desktop UI is native eframe/egui. The manifest enables eframe's glow renderer, persistence and clipboard; egui_extras enables image/GIF/WebP/SVG support. The workspace includes Tokio, reqwest, serde, tracing and internal crates. No Electron or embedded Chromium dependency is declared in the inspected workspace manifest.

## Desktop application entry

- `apps/desktop/src/main.rs`: process entry point, single-instance/link handoff, pending-update application, diagnostics/logging, panic recording, window configuration and module registration.
- `apps/desktop/src/app.rs`: application root; owns client engine, state snapshot, extension registry, local state, preferences, theme and overlay-related state.
- `apps/desktop/src/shell.rs`: main window composition; theme-driven top bar, optional status/footer, navigation, page bar, central page and offline handling.
- `apps/desktop/src/shell_client.rs` / `shell_order.rs`: supporting shell behavior (referenced by shell module path; inspect before edits).
- `apps/desktop/src/chrome.rs`: window frame/titlebar integration.
- `apps/desktop/src/links.rs`: URL/single-instance handoff.
- `apps/desktop/src/login.rs`, `offline_ui.rs`, `updater.rs`: sign-in, offline behavior and update path.
- `apps/desktop/src/image_cache.rs`: HTTP image byte cache and download scheduling.
- `apps/desktop/src/texture_cache.rs`: egui texture-handle cache and eviction.
- `apps/desktop/src/memlog.rs`, `diagnostics.rs`: process diagnostics and logs.

## Extension/page model

`apps/desktop/src/builtin/mod.rs` registers built-in pages through the `extensions` registry. The inspected registry includes Store, Library, Community, Friends, Profile, Downloads, Workshop, Hub, Broadcast, Inventory, Support, Screenshots, Plugins, Idle, Operations and Settings. The optional Gallery page is registered only when `--page=gallery` is requested.

Operations is a hidden page. Its inspected implementation samples process memory and texture-cache stats at most once per second while visible, requests a one-second repaint only on that page, and does not create its own worker, timer thread or network request.

## Library and local/remote data

The library merges Steam-owned application data from `client::State` with local installed-game records from `LocalState`. The current helper builds an installed-game lookup, merges owned entries, then appends unmatched local installs. Preserve the distinction between owned and merely installed games when changing filters or game-detail lookup.

## Image and texture lifecycle

- `image_cache.rs` owns downloaded image bytes/metadata and limits concurrent fetches.
- `texture_cache.rs` owns texture handles used by egui. Inspected constants: 30 seconds of active-use retention, 160 MiB estimated texture budget, and a one-second on-screen protection window.
- Texture-cache byte counts are estimated from image dimensions/format as RGBA; they are not total GPU or driver memory.
- The image cache and texture cache are separate layers. Do not conflate downloaded bytes, decoded CPU images and GPU texture allocations.

## Internal crates

The root manifest names these internal crates and their workspace roles: `vdf`, `model`, `local`, `ui`, `proto`, `net`, `auth`, `client`, `extensions`, `store`, `plugins`, `i18n`, `depot`, `video`, `voice` and `sonypad`. The default desktop app also links `steamclient`. Their exact internal dependency graph and public APIs require crate-level review before architectural changes.

## Main data flow (high level)

1. Desktop entry initializes process-level behavior and the eframe window.
2. The app root owns the client, preferences and local state.
3. The client exposes state/events and commands to the app.
4. The extension registry provides page implementations with a shared context.
5. The shell selects and lays out the active page using theme tokens.
6. Pages issue client commands or local operations; asynchronous network and image work is handled by the existing runtime/cache layers.
7. Diagnostics and Operations expose measurements on demand.

This is a high-level map, not a complete call graph. Confirm concrete APIs and ownership at the source before editing.

## Architecture guardrails

- Keep UI presentation in egui and existing shared widgets/theme tokens.
- Do not duplicate Steam state in page-local caches without a measured need.
- Avoid adding timers or workers for data already available from client events.
- Keep expensive sampling on demand and visible-page scoped.
- Preserve the extension API and built-in page registry.
- Keep game launch and Steamworks compatibility changes isolated and regression-tested.
