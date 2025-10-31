# voicespeak_rust

A cross-platform CLI app for system-wide TTS (Text-to-Speech) narration, written in Rust.

This is a Rust rewrite of [vpeak](https://github.com/shinshin86/vpeak), with enhanced cross-platform support and robust error handling.

## Features

- **Cross-platform support**: Works on Linux (Ubuntu/Kubuntu), Windows, and macOS (untested)
- **VOICEPEAK integration**: Use VOICEPEAK for high-quality Japanese TTS (when installed)
- **Platform TTS fallback**: Automatically falls back to native TTS:
  - Linux (Ubuntu/Kubuntu): espeak-ng or espeak
  - Windows: System.Speech (via PowerShell)
  - macOS: say command (untested)
- **Audio playback**: Built-in audio playback using rodio
- **Flexible options**: Control narrator voice, emotion, speed, and pitch
- **Directory processing**: Convert multiple text files to speech at once
- **Robust error handling**: Clear error messages and graceful degradation

## Installation

### Prerequisites

#### Linux (Ubuntu/Kubuntu)
```bash
# Install ALSA development libraries (required for audio)
sudo apt-get install libasound2-dev pkg-config

# Install espeak-ng for platform TTS support (required if you don't have VOICEPEAK)
sudo apt-get install espeak-ng
```

#### Windows
No additional prerequisites needed. PowerShell TTS is built into Windows.

#### macOS (untested)
No additional prerequisites needed. The `say` command is built into macOS.

### Building from source

```bash
# Clone the repository
git clone https://github.com/albertkun/voicespeak_rust.git
cd voicespeak_rust

# Build the project
cargo build --release

# The binary will be in target/release/voicespeak
```

### Installing with cargo

```bash
cargo install --path .
```

## Usage

### Basic Usage

```bash
# Using platform TTS (no VOICEPEAK required)
voicespeak --platform-tts "Hello, world!"

# With VOICEPEAK (if installed)
voicespeak "こんにちは！"
```

### Options

```bash
# Specify narrator (VOICEPEAK only: f1, f2, f3, m1, m2, m3, c)
voicespeak -n f1 "こんにちは"

# Specify emotion (VOICEPEAK only: happy, fun, angry, sad)
voicespeak -n f1 -e happy "こんにちは"

# Control speech speed (50-200)
voicespeak --speed 120 "Hello"

# Control pitch (-300 to 300)
voicespeak --pitch 50 "Hello"

# Save to file without playback
voicespeak --silent -o output.wav "Hello"

# Save to file with playback
voicespeak -o hello.wav "Hello"
```

### Directory Processing

Process all `.txt` files in a directory:

```bash
# Convert all text files in a directory
voicespeak --platform-tts -d ./text-files

# Save to a different directory
voicespeak --platform-tts -d ./text-files -o ./audio-files

# Use VOICEPEAK with specific options
voicespeak -n f1 -e happy -d ./text-files -o ./audio-files
```

### Silent Mode

Generate audio files without playing them:

```bash
# Single file
voicespeak --platform-tts --silent -o output.wav "Hello"

# Directory processing
voicespeak --platform-tts --silent -d ./text-files -o ./audio-files
```

## VOICEPEAK Integration

If you have [VOICEPEAK](https://www.ah-soft.com/voice/6nare/) installed, voicespeak will automatically detect and use it. The default installation paths are:

- **macOS** (untested): `/Applications/voicepeak.app/Contents/MacOS/voicepeak`
- **Windows**: `C:\Program Files\VOICEPEAK\voicepeak.exe`

If VOICEPEAK is not found, the tool will automatically fall back to platform TTS.

### Available Narrators (VOICEPEAK only)
- `f1`: Japanese Female 1
- `f2`: Japanese Female 2
- `f3`: Japanese Female 3
- `m1`: Japanese Male 1
- `m2`: Japanese Male 2
- `m3`: Japanese Male 3
- `c`: Japanese Female Child

### Available Emotions (VOICEPEAK only)
- `happy`: Happy emotion
- `fun`: Fun emotion
- `angry`: Angry emotion
- `sad`: Sad emotion
- Default: Natural (no emotion parameter)

## Platform TTS Details

### Linux - Ubuntu/Kubuntu (espeak-ng/espeak)
The tool uses espeak-ng or espeak for TTS. Install with:
```bash
sudo apt-get install espeak-ng
```

### Windows (System.Speech)
Uses PowerShell with System.Speech.Synthesis for TTS. No installation required.

### macOS (say) - Untested
Uses the built-in `say` command. No installation required. This functionality is present in the code but has not been tested.

## Development

### Running tests

```bash
cargo test
```

### Building for release

```bash
cargo build --release
```

The optimized binary will be in `target/release/voicespeak`.

## Project Structure

```
src/
├── main.rs       # Entry point
├── lib.rs        # Library exports
├── cli.rs        # CLI argument parsing with clap
├── error.rs      # Error types and handling
├── tts.rs        # TTS engines (VOICEPEAK and platform TTS)
├── audio.rs      # Audio playback with rodio
└── processor.rs  # Text and directory processing logic
```

## License

MIT

## Credits

This is a Rust rewrite of [vpeak](https://github.com/shinshin86/vpeak) by [Yuki Shindo](https://shinshin86.com/en).

