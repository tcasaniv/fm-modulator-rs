use std::f32::consts::PI;

pub const DEFAULT_SDR_SAMPLE_RATE: u32 = 288_000;
pub const DEFAULT_FM_MAX_DEVIATION: f32 = 75_000.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreEmphasisMode {
    None,
    Us75us,
    Eu50us,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FmPreset {
    BroadcastWfm,
    NarrowbandNfm,
    NarrowbandNfm2k5,
    NoaaApt,
}

impl FmPreset {
    pub fn deviation(&self) -> f32 {
        match self {
            FmPreset::BroadcastWfm => 75_000.0,
            FmPreset::NarrowbandNfm => 5_000.0,
            FmPreset::NarrowbandNfm2k5 => 2_500.0,
            FmPreset::NoaaApt => 17_000.0,
        }
    }

    pub fn pre_emphasis(&self) -> PreEmphasisMode {
        match self {
            FmPreset::BroadcastWfm => PreEmphasisMode::Eu50us,
            FmPreset::NarrowbandNfm => PreEmphasisMode::None,
            FmPreset::NarrowbandNfm2k5 => PreEmphasisMode::None,
            FmPreset::NoaaApt => PreEmphasisMode::None,
        }
    }
}

/// Aplica filtro de pre-énfasis estándar de FM para mejorar la relación señal-ruido en altas frecuencias
pub fn apply_pre_emphasis(samples: &[f32], sample_rate: u32, mode: PreEmphasisMode) -> Vec<f32> {
    let tau = match mode {
        PreEmphasisMode::None => return samples.to_vec(),
        PreEmphasisMode::Eu50us => 50e-6,
        PreEmphasisMode::Us75us => 75e-6,
    };

    if samples.is_empty() {
        return Vec::new();
    }

    // Filtro IIR de pre-énfasis: H(s) = 1 + s*tau
    // Discretizado con aproximación bilineal o filtro paso alto FIR equivalente:
    // y[n] = x[n] - alpha * x[n-1]
    let alpha = (-1.0 / (sample_rate as f32 * tau)).exp();
    let mut out = Vec::with_capacity(samples.len());
    let mut prev = samples[0];

    for &s in samples {
        let diff = s - alpha * prev;
        prev = s;
        out.push(diff);
    }

    // Normalizar la salida para evitar sobremodulación
    let max_val = out.iter().fold(0.0f32, |acc, &val| acc.max(val.abs()));
    if max_val > 1.0 {
        let scale = 1.0 / max_val;
        for val in &mut out {
            *val *= scale;
        }
    }

    out
}

/// Modula una señal de audio (muestras normalizadas en [-1.0, 1.0]) a señal I/Q analítica en banda base (FM)
///
/// Parámetros:
/// - `audio_samples`: Muestras de audio
/// - `audio_rate`: Tasa de muestreo original del audio
/// - `sdr_sample_rate`: Tasa de muestreo objetivo para el SDR
/// - `max_deviation`: Desviación máxima de frecuencia en Hz
/// - `carrier_offset`: Desplazamiento opcional de portadora en Hz (para evitar la fuga DC del SDR)
pub fn fm_modulate(
    audio_samples: &[f32],
    audio_rate: u32,
    sdr_sample_rate: u32,
    max_deviation: f32,
    carrier_offset: f32,
) -> Vec<(f32, f32)> {
    if audio_samples.is_empty() {
        return Vec::new();
    }

    let duration = audio_samples.len() as f64 / audio_rate as f64;
    let n_sdr_samples = (duration * sdr_sample_rate as f64).round() as usize;

    if n_sdr_samples == 0 {
        return Vec::new();
    }

    let mut iq_samples = Vec::with_capacity(n_sdr_samples);
    let mut phase: f32 = 0.0;

    let dev_coeff = 2.0 * PI * max_deviation / sdr_sample_rate as f32;
    let offset_coeff = 2.0 * PI * carrier_offset / sdr_sample_rate as f32;

    let src_len = audio_samples.len();
    let ratio = (src_len - 1) as f64 / ((n_sdr_samples - 1).max(1) as f64);

    for j in 0..n_sdr_samples {
        let src_pos = j as f64 * ratio;
        let src_idx = src_pos.floor() as usize;
        let frac = (src_pos - src_idx as f64) as f32;

        let a1 = audio_samples[src_idx];
        let a2 = if src_idx + 1 < src_len {
            audio_samples[src_idx + 1]
        } else {
            a1
        };
        let audio_val = (a1 + frac * (a2 - a1)).clamp(-1.0, 1.0);

        // Integrador de fase FM:
        // phase += 2*PI*(f_offset + f_dev * audio) / f_s
        phase += offset_coeff + dev_coeff * audio_val;

        // Mantener fase en [-PI, PI]
        while phase > PI {
            phase -= 2.0 * PI;
        }
        while phase < -PI {
            phase += 2.0 * PI;
        }

        let i = phase.cos();
        let q = phase.sin();
        iq_samples.push((i, q));
    }

    iq_samples
}
