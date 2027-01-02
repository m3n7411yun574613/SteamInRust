# Optional RNNoise and fixed-size microphone frames

**Date:** 2026-12-29  
**Branch:** `blacksite/experimental-client`

## Intent

Add optional, local-only microphone noise suppression to the existing Steam voice engine while lowering steady-state allocations. Keep the feature free, native Rust, off by default, and isolated to the current audio worker. Preserve Steam's 48 kHz mono / 20 ms Opus transport.

## Approaches considered

1. **Pure-Rust RNNoise in the existing sender (chosen).** Use `nnnoiseless 0.5.2` with default features disabled. It processes 480-sample / 10 ms chunks, so one 960-sample Opus frame becomes two calls. No resampling, extra process or second audio thread.
2. **Platform noise APIs.** Windows-only OS processing would behave differently across Windows/macOS and would not cover all target configurations.
3. **External/cloud DSP.** Adds latency, privacy exposure, paid services or a separate process; conflicts with the zero-cost/native requirements.

## Design

- Add `VoiceSettings.noise_suppression`, default `false`; old serialized settings deserialize to false via the existing `#[serde(default)]` contract.
- Thread one settings action through `Machine` → `Runner` → existing `Engine` control channel.
- Construct and free `DenoiseState` only when enabled; no model allocation or inference while disabled.
- Process local outgoing audio only, immediately before Opus encoding. Convert normalized f32 PCM to the signed-16-bit-equivalent scale expected by `nnnoiseless`, process two 480-sample chunks, then convert back to normalized f32.
- Prime the RNNoise state with a silent frame and discard that startup output. When mute/PTT is closed, feed silence to the model and force the transmitted output to exact silence so model state cannot leak residual audio.
- Keep fixed-size `[f32; 960]` frames on the existing bounded mic channel. The audio backend already assembles exactly one 20 ms frame before invoking the engine callback; this removes `Vec::to_vec()` allocation on every callback.
- Expose the toggle in existing Voice settings with a clear CPU-use explanation. Do not claim Krisp-level equivalence or publish performance claims without measurements.

## Verification

- RED/GREEN tests for old/new settings defaults, denoiser mute privacy, finite normalized output, and fixed-size frame padding/truncation.
- Run formatting, workspace build and workspace tests in Windows and macOS CI.
- Measure CPU/latency on a real Windows voice call before enabling the toggle by default (it remains off).
- Preserve the nnnoiseless BSD-3-Clause `COPYING` text with the distribution.

## Non-goals

- No Discord interoperability or Discord-specific server architecture.
- No changes to incoming audio, WebRTC transport, Opus packet timing, Steam authentication or unrelated client screens.
