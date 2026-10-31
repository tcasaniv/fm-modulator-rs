# fm-modulator-rs 📻📡🦀

Leer esto en: [English](README.md) | [Español](README_es.md)

[![Crates.io](https://img.shields.io/crates/v/fm-modulator.svg)](https://crates.io/crates/fm-modulator)
[![Docs.rs](https://docs.rs/fm-modulator/badge.svg)](https://docs.rs/fm-modulator)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)
[![CI](https://github.com/tcasaniv/fm-modulator-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/tcasaniv/fm-modulator-rs/actions/workflows/ci.yml)

Modulador de **Frecuencia (FM)** y generador de señal **I/Q en banda base** para SDR de ultra alto rendimiento implementado en **Rust**.

Permite transformar cualquier archivo de audio de entrada (**WAV** o **MP3**) en señales complejas I/Q listas para ser transmitidas por equipos SDR (HackRF, PlutoSDR, LimeSDR, BladeRF, USRP, etc.) o analizadas en software como SDR++, SDR#, Gqrx o GNU Radio.

- 🚀 **CLI independiente nativo (`fm-cli`)**: Línea de comandos rápida para modular audio a archivo WAV I/Q, archivo binario RAW o streaming en tiempo real vía `stdout` hacia transmisores SDR.
- 📦 **Crate Rust nativo (`fm_modulator`)**: Para integrar el pipeline de modulación FM directamente en tus aplicaciones Rust.
- 🌐 **WebAssembly (`wasm32-unknown-unknown`)**: Para navegadores y entornos serverless vía `wasm-bindgen`.
- 🔌 **Librería dinámica C (`cdylib` / `.dll` / `.so`)**: Para llamadas FFI desde Python (`ctypes`/`cffi`), C, C++, Go o C#.

---

## ⚙️ Especificaciones y Características FM Implementadas

1. **Formatos de Entrada Compatibles:**
   - Decodificación 100% nativa en Rust de archivos **WAV** (PCM 8, 16, 24, 32-bit, float) y **MP3** (MPEG-1/2 Audio Layer III).
   - Conversión automática estéreo/multicanal a mono.
   - Normalización automática de amplitud y control de ganancia.

2. **Modulación de Frecuencia (FM) en Banda Base Compleja:**
   - Señal analítica en cuadratura:
     $$I[n] = \cos(\phi[n]), \quad Q[n] = \sin(\phi[n])$$
   - Envolvente constante: $|I + jQ| \approx 1.0$.
   - Integrador de fase numérico de precisión:
     $$\phi[n] = \left(\phi[n-1] + 2\pi \cdot \frac{f_{\text{offset}} + \Delta f \cdot x[n]}{f_{\text{sdr}}}\right) \pmod{2\pi}$$

3. **Presets y Configuración:**
   - **Wideband FM (WFM / Broadcast)**: Desviación $\Delta f = 75\text{ kHz}$, con pre-énfasis estándar.
   - **Narrowband FM (NFM)**: Desviación $\Delta f = 5\text{ kHz}$ o $\pm 2.5\text{ kHz}$ para comunicaciones de radioaficionados / VHF / UHF.
   - **NOAA APT**: Desviación $\Delta f = 17\text{ kHz}$ para señales satelitales meteorológicas.
   - Desviación y desplazamiento de portadora (*carrier offset*) totalmente configurables por el usuario.

4. **Filtro de Pre-énfasis Analógico:**
   - Estándar europeo/mundial: $\tau = 50\,\mu\text{s}$.
   - Estándar americano: $\tau = 75\,\mu\text{s}$.
   - Opción plana (desactivado).

5. **Formatos de Salida SDR:**
   - Archivo WAV de 2 canales I/Q (16-bit PCM).
   - Archivo binario RAW float32 interleaved (`[I0, Q0, I1, Q1, ...]`).
   - Streaming por tubería estándar (`stdout`) en `int8` (HackRF), `int16` o `float32`.

---

## 🛠️ Instalación y Compilación

### Requisitos previos
- [Rust & Cargo](https://rustup.rs/) (versión 1.70 o superior)

### 1. Compilar Ejecutable CLI y Librería Nativa Dinámica
```bash
cargo build --release
```

Artefactos generados en `target/release/`:
- **CLI:** `fm-cli` (o `fm-cli.exe` en Windows)
- **Librería Dinámica C:** `fm_modulator.dll` (Windows), `libfm_modulator.so` (Linux) o `libfm_modulator.dylib` (macOS)

### 2. Compilar para WebAssembly
```bash
rustup target add wasm32-unknown-unknown
cargo build --lib --target wasm32-unknown-unknown --features wasm --release
```

---

## 🖥️ Uso como CLI

### 1. Modulación Básica a Archivo WAV I/Q
```bash
# Modular archivo MP3 o WAV a WAV I/Q (288 kHz, WFM comercial 75 kHz)
fm-cli -i cancion.mp3 -o cancion_fm_iq.wav

# Especificar tasa de muestreo SDR a 1 MHz y preset de radio comercial
fm-cli -i cancion.wav -o cancion_fm_iq.wav --sdr-rate 1000000 --preset broadcast
```

### 2. Modulación en Banda Estrecha (NFM / Radioaficionados)
```bash
fm-cli -i voz.wav -o voz_nfm_iq.wav --preset nfm --sdr-rate 250000
```

### 3. Evitar la Fuga DC de SDR con Desplazamiento de Portadora (Offset)
```bash
# Desplazar la portadora modulada en +50 kHz respecto a DC
fm-cli -i cancion.mp3 -o cancion_iq.wav --offset 50000 --sdr-rate 1000000
```

### 4. Transmisión Directa a HackRF vía Tubería (`stdout`)
```bash
# Streaming en tiempo real a HackRF a 100.1 MHz con tasa 2 MSPS
fm-cli -i cancion.mp3 --sdr-rate 2000000 --stdout --stdout-format int8 \
  | hackrf_transfer -t - -f 100100000 -s 2000000 -a 1 -x 30
```

---

## 🦀 Uso como Librería Nativa en Rust

Agrega en tu `Cargo.toml`:
```toml
[dependencies]
fm-modulator = "0.1"
```

Ejemplo en código Rust:
```rust
use fm_modulator::{load_audio_file, fm_modulate, write_iq_wav, PreEmphasisMode, apply_pre_emphasis};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Cargar audio (MP3 o WAV)
    let audio = load_audio_file("audio.mp3")?;

    // 2. Aplicar pre-énfasis opcional
    let filtered = apply_pre_emphasis(&audio.samples, audio.sample_rate, PreEmphasisMode::Eu50us);

    // 3. Modular en FM a tasa de SDR de 1 MHz y desviación de 75 kHz
    let sdr_rate = 1_000_000;
    let deviation = 75_000.0;
    let iq = fm_modulate(&filtered, audio.sample_rate, sdr_rate, deviation, 0.0);

    // 4. Guardar archivo WAV I/Q
    write_iq_wav("salida_iq.wav", &iq, sdr_rate)?;

    Ok(())
}
```

---

## 🧪 Pruebas Automatizadas

```bash
cargo test
```

---

## 👤 Autor

**Terry Joel Casani Valencia**
- GitHub: [@tcasaniv](https://github.com/tcasaniv)

---

## 📄 Licencia

Este proyecto está bajo la licencia **GPL-3.0-or-later**. Consulta el archivo [LICENSE](LICENSE) para más detalles.
