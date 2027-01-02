//! Optional local noise suppression for outgoing 48 kHz mono microphone audio.

use crate::codec::FRAME;
use nnnoiseless::DenoiseState;

const FRAME_10MS: usize = DenoiseState::FRAME_SIZE;
const _: () = assert!(FRAME % FRAME_10MS == 0);

/// RNNoise state, allocated only while the user has noise suppression enabled.
pub(crate) struct NoiseSuppressor {
    state: Box<DenoiseState<'static>>,
}

impl NoiseSuppressor {
    pub(crate) fn new() -> Self {
        let mut state = DenoiseState::new();

        // RNNoise documents a fade-in artifact on its first output frame.
        // Prime the recurrent state with silence and discard that output.
        let silence = [0.0; FRAME_10MS];
        let mut discarded = [0.0; FRAME_10MS];
        state.process_frame(&mut discarded, &silence);

        Self { state }
    }

    /// Process one 20 ms normalized f32 frame in place.
    ///
    /// The model consumes 10 ms chunks in signed-16-bit amplitude units.
    /// Closed microphones still feed silence through the recurrent state,
    /// but the returned frame is forced to exact silence to avoid tail leakage.
    pub(crate) fn process(&mut self, frame: &mut [f32; FRAME], microphone_open: bool) {
        let mut input = [0.0; FRAME_10MS];
        let mut output = [0.0; FRAME_10MS];

        for chunk in frame.chunks_exact_mut(FRAME_10MS) {
            for (source, target) in chunk.iter().zip(input.iter_mut()) {
                *target = if microphone_open {
                    source.clamp(-1.0, 1.0) * 32767.0
                } else {
                    0.0
                };
            }

            self.state.process_frame(&mut output, &input);

            if microphone_open {
                for (target, source) in chunk.iter_mut().zip(output.iter()) {
                    *target = (source / 32768.0).clamp(-1.0, 1.0);
                }
            } else {
                chunk.fill(0.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_opus_frame_is_two_rnnoise_frames() {
        assert_eq!(FRAME / FRAME_10MS, 2);
    }

    #[test]
    fn processed_samples_remain_finite_and_normalized() {
        let mut suppressor = NoiseSuppressor::new();
        let mut frame = [0.2; FRAME];
        suppressor.process(&mut frame, true);
        assert!(frame
            .iter()
            .all(|sample| sample.is_finite() && (-1.0..=1.0).contains(sample)));
    }

    #[test]
    fn closed_microphone_is_exact_silence_after_live_audio() {
        let mut suppressor = NoiseSuppressor::new();
        let mut live = [0.35; FRAME];
        suppressor.process(&mut live, true);

        let mut muted = [0.35; FRAME];
        suppressor.process(&mut muted, false);
        assert!(muted.iter().all(|sample| *sample == 0.0));
    }
}
