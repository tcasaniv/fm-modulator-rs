# fm-modulator-rs 📻📡🦀

Read this in: [English](README.md) | [Español](README_es.md)

[![Crates.io](https://img.shields.io/crates/v/fm-modulator.svg)](https://crates.io/crates/fm-modulator)
[![Docs.rs](https://docs.rs/fm-modulator/badge.svg)](https://docs.rs/fm-modulator)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)
[![CI](https://github.com/tcasaniv/fm-modulator-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/tcasaniv/fm-modulator-rs/actions/workflows/ci.yml)

High-performance **Frequency Modulation (FM)** DSP engine and baseband **I/Q signal synthesizer** for Software-Defined Radios (SDR) implemented in **Rust**.

Convert any input audio file (**WAV** or **MP3**) into complex analytic baseband I/Q signals ready for transmission using SDR transmitters (HackRF, PlutoSDR, LimeSDR, BladeRF, USRP) or inspection in analysis software like SDR++, SDR#, Gqrx, or GNU Radio.

- 🚀 **Standalone Native CLI (`fm-cli`)**: Fast command-line utility to synthesize WAV I/Q files, raw binary streams, or direct stdout pipes into SDR transmitters.
- 📦 **Native Rust Crate (`fm_modulator`)**: Integrate continuous-phase FM synthesis directly into your Rust crates.
- 🌐 **WebAssembly (`wasm32-unknown-unknown`)**: In-browser DSP execution via `wasm-bindgen`.
- 🔌 **Dynamic C Library (`cdylib` / `.dll` / `.so`)**: FFI interface for Python (`ctypes`/`cffi`), C, C++, Go, and C#.

---

## ⚙️ Features & DSP Specifications

1. **Input Audio Support:**
   - 100% pure Rust audio decoding for **WAV** (PCM 8, 16, 24, 32-bit, float) and **MP3** (MPEG-1/2 Audio Layer III).
   - Automatic stereo-to-mono downmixing.
   - Peak normalization and linear audio resampling.

2. **Complex Baseband Frequency Modulation:**
   - Analytic quadrature representation:
     $$I[n] = \cos(\phi[n]), \quad Q[n] = \sin(\phi[n])$$
   - Constant envelope: $|I + jQ| \approx 1.0$.
   - Numerical phase accumulator:
     $$\phi[n] = \left(\phi[n-1] + 2\pi \cdot \frac{f_{\text{offset}} + \Delta f \cdot x[n]}{f_{\text{sdr}}}\right) \pmod{2\pi}$$

3. **Standard Presets:**
   - **Wideband FM (WFM / Commercial Broadcast)**: Deviation $\Delta f = 75\text{ kHz}$ with standard pre-emphasis.
   - **Narrowband FM (NFM)**: Deviation $\Delta f = 5\text{ kHz}$ or $\pm 2.5\text{ kHz}$ for VHF/UHF amateur radio communications.
   - **NOAA Weather Satellite APT**: Deviation $\Delta f = 17\text{ kHz}$.
   - Fully customizable deviation and carrier frequency offset (to dodge SDR hardware DC spikes).

4. **Analog Pre-emphasis Filters:**
   - European standard: $\tau = 50\,\mu\text{s}$.
   - Americas standard: $\tau = 75\,\mu\text{s}$.
   - Linear pass-through (flat).

5. **SDR Output Formats:**
   - 2-channel stereo WAV I/Q file (16-bit PCM).
   - Raw interleaved float32 binary file (`[I0, Q0, I1, Q1, ...]`).
   - Direct real-time stdout streaming in `int8` (HackRF), `int16`, or `float32`.

---

## 🛠️ Installation & Building

### Prerequisites
- [Rust & Cargo](https://rustup.rs/) (version 1.70 or later)

### 1. Build CLI and Dynamic C Library
```bash
cargo build --release
```

Artifacts located in `target/release/`:
- **CLI:** `fm-cli` (or `fm-cli.exe` on Windows)
- **Shared C Library:** `fm_modulator.dll` (Windows), `libfm_modulator.so` (Linux), or `libfm_modulator.dylib` (macOS)

### 2. Build for WebAssembly
```bash
rustup target add wasm32-unknown-unknown
cargo build --lib --target wasm32-unknown-unknown --features wasm --release
```

---

## 🖥️ CLI Usage

### 1. Standard FM Modulation to WAV I/Q
```bash
# Modulate MP3 or WAV to WAV I/Q (288 kHz sample rate, 75 kHz broadcast WFM)
fm-cli -i song.mp3 -o song_fm_iq.wav

# Specify 1 MSPS SDR sample rate and broadcast preset
fm-cli -i song.wav -o song_fm_iq.wav --sdr-rate 1000000 --preset broadcast
```

### 2. Narrowband FM (NFM / Amateur Radio)
```bash
fm-cli -i voice.wav -o voice_nfm_iq.wav --preset nfm --sdr-rate 250000
```

### 3. Evading SDR DC Spike with Carrier Offset
```bash
# Shift modulated carrier by +50 kHz from DC center
fm-cli -i song.mp3 -o song_iq.wav --offset 50000 --sdr-rate 1000000
```

### 4. Real-time Transmission to HackRF via stdout Pipe
```bash
# Stream audio in real-time to HackRF at 100.1 MHz FM (2 MSPS)
fm-cli -i song.mp3 --sdr-rate 2000000 --stdout --stdout-format int8 \
  | hackrf_transfer -t - -f 100100000 -s 2000000 -a 1 -x 30
```

---

## 🦀 Using as a Rust Crate

Add to your `Cargo.toml`:
```toml
[dependencies]
fm-modulator = "0.1"
```

Rust usage example:
```rust
use fm_modulator::{load_audio_file, fm_modulate, write_iq_wav, PreEmphasisMode, apply_pre_emphasis};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Load audio (MP3 or WAV)
    let audio = load_audio_file("audio.mp3")?;

    // 2. Optional pre-emphasis filter
    let filtered = apply_pre_emphasis(&audio.samples, audio.sample_rate, PreEmphasisMode::Eu50us);

    // 3. Synthesize continuous-phase FM I/Q at 1 MSPS with 75 kHz deviation
    let sdr_rate = 1_000_000;
    let deviation = 75_000.0;
    let iq = fm_modulate(&filtered, audio.sample_rate, sdr_rate, deviation, 0.0);

    // 4. Save to WAV I/Q file
    write_iq_wav("output_iq.wav", &iq, sdr_rate)?;

    Ok(())
}
```

---

## 🧪 Running Tests

```bash
cargo test
```

---

## 👤 Author

**Terry Joel Casani Valencia**
- GitHub: [@tcasaniv](https://github.com/tcasaniv)

---

## 📄 License

This project is licensed under the **GNU General Public License v3.0 or later** ([GPL-3.0-or-later](LICENSE)).
