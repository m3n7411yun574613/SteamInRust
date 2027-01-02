# BLACKSITE / Division 09 — Product & Design Standard

Status: approved direction, 2026-12-28  
Scope: Windows-first native Steam client; existing SteamInRust capabilities remain the compatibility baseline.

## 1. Product statement

BLACKSITE is a native, keyboard-friendly game library and operations console. It should feel like a precise desktop instrument, not a web page wearing a gaming skin. The client must preserve Steam functionality while making the interface quieter, faster to scan, and less wasteful when idle.

The product is not a Steam protocol bypass. It uses the project's existing Steam integration and native client implementation. Where a game, anti-cheat, DRM flow, or Steam service requires the official client, BLACKSITE must explain the dependency and use the supported route. It must not bypass anti-cheat or misrepresent compatibility.

## 2. Visual direction

**Minimal modern monochrome with restrained gothic character.**

Keywords: graphite, archival, editorial, severe, quiet, precise, tactile.

- Near-black surfaces, graphite layers, cool bone-white text and restrained steel-grey separators.
- Square or nearly square geometry. No bubbly cards, glassmorphism, neon, gradients used as decoration, or gratuitous glow.
- Strong typographic hierarchy: large restrained page titles, compact uppercase section labels, readable body copy, tabular figures for metrics.
- Fine rules and alignment do the work that shadows and ornament usually do.
- Game artwork may retain its original colors. The application chrome around it remains monochrome.
- Use motion only to communicate state or navigation. Short transitions; respect reduced-motion settings where supported.
- Gothic means disciplined, architectural and editorial—not skulls, runes, distressed textures, or Halloween decoration.

## 3. Color contract

The default interface is monochrome. Color is reserved for meaning, never used as decoration.

| Meaning | Treatment |
| --- | --- |
| Background / chrome | Near-black graphite |
| Main surfaces | Neutral charcoal |
| Text | Cool off-white; secondary grey; disabled low-contrast grey |
| Focus / selection / links | Silver-white |
| Primary and secondary buttons | Monochrome; hierarchy comes from fill, outline and weight |
| Play / success / completed / in-game | Muted green |
| Online presence | Muted green |
| Away / queued / attention required | Muted amber |
| Errors / destructive actions / failed sync | Muted red |
| Discount / lower price | Muted green, only where the store already conveys a price advantage |
| Download progress | Neutral by default; semantic color only for a meaningful state |

Do not recolor game capsule art, screenshots, avatars or community content. Never rely on color alone: pair status color with an icon, label, tooltip or accessible state text.

Current palette tokens live in `crates/ui/themes/blacksite/theme.toml`. Pages must consume theme tokens and shared widgets; do not hard-code colors, font sizes, spacing or radii in page code.

## 4. Shell and information architecture

Keep the existing Steam sections and their behavior. The shell should become quieter, not less capable.

- **Top bar:** BLACKSITE lockup, back/forward navigation, global command/search entry, downloads state, friends/chat, notifications, account and window controls.
- **Page bar:** context-specific tabs, search, filters and view controls. It must not duplicate global navigation.
- **Library sidebar:** collections, dynamic filters, favorites and installed/recent groupings. Preserve current sorting and filtering behavior.
- **Status strip:** compact connection/session state and active download summary. It should not become a permanent dashboard full of noise.
- **Friends & Chat:** retain the existing dedicated window and conversation behavior; add a compact access point rather than forcing a permanent social column into every page.
- **Responsive behavior:** hide secondary labels and low-priority metadata before removing actions. Never allow the primary action or current page context to disappear at narrow widths.

### Screen rules

**Library home**
- One clear Continue Playing feature, not a wall of oversized cards.
- Compact recently played and pinned sections.
- Grid/list view parity; keyboard navigation and filters remain available.
- Artwork can be colorful; card chrome stays neutral.

**Game detail**
- Artwork-led hero with title, install/play/update action and an unmistakable installation state.
- Playtime, last played, achievements, news, DLC and local install information in a clear secondary hierarchy.
- Per-game actions stay discoverable without a hover-only dependency.

**Downloads**
- Queue, speed, progress, ETA, disk activity and per-item actions remain visible.
- Pause/resume, reorder, retry, verify and scheduling controls must never be hidden behind decorative UI.
- Distinguish network wait, disk work, patching, paused, complete and failed states.

**Store and community**
- Retain the full information density and interaction model of the existing pages.
- Preserve meaningful price, rating, review and moderation signals. Monochrome styling must not erase commercial or safety information.

**Settings**
- Search-first navigation, grouped sections, visible current values and explanatory descriptions.
- Advanced performance controls are opt-in and reversible; no destructive “optimizer” presets.

## 5. Approved feature concepts

These are approved product requirements, not claims that the features are already implemented. Each must be delivered with tests and a clear compatibility boundary.

### 5.1 Command Center — `Ctrl+K`

A global palette for finding and acting on games, friends, pages and settings.

- Fuzzy search across owned games, installed titles, friends, settings and supported actions.
- Commands such as Launch game, Open downloads, Search settings, Switch account, Open Operations and Verify files.
- Recent actions, favorites and visible keyboard hints.
- Arrow-key navigation, Enter to execute, Esc to close; no mouse required.
- `Ctrl+K` focuses the existing global search. Prefix a query with `>` to switch to local navigation commands; command lookup skips store suggestions and network work. This first slice is implemented in the shell.
- Local index first. Network search may be offered as a separate result group; never block the palette waiting on the network.
- The first command set includes the Operations page, registered as a hidden page so it does not clutter the main navigation.
- Respect account permissions and existing Steam behavior. Do not expose hidden or private data.

### 5.2 Operations

