use clap::{Parser, ValueEnum};
use fm_modulator::{
    apply_pre_emphasis, fm_modulate, load_audio_file, normalize, write_iq_raw_f32,
    write_iq_stdout_float32, write_iq_stdout_int16, write_iq_stdout_int8, write_iq_wav,
    PreEmphasisMode, DEFAULT_FM_MAX_DEVIATION, DEFAULT_SDR_SAMPLE_RATE,
};
use std::path::PathBuf;
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum StdoutFormat {
    /// Muestras entrelazadas int16 LE (para GNU Radio / SatDump / SDR)
    Int16,
    /// Muestras entrelazadas int8 (para hackrf_transfer -t -)
    Int8,
    /// Muestras entrelazadas float32 LE (para GNU Radio / SoapySDR)
    Float32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum PresetArg {
    /// FM comercial de banda ancha (WFM): Desviación 75 kHz, pre-énfasis 50 µs
    Broadcast,
    /// FM de banda estrecha (NFM): Desviación 5 kHz, sin pre-énfasis
    Nfm,
    /// Satélite NOAA APT: Desviación 17 kHz, sin pre-énfasis
    Apt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum PreEmphasisArg {
    /// Sin pre-énfasis (respuesta plana)
    None,
    /// Pre-énfasis de 50 µs (Europa, Asia, Oceanía, estándar broadcast)
    #[value(name = "50us")]
    Eu50us,
    /// Pre-énfasis de 75 µs (América, estándar broadcast)
    #[value(name = "75us")]
    Us75us,
}

#[derive(Parser, Debug)]
#[command(
    name = "fm-cli",
    author = "APT-Tx / SDR Contributors",
    version,
    about = "Modulador de Frecuencia (FM) de alto rendimiento en Rust para señales SDR (WAV/MP3 a I/Q)"
)]
struct Args {
    /// Ruta del archivo de audio de entrada (.wav o .mp3)
    #[arg(short = 'i', long = "input", required = true)]
    input: PathBuf,

    /// Ruta de salida para archivo WAV con señal I/Q (2 canales, 16-bit PCM)
    #[arg(short = 'o', long = "out-iq-wav", value_name = "IQ_WAV_FILE")]
    out_iq_wav: Option<PathBuf>,

    /// Ruta de salida para archivo binario RAW I/Q (float32 entrelazado)
    #[arg(long = "out-iq-raw", value_name = "IQ_RAW_FILE")]
    out_iq_raw: Option<PathBuf>,

    /// Emitir muestras I/Q por stdout para transmisión directa por SDR (HackRF, etc.)
    #[arg(long)]
    stdout: bool,

    /// Formato de muestras para la salida por stdout
    #[arg(long, value_enum, default_value = "int16")]
    stdout_format: StdoutFormat,

    /// Tasa de muestreo de la señal SDR I/Q en Hz (ej. 288000, 1000000, 2400000)
    #[arg(short = 's', long = "sdr-rate", default_value_t = DEFAULT_SDR_SAMPLE_RATE)]
    sdr_rate: u32,

    /// Desviación máxima de frecuencia FM en Hz (por defecto: 75000 para broadcast)
    #[arg(short = 'd', long = "deviation")]
    deviation: Option<f32>,

    /// Preset de modulación (broadcast, nfm, apt)
    #[arg(long, value_enum)]
    preset: Option<PresetArg>,

    /// Filtro de pre-énfasis (none, 50us, 75us)
    #[arg(long, value_enum)]
    pre_emphasis: Option<PreEmphasisArg>,

    /// Desplazamiento de frecuencia portadora (IF offset) en Hz (ej. 50000)
    #[arg(long = "offset", default_value_t = 0.0)]
    offset: f32,

