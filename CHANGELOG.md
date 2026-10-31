# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-10-30

### Added
- High-performance frequency modulation (FM) engine synthesizing analytic baseband I/Q signals.
- Support for WAV and MP3 audio inputs with automatic mono channel mixing and normalization.
- Linear audio resampling to match arbitrary SDR transmission sample rates.
- Audio pre-emphasis filtering (50 µs European standard and 75 µs US/Americas standard).
- Preset configurations:
  - Broadcast Wideband FM (WFM): 75 kHz deviation.
  - Narrowband FM (NFM): 2.5 kHz / 5.0 kHz deviation for amateur radio and PMR.
  - Custom user-specified deviation and carrier offset (DC spike avoidance).
- Output format exporters:
  - 2-channel stereo WAV I/Q files (16-bit PCM).
  - Raw interleaved float32 binary files.
  - Real-time stdout pipe streaming (`int8` HackRF, `int16`, `float32`).
- Multi-target compilation support:
  - Standalone command-line interface (`fm-cli`).
  - Native Rust crate (`fm_modulator`).
  - WebAssembly module (`wasm32-unknown-unknown` with `wasm-bindgen`).
  - C dynamic library (`cdylib` / `.dll` / `.so`).
- Automated test suite covering phase integration, pre-emphasis filters, and resampling.
