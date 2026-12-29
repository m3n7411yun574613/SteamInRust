# COMMS Native Steam Rooms Implementation Plan

> **For agentic workers:** Implement task-by-task on `blacksite/experimental-client`. Use test-driven development and verify the full Windows CI workflow before claiming success.

**Goal:** Replace COMMS sample rooms and disabled controls with real Steam group channels, group chat messages, and native Steam voice-room actions.

**Architecture:** Keep COMMS as a native egui page. Reuse `client::Command::{LoadChatGroups, LoadGroupHistory, AckGroupRoom, SendChat, Voice}`, `model::ChatGroup` / `ChatRoom`, the shared `builtin::chat::conversation` renderer, and the existing Voice state machine/audio engine. Do not add a parallel voice transport.

**Tech Stack:** Rust 2024, egui 0.37, existing workspace crates only.

**Spec:** `AGENTS.md`, `docs/BLACKSITE_ARCHITECTURE.md`, `docs/BLACKSITE_DECISIONS.md`, `docs/BLACKSITE_MASTER_PLAN.md`.

## Global Constraints

- Work only on `m3n7411yun574613/SteamInRust`, branch `blacksite/experimental-client`.
- Never change `main` or upstream.
- Keep the client native Rust/egui; add no paid service or new dependency.
- Preserve Steam authentication, chat, voice, game launch, and Steam compatibility.
- Discord client/protocol integration remains deferred pending policy, protocol, and license review.
- No sample-only rooms, disabled pseudo-controls, synthetic participant data, or unsupported readiness claims.
- Do not add background polling or workers; consume existing client state/events.

## Review Focus

- No group chats returned, including after a failed/offline load.
- A group has no channels or its stored default room no longer exists.
- A voice room has members before the local user joins, and the local user joins/leaves repeatedly.
- The user is already in a different friend/group call.
- Steam disconnects while COMMS is open or group history is still loading.

---

### Task 1: Channel selection model

**Files:**
- Modify: `apps/desktop/src/builtin/comms.rs`

**Interfaces:**
- Produce: `preferred_room(&model::ChatGroup) -> Option<u64>`, selecting a valid declared default room, else the first voice room, else the first room, else `None`.

- [ ] Add focused unit tests for all four selection cases.
- [ ] Run the COMMS unit tests and confirm they fail because the helper is not implemented.
- [ ] Implement the minimal helper and rerun the tests.

### Task 2: Live group and text-channel UI

**Files:**
- Modify: `apps/desktop/src/builtin/comms.rs`

**Interfaces:**
- Consume: `Ctx.state.chat_groups`, `chat_group_members`, `group_messages`, `group_more`; `builtin::chat::{Env, Msg, Sender, conversation}`.
- Produce: state-driven group/channel navigation, history loading/acknowledgement, and the existing chat composer wired to `ChatTarget::Group`.

- [ ] Load group chats once and display loading, empty, retry, and populated states.
- [ ] Replace hardcoded rooms with groups and their real text/voice channels.
- [ ] Use the shared group-chat renderer; support older history and send messages through existing commands.

### Task 3: Native voice-room controls

**Files:**
- Modify: `apps/desktop/src/builtin/comms.rs`

**Interfaces:**
- Consume: `model::voice::{CallTarget, CallPhase, VoiceOp}`, `State.voice`, `ChatRoom.in_voice`.
- Produce: join/leave, participant roster and status, mute/deafen, and navigation to existing voice settings.

- [ ] Join/leave only declared voice rooms using `VoiceOp::JoinRoom` / `VoiceOp::Leave`.
- [ ] Render actual call participants, speaking/mute/deafen state, and audio-device errors.
- [ ] Expose controls only when the corresponding operation is valid; do not pretend another active call can be replaced silently.

### Task 4: Verification and handoff

- [ ] Run `cargo fmt --all -- --check`, `cargo build --workspace`, and `cargo test --workspace` through the PR's Windows CI.
- [ ] Fix failures and rerun the workflow.
- [ ] Update `docs/BLACKSITE_HANDOFF.md`, `docs/BLACKSITE_CHANGELOG.md`, and the COMMS status in `docs/BLACKSITE_MASTER_PLAN.md` with the exact resulting SHA and actual CI state.