    /// Factor de ganancia/amplitud de audio (por defecto: 1.0)
    #[arg(short = 'g', long = "gain", default_value_t = 1.0)]
    gain: f32,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    // Determinar desviación y pre-énfasis según preset o argumentos explícitos
    let (max_deviation, pre_emphasis_mode) = match args.preset {
        Some(PresetArg::Broadcast) => (
            args.deviation.unwrap_or(75_000.0),
            args.pre_emphasis.map(|p| match p {
                PreEmphasisArg::None => PreEmphasisMode::None,
                PreEmphasisArg::Eu50us => PreEmphasisMode::Eu50us,
                PreEmphasisArg::Us75us => PreEmphasisMode::Us75us,
            }).unwrap_or(PreEmphasisMode::Eu50us),
        ),
        Some(PresetArg::Nfm) => (
            args.deviation.unwrap_or(5_000.0),
            args.pre_emphasis.map(|p| match p {
                PreEmphasisArg::None => PreEmphasisMode::None,
                PreEmphasisArg::Eu50us => PreEmphasisMode::Eu50us,
                PreEmphasisArg::Us75us => PreEmphasisMode::Us75us,
            }).unwrap_or(PreEmphasisMode::None),
        ),
        Some(PresetArg::Apt) => (
            args.deviation.unwrap_or(17_000.0),
            args.pre_emphasis.map(|p| match p {
                PreEmphasisArg::None => PreEmphasisMode::None,
                PreEmphasisArg::Eu50us => PreEmphasisMode::Eu50us,
                PreEmphasisArg::Us75us => PreEmphasisMode::Us75us,
            }).unwrap_or(PreEmphasisMode::None),
        ),
        None => (
            args.deviation.unwrap_or(DEFAULT_FM_MAX_DEVIATION),
            args.pre_emphasis.map(|p| match p {
                PreEmphasisArg::None => PreEmphasisMode::None,
                PreEmphasisArg::Eu50us => PreEmphasisMode::Eu50us,
                PreEmphasisArg::Us75us => PreEmphasisMode::Us75us,
            }).unwrap_or(PreEmphasisMode::None),
        ),
    };

    if !args.stdout {
        eprintln!("==================================================");
        eprintln!("            FM Audio to SDR I/Q Modulator         ");
        eprintln!("==================================================");
        eprintln!("Audio Entrada:     {}", args.input.display());
        eprintln!("Tasa SDR I/Q:      {} Hz", args.sdr_rate);
        eprintln!("Desviación FM:     {:.1} kHz", max_deviation / 1000.0);
        eprintln!("Pre-énfasis:       {:?}", pre_emphasis_mode);
        if args.offset != 0.0 {
            eprintln!("Portadora Offset:  {:.1} kHz", args.offset / 1000.0);
        }
        if let Some(ref p) = args.out_iq_wav {
            eprintln!("Salida I/Q WAV:    {}", p.display());
        }
        if let Some(ref p) = args.out_iq_raw {
            eprintln!("Salida I/Q RAW:    {}", p.display());
        }
        if args.stdout {
            eprintln!("Salida stdout:     activada ({:?})", args.stdout_format);
        }
        eprintln!("--------------------------------------------------");
    }

    let t0 = Instant::now();

    // 1. Cargar archivo de audio (WAV o MP3)
    let audio = load_audio_file(&args.input)?;
    if !args.stdout {
        eprintln!(
            "Audio cargado: {} muestras ({:.2}s a {} Hz, canales originales: {})",
            audio.samples.len(),
            audio.samples.len() as f32 / audio.sample_rate as f32,
            audio.sample_rate,
            audio.original_channels
        );
    }

    // 2. Normalizar y escalar por ganancia
    let mut processed_audio = audio.samples;
    normalize(&mut processed_audio, args.gain.clamp(0.01, 2.0));

    // 3. Aplicar filtro de pre-énfasis si está configurado
    if pre_emphasis_mode != PreEmphasisMode::None {
        processed_audio = apply_pre_emphasis(&processed_audio, audio.sample_rate, pre_emphasis_mode);
    }

    // 4. Modular en FM a banda base I/Q
    let iq_samples = fm_modulate(
        &processed_audio,
        audio.sample_rate,
        args.sdr_rate,
        max_deviation,
        args.offset,
    );

    let t_mod = t0.elapsed();
    if !args.stdout {
        eprintln!(
            "Modulación FM completada en {:.2?}: {} muestras I/Q generadas.",
            t_mod,
            iq_samples.len()
        );
    }

    // 5. Exportar salidas configuradas
    if let Some(ref wav_path) = args.out_iq_wav {
        write_iq_wav(wav_path, &iq_samples, args.sdr_rate)?;
    }

    if let Some(ref raw_path) = args.out_iq_raw {
        write_iq_raw_f32(raw_path, &iq_samples, args.sdr_rate)?;
    }

    if args.stdout {
        match args.stdout_format {
            StdoutFormat::Int16 => write_iq_stdout_int16(&iq_samples)?,
            StdoutFormat::Int8 => write_iq_stdout_int8(&iq_samples)?,
            StdoutFormat::Float32 => write_iq_stdout_float32(&iq_samples)?,
        }
    } else if args.out_iq_wav.is_none() && args.out_iq_raw.is_none() {
        // Si no se especificó ninguna salida, por defecto generar out_fm_iq.wav
        let default_path = PathBuf::from("out_fm_iq.wav");
        write_iq_wav(&default_path, &iq_samples, args.sdr_rate)?;
    }

    if !args.stdout {
        eprintln!("Proceso finalizado exitosamente.");
    }

    Ok(())
}