A compact diagnostic center, opened on demand. **Initial page implemented:** Steam session, account name, active-download count, installed/owned game counts, Private Bytes, Working Set, texture-handle count and estimated texture-cache bytes. Memory/cache sampling runs at most once per second and only while this page is visible; CPU and total GPU memory are deliberately omitted until measured reliably. The texture number is an RGBA cache estimate, not a claim about driver/GPU allocation.

- Steam session and network connection state.
- Active downloads, upload/download rate, queue and disk activity.
- Cloud synchronization state and last known result.
- Running game, launch route and overlay state.
- Client RAM, CPU and cache size, with a history window for diagnosing growth.
- Storage free space and relevant installation paths.
- Each status links to the action that can resolve it. No fake “green” health state when data is unknown.

### 5.3 Launch Profiles

Named per-game launch configurations.

- Launch arguments and supported executable selection.
- Controller and overlay preferences.
- Per-game update and background-download preference.
- A small set of explicit presets, for example Default, Low Overhead and Controller.
- Duplicate, rename, export and restore profile settings.
- Show which settings are inherited globally and which are overridden per game.
- Do not silently inject DLLs, alter anti-cheat files or promise unsupported launch compatibility.

### 5.4 Cold Storage

A safe library and disk-space workspace.

- Show installed games grouped by drive, size and last played.
- Move games between supported Steam libraries using the existing move/validation mechanisms.
- Identify orphaned downloads and removable cache only when it is safe to do so.
- Estimate reclaimed space before an action.
- Preview every destructive action; require confirmation and never remove saves or user-created content as “cleanup”.
- Support bulk selection without hiding the destination or required free space.

### 5.5 Zero Idle

A performance mode focused on doing less when the user is not interacting.

- Event-driven redraw where the UI framework and active animations permit it.
- Throttle non-critical refreshes while keeping Steam session keep-alives and download correctness intact.
- Lazy-load artwork and release image-cache entries under memory pressure.
- Stop polling pages that are not visible unless a real background task requires it.
- Avoid busy loops, repeated full-library rebuilds and unnecessary allocation/copy cycles.
- Expose a simple status in Operations: what is active, why it is active and what can be paused.
- Do not “free RAM” by repeatedly forcing the OS to page memory; optimize actual allocations and caches instead.

### 5.6 Compatibility Matrix

A per-game explanation of the actual launch path.

- Native SteamInRust path.
- Official Steam client required.
- External launcher required.
- Anti-cheat / DRM limitation.
- Unknown or not yet tested.
- Show evidence/source and last verification date where known.
- Never mark a game compatible based only on its store page. A successful launch on one machine is not a universal guarantee.
- Never bypass VAC, EAC, BattlEye or other anti-cheat protections.

### 5.7 Trace Timeline

A local, readable event history for troubleshooting.

- Login/session transitions, download state changes, cloud-sync outcomes, game launches and failures.
- Filter by game, time and subsystem.
- Redact tokens, passwords, private chat content and other secrets.
- One-click copy/export of a scrubbed diagnostic bundle.
- Logs remain local unless the user explicitly chooses to share them.

## 6. Performance contract

“Low RAM” is an engineering requirement, not a marketing adjective. Record the baseline before each major change and compare the same scenarios on the same machine.

Measure:
- Windows private bytes and working set separately.
- Idle CPU average and wakeups.
- GPU memory and redraw activity.
- Cold-start time.
- Cache size and memory recovery after switching pages.
- Memory growth during a four-hour soak test.

Initial gates:
- No regression from the current upstream idle-memory baseline without a documented reason.
- Stretch target: keep the idle private-bytes footprint below 80 MB on the reference Windows machine, after login and after the cache has settled. This is a target to validate, not a guarantee.
- Idle CPU should average below 0.1% over a ten-minute capture when there is no download, animation or user interaction, excluding required Steam keep-alives and OS scheduling noise.
- No Chromium/WebView process introduced for core client UI.
- No unbounded growth during a four-hour soak test; target less than 10 MB net private-bytes growth after warm-up, excluding intentionally retained downloaded data.
- Opening a new page must not force a full reload of the owned library or all artwork.

Every performance change must preserve login, session heartbeat, download integrity, cloud sync, notifications and game launch behavior.

## 7. Engineering and delivery sequence

1. **Foundation:** theme tokens, shell spacing, typography, controls, preview and screenshots. Preserve all existing pages and interactions.
2. **Navigation and Command Center:** implement command indexing, keyboard handling, shortcuts and accessible focus.
3. **Operations and Zero Idle:** add local diagnostics and event-driven refresh policies; establish repeatable memory/CPU captures.
4. **Launch Profiles:** model, persist, migrate and validate per-game settings.
5. **Cold Storage:** inventory and safe storage operations, with dry-run previews and rollback-aware moves.
6. **Compatibility Matrix and Trace Timeline:** integrate observable launch metadata and scrubbed diagnostics.
7. **Validation:** run the existing test suite, Windows package workflow, manual account/login tests, game-launch matrix and long-session profiling.

A feature is not complete because its card exists. It is complete only when its actions work, errors are understandable, settings persist, keyboard access is present, and regression tests cover the important paths.

## 8. Definition of done for the visual layer

- All core pages use the monochrome BLACKSITE tokens.
- Color appears only where it communicates state or meaning.
- Text remains readable at normal Windows scaling and at 125–150% scaling.
- Game art retains its original color and is not washed out by the theme.
- Buttons, menus, tabs, dialogs, tables and progress states have consistent geometry.
- Hover is an enhancement, never the only way to discover a critical action.
- Existing Steam behavior remains accessible; no feature is removed to make a screen look cleaner.
