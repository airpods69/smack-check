use rodio::{OutputStream, Sink, Source};
use std::collections::VecDeque;
use std::fs::File;
use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

const CLAP_THRESHOLD: f32 = 0.3;
const ROLLING_WINDOW_SIZE: usize = 50;
const COOLDOWN_MS: u64 = 500;

struct ClapDetector {
    samples: VecDeque<f32>,
    rolling_avg: f32,
    last_clap_time: Instant,
    cooldown: std::time::Duration,
}

impl ClapDetector {
    fn new() -> Self {
        Self {
            samples: VecDeque::with_capacity(ROLLING_WINDOW_SIZE),
            rolling_avg: 0.0,
            last_clap_time: Instant::now(),
            cooldown: std::time::Duration::from_millis(COOLDOWN_MS),
        }
    }

    fn process_sample(&mut self, sample: f32) -> bool {
        let abs_sample = sample.abs();

        if self.samples.len() >= ROLLING_WINDOW_SIZE {
            let old = self.samples.pop_front().unwrap();
            self.rolling_avg = self.rolling_avg - (old / ROLLING_WINDOW_SIZE as f32);
        }
        self.samples.push_back(abs_sample);
        self.rolling_avg += abs_sample / ROLLING_WINDOW_SIZE as f32;

        let now = Instant::now();
        if abs_sample > CLAP_THRESHOLD
            && abs_sample > self.rolling_avg * 3.0
            && now.duration_since(self.last_clap_time) > self.cooldown
        {
            self.last_clap_time = now;
            return true;
        }
        false
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Loading beep sound...");

    let (_stream, stream_handle) = OutputStream::try_default()?;
    let sink = Sink::try_new(&stream_handle)?;

    let beep_file = File::open("beep.wav")?;
    let beep_source = rodio::Decoder::new(beep_file)?;
    let beep_data: Vec<f32> = beep_source.convert_samples::<f32>().collect();

    println!("Starting audio capture via ffmpeg...");

    let mut child = Command::new("ffmpeg")
        .args([
            "-f", "alsa", "-i", "default", "-ar", "44100", "-ac", "1", "-f", "f32le", "-",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;

    let mut stdout = child.stdout.take().expect("Failed to capture stdout");
    let mut buffer = [0u8; 4096];
    let mut leftover = Vec::new();
    let mut detector = ClapDetector::new();
    let clap_detected = Arc::new(AtomicBool::new(false));
    let clap_detected_clone = clap_detected.clone();

    println!("Listening for claps... Press Ctrl+C to stop.");

    loop {
        let bytes_read = stdout.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }

        let mut data = Vec::new();
        data.extend_from_slice(&leftover);
        data.extend_from_slice(&buffer[..bytes_read]);

        let sample_count = data.len() / 4;
        leftover = data.split_off(sample_count * 4);

        let mut count = 0;
        for chunk in data.chunks_exact(4) {
            let sample = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
            let abs_sample = sample.abs();
            count += 1;
            if count % 1000 == 0 {
                println!(
                    "Sample: {:.4} | Threshold: {:.4} | Rolling avg: {:.4}",
                    abs_sample, CLAP_THRESHOLD, detector.rolling_avg
                );
            }
            if detector.process_sample(sample) {
                clap_detected_clone.store(true, Ordering::SeqCst);
            }
        }

        if clap_detected.load(Ordering::SeqCst) {
            println!("CLAP DETECTED! Playing beep...");
            sink.append(rodio::buffer::SamplesBuffer::new(
                2,
                44100,
                beep_data.clone(),
            ));
            clap_detected.store(false, Ordering::SeqCst);
        }
    }

    Ok(())
}
