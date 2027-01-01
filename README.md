# real-time-audio-visualizer

A real-time audio visualizer built with Rust. It captures microphone input, processes the audio, and displays its frequency levels as animated bars.

## Architecture

The project follows this pipeline:

```text
Microphone
    |
    v
Audio Capture (CPAL)
    |
    v
Hann Window
    |
    v
FFT (Frequency Analysis)
    |
    v
Frequency Bands (RMS)
    |
    v
Shared State (Arc + Mutex)
    |
    v
Visualization (Macroquad)
```

## How It Works

1. **Audio Capture:** CPAL captures audio from the microphone.
2. **Hann Window:** Reduces signal distortion during frequency analysis.
3. **FFT:** Converts audio samples into frequency magnitudes using `rustfft`.
4. **Frequency Bands:** Groups frequency magnitudes into four bands and calculates their RMS values.
5. **Shared State:** Shares the latest band values between the audio processing and rendering threads.
6. **Visualization:** Macroquad uses these values to draw bars that respond to the captured audio.

## Technologies

- **Rust** — Main programming language
- **CPAL** — Audio capture
- **rustfft** — Frequency analysis
- **Macroquad** — Visualization

## Running the Project

Make sure Rust and Cargo are installed.

```bash
git clone https://github.com
cd real-time-audio-visualizer
cargo run
```

Allow microphone access if prompted.

## Current Features

- Real-time microphone audio capture
- FFT-based frequency analysis
- Four frequency bands
- Real-time visual representation of audio levels
