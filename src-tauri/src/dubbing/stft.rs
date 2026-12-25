//! Turns pieces of sound into the spectrum the voice removal model works on, and back.

use realfft::{num_complex::Complex32, ComplexToReal, RealFftPlanner, RealToComplex};
use std::sync::Arc;

/// Fixed by the model.
const WINDOW: usize = 6144;
const HOP: usize = 1024;
pub const FRAMES: usize = 256;
pub const BINS: usize = WINDOW / 2 + 1;
/// Samples in one piece.
pub const PIECE: usize = HOP * (FRAMES - 1);
/// Samples at both ends of a piece that come out wrong, so pieces have to overlap by twice as many.
pub const EDGE: usize = WINDOW / 2;

pub struct Stft {
    forward: Arc<dyn RealToComplex<f32>>,
    inverse: Arc<dyn ComplexToReal<f32>>,
    window: Vec<f32>,
}

impl Stft {
    pub fn new() -> Self {
        let mut planner = RealFftPlanner::new();
        let hann = |i| 0.5 - 0.5 * (i as f32 * std::f32::consts::TAU / WINDOW as f32).cos();
        Self { forward: planner.plan_fft_forward(WINDOW), inverse: planner.plan_fft_inverse(WINDOW), window: (0..WINDOW).map(hann).collect() }
    }

    /// `BINS` values for each of the `FRAMES` frames of a piece.
    pub fn analyse(&self, piece: &[f32]) -> Vec<Complex32> {
        assert_eq!(piece.len(), PIECE);
        // Mirrored at both ends, so that the first and last frames are full.
        let before = piece[1..=EDGE].iter().rev();
        let after = piece[PIECE - 1 - EDGE..PIECE - 1].iter().rev();
        let padded: Vec<f32> = before.chain(piece).chain(after).copied().collect();
        let mut spectrum = vec![Complex32::default(); FRAMES * BINS];
        for (i, bins) in spectrum.chunks_exact_mut(BINS).enumerate() {
            let mut frame: Vec<f32> = padded[i * HOP..i * HOP + WINDOW].iter().zip(&self.window).map(|(s, w)| s * w).collect();
            self.forward.process(&mut frame, bins).expect("buffers have the planned size");
        }
        spectrum
    }

    /// The piece that belongs to a spectrum, which is used up.
    pub fn synthesize(&self, spectrum: &mut [Complex32]) -> Vec<f32> {
        let mut sum = vec![0.0_f32; PIECE + 2 * EDGE];
        let mut weight = vec![0.0_f32; PIECE + 2 * EDGE];
        let mut frame = vec![0.0_f32; WINDOW];
        for (i, bins) in spectrum.chunks_exact_mut(BINS).enumerate() {
            // The first and last values of a real signal have no imaginary part.
            bins[0].im = 0.0;
            bins[BINS - 1].im = 0.0;
            self.inverse.process(bins, &mut frame).expect("buffers have the planned size");
            for (j, (sample, window)) in frame.iter().zip(&self.window).enumerate() {
                sum[i * HOP + j] += sample * window / WINDOW as f32;
                weight[i * HOP + j] += window * window;
            }
        }
        sum[EDGE..EDGE + PIECE].iter().zip(&weight[EDGE..]).map(|(sum, weight)| sum / weight.max(1e-8)).collect()
    }
}
