# Clap Detector

A Rust application that detects claps via microphone and plays a censored sound when detected.
This project was made for the people who say that only macs can do this. No, engineers can do it as long as they know their tools. ;)

**Demo video:** [Demo Video](https://github.com/airpods69/smack-check/blob/master/video_2026-03-15_17-08-59.mp4)

## Prerequisites

- **Rust** (https://rustup.rs/)
- **FFmpeg** (for audio capture)
- **ALSA development libraries**

### Install Dependencies

**Fedora/RHEL:**
```bash
sudo dnf install alsa-lib-devel ffmpeg
```

**Debian/Ubuntu:**
```bash
sudo apt-get install libasound2-dev ffmpeg
```

## Setup

1. Clone the repository:
```bash
cd smack-detector
```

2. Build the project:
```bash
cargo build
```

## Usage

Run the detector:
```bash
cargo run
```

The program will:
1. Load the beep sound (`beep.wav`)
2. Start capturing audio from your default microphone
3. Listen for claps and play a beep when detected

Press `Ctrl+C` to stop.

## How It Works

1. **Audio Capture**: Uses FFmpeg to capture audio from the microphone via ALSA, outputting raw float32 samples at 44100Hz.

2. **Clap Detection**: A simple algorithm that monitors audio amplitude:
   - Maintains a rolling average of recent samples
   - When a sample exceeds the threshold (0.3) AND is significantly higher than the rolling average (3x), it's detected as a clap
   - Includes a 500ms cooldown to prevent multiple triggers

3. **Playback**: When a clap is detected, plays `beep.wav` (a 1kHz beep, 200ms) using the rodio library.

## Configuration

Edit `src/main.rs` to adjust sensitivity:

```rust
const CLAP_THRESHOLD: f32 = 0.3;      // Minimum amplitude to consider
const ROLLING_WINDOW_SIZE: usize = 50; // Samples to average
const COOLDOWN_MS: u64 = 500;           // Milliseconds between detections
```

## Creating a Custom Beep

The included `beep.wav` was created with:
```bash
ffmpeg -f lavfi -i "sine=frequency=1000:duration=0.2" -ar 44100 -ac 2 beep.wav -y
```

Modify the frequency or duration as needed.
