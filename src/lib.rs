pub mod audio;
pub mod modulation;
pub mod output;

pub use audio::{load_audio_file, normalize, resample_linear, AudioData};
pub use modulation::{
    apply_pre_emphasis, fm_modulate, FmPreset, PreEmphasisMode, DEFAULT_FM_MAX_DEVIATION,
    DEFAULT_SDR_SAMPLE_RATE,
};
pub use output::{
    write_iq_raw_f32, write_iq_stdout_float32, write_iq_stdout_int16, write_iq_stdout_int8,
    write_iq_wav,
};

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub fn fm_modulate_wasm(
    audio_samples: &[f32],
    audio_rate: u32,
    sdr_sample_rate: u32,
    max_deviation: f32,
) -> Vec<f32> {
    let iq = fm_modulate(audio_samples, audio_rate, sdr_sample_rate, max_deviation, 0.0);
    let mut interleaved = Vec::with_capacity(iq.len() * 2);
    for (i, q) in iq {
        interleaved.push(i);
        interleaved.push(q);
    }
    interleaved
}
