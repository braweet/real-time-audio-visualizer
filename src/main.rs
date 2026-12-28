use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use macroquad::prelude::*;
use rustfft::{FftPlanner, num_complex::Complex};
use std::f32::consts::PI;
use std::sync::{Arc, Mutex};

#[macroquad::main("Rust Audio Visualizer")]
async fn main() {
    //get host
    let host = cpal::default_host();

    //get available device on host
    let device = host
        .default_input_device()
        .expect("no input device available");

    //setup default device input config
    let mut config: cpal::StreamConfig = device
        .default_input_config()
        .expect("no default config")
        .into();
    //implement fixed buffer size
    config.buffer_size = cpal::BufferSize::Fixed(512);
    //switch from stereo to mono
    config.channels = 1;

    let bands = Arc::new(Mutex::new([0.0f32; 4]));
    let callback_bands = Arc::clone(&bands);
    //get stream
    let stream = device
        .build_input_stream(
            config,
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                let _rms = calculate_rms(data);

                //generate hann window
                let window_curve = hann_window(data.len());

                //apply hann window
                let windowed_sample = apply_hann_window(&data, &window_curve);

                //apply fft to the windowed sample
                let fft_magnitudes = fft_512(&windowed_sample);

                //return 4 values for the given fft_magnitudes; representing the 4 bars
                *callback_bands.lock().unwrap() = frequency_bands(&fft_magnitudes);
            },
            move |err| {
                //react to errors here
                println!("Error: {err:?}");
            },
            None,
        )
        .expect("failed to build stream");

    stream.play().expect("failed to play stream");

    //loop that draws the bars
    loop {
        clear_background(Color::from_rgba(40, 36, 36, 255));

        let scale = 5000.0;

        let bar_width = 75.0;
        let gap = 5.0;

        let current_bands = *bands.lock().unwrap();

        let heights = [
            current_bands[0] * scale,
            current_bands[1] * scale,
            current_bands[2] * scale,
            current_bands[3] * scale,
        ];

        let colors = [
            Color::from_rgba(154, 61, 51, 255),
            Color::from_rgba(223, 181, 84, 255),
            Color::from_rgba(88, 108, 77, 255),
            Color::from_rgba(221, 116, 54, 255),
        ];

        let total_width = 4.0 * bar_width + 3.0 * gap;
        let start_x = (screen_width() - total_width) / 2.0;
        let max_height = 300.0;

        for (i, color) in colors.iter().enumerate() {
            let height = heights[i].min(max_height);
            let x = start_x + i as f32 * (bar_width + gap);
            let y = (screen_height() - height) / 2.0;

            draw_rectangle(x, y, bar_width, height, *color);
        }
        next_frame().await;
    }
}

fn calculate_rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }

    let sum_squares: f32 = samples.iter().map(|&s| s * s).sum();
    (sum_squares / samples.len() as f32).sqrt()
}

fn hann_window(len: usize) -> Vec<f32> {
    if len <= 1 {
        return vec![1.0; len];
    }
    let denom = (len - 1) as f32;
    (0..len)
        .map(|n| 0.5 * (1.0 - (2.0 * PI * n as f32 / denom).cos()))
        .collect()
}

fn apply_hann_window(samples: &[f32], window: &[f32]) -> Vec<f32> {
    assert_eq!(samples.len(), window.len());
    let window_result: Vec<f32> = samples
        .iter()
        .zip(window.iter())
        .map(|(sample, multiplier)| *sample * *multiplier)
        .collect();

    window_result
}

fn fft_512(windowed_sample: &[f32]) -> Vec<f32> {
    const N: usize = 512;
    let mut buffer = vec![
        Complex {
            re: 0.0f32,
            im: 0.0f32
        };
        N
    ];
    for (slot, &sample) in buffer.iter_mut().zip(windowed_sample.iter().take(N)) {
        slot.re = sample;
    }

    let mut planner = FftPlanner::<f32>::new();
    let fft = planner.plan_fft_forward(N);
    fft.process(&mut buffer);

    buffer
        .iter()
        .take(N / 2 + 1)
        .map(|bin| bin.norm())
        .collect()
}

fn frequency_bands(magnitudes: &[f32]) -> [f32; 4] {
    [
        calculate_rms(&magnitudes[1..=3]),
        calculate_rms(&magnitudes[4..=10]),
        calculate_rms(&magnitudes[11..=43]),
        calculate_rms(&magnitudes[44..=170]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    #[test]
    fn test_fft_750hz() {
        const N: usize = 512;
        const SAMPLE_RATE: f32 = 48_000.0;
        const FREQUENCY: f32 = 750.0;

        let samples: Vec<f32> = (0..N)
            .map(|n| (2.0 * PI * FREQUENCY * n as f32 / SAMPLE_RATE).sin())
            .collect();

        let window = hann_window(N);

        let windowed_samples = apply_hann_window(&samples, &window);

        let magnitudes = fft_512(&windowed_samples);

        let strongest_bin = magnitudes
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(index, _)| index)
            .unwrap();

        println!("Expected frequency: {FREQUENCY} Hz");
        println!("Expected bin: 8");
        println!("Detected bin: {strongest_bin}");

        assert_eq!(strongest_bin, 8);
    }
}
