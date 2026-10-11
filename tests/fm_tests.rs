#[cfg(test)]
mod tests {
    use fm_modulator::*;
    use std::f32::consts::PI;

    #[test]
    fn test_fm_constant_envelope() {
        // Envolvente de FM analítica pura debe ser constante e igual a 1.0
        let audio: Vec<f32> = (0..1000)
            .map(|i| (2.0 * PI * 440.0 * i as f32 / 44100.0).sin())
            .collect();

        let iq = fm_modulate(&audio, 44100, 288000, 75000.0, 0.0);
        assert!(!iq.is_empty());

        for &(i, q) in &iq {
            let magnitude = (i * i + q * q).sqrt();
            assert!(
                (magnitude - 1.0).abs() < 1e-3,
                "La envolvente de FM debe ser ~1.0, se obtuvo {}",
                magnitude
            );
        }
    }

    #[test]
    fn test_resampling_linear() {
        let input = vec![0.0, 0.5, 1.0, 0.5, 0.0];
        let resampled = resample_linear(&input, 100, 200);
        assert_eq!(resampled.len(), 10);
        assert!((resampled[0] - 0.0).abs() < 1e-4);
        assert!((resampled.last().unwrap() - 0.0).abs() < 1e-4);
    }

    #[test]
    fn test_normalization() {
        let mut audio = vec![0.1, -0.4, 0.2, -0.5];
        normalize(&mut audio, 1.0);
        let max_val = audio.iter().fold(0.0f32, |m, &s| m.max(s.abs()));
        assert!((max_val - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_pre_emphasis() {
        let audio: Vec<f32> = (0..500).map(|i| (i as f32 * 0.01).sin()).collect();
        let filtered = apply_pre_emphasis(&audio, 44100, PreEmphasisMode::Eu50us);
        assert_eq!(filtered.len(), audio.len());
    }

    #[test]
    fn test_carrier_offset() {
        let audio = vec![0.0; 200]; // Señal plana
        let iq = fm_modulate(&audio, 10000, 100000, 0.0, 10000.0);
        assert_eq!(iq.len(), 2000);
        // Con offset de portadora y audio cero, la fase debe rotar continuamente
        let (i0, q0) = iq[0];
        let (i1, q1) = iq[1];
        assert!(i0 != i1 || q0 != q1);
    }

    #[test]
    fn test_write_and_read_iq_wav() {
        let temp_dir = std::env::temp_dir();
        let wav_path = temp_dir.join("test_fm_output.wav");

        let samples = vec![(0.5f32, -0.5f32), (1.0, 0.0), (0.0, 1.0)];
        write_iq_wav(&wav_path, &samples, 288000).unwrap();

        let reader = hound::WavReader::open(&wav_path).unwrap();
        let spec = reader.spec();
        assert_eq!(spec.channels, 2);
        assert_eq!(spec.sample_rate, 288000);
        assert_eq!(spec.bits_per_sample, 16);

        let _ = std::fs::remove_file(wav_path);
    }
}
