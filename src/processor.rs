use crate::audio::AudioPlayer;
use crate::error::Result;
use crate::tts::{PlatformTts, TtsOptions, VoicepeakTts};
use std::fs;
use std::path::{Path, PathBuf};

/// Options for processing TTS
#[derive(Clone)]
pub struct ProcessOptions {
    pub narrator: Option<String>,
    pub emotion: Option<String>,
    pub output: Option<String>,
    pub speed: Option<i32>,
    pub pitch: Option<i32>,
    pub silent: bool,
    pub use_platform_tts: bool,
}

/// Process a single text input
pub fn process_text(text: &str, opts: &ProcessOptions) -> Result<()> {
    let has_output = opts.output.is_some();
    let output_path = opts
        .output
        .clone()
        .unwrap_or_else(|| "output.wav".to_string());

    let tts_opts = TtsOptions {
        narrator: opts.narrator.clone(),
        emotion: opts.emotion.clone(),
        output: output_path.clone(),
        speed: opts.speed,
        pitch: opts.pitch,
    };

    // Try VOICEPEAK first, fall back to platform TTS
    let tts_result = if opts.use_platform_tts {
        let platform_tts = PlatformTts::new();
        platform_tts.generate_speech(text, &output_path)
    } else {
        match VoicepeakTts::new() {
            Ok(voicepeak) => voicepeak.generate_speech(text, &tts_opts),
            Err(_) => {
                eprintln!("VOICEPEAK not found, falling back to platform TTS");
                let platform_tts = PlatformTts::new();
                platform_tts.generate_speech(text, &output_path)
            }
        }
    };

    tts_result?;

    // Play audio if not in silent mode
    if !opts.silent {
        let player = AudioPlayer::new();
        player.play(&output_path)?;

        // Clean up temporary file if output was not explicitly specified
        if !has_output {
            let _ = fs::remove_file(&output_path);
        }
    }

    Ok(())
}

/// Process all text files in a directory
pub fn process_directory(dir_path: &str, opts: &ProcessOptions) -> Result<()> {
    let dir = Path::new(dir_path);
    if !dir.is_dir() {
        return Err(crate::error::Error::InvalidParameter(format!(
            "{} is not a directory",
            dir_path
        )));
    }

    // Create output directory if specified
    if let Some(ref out_dir) = opts.output {
        fs::create_dir_all(out_dir)?;
    }

    // Read all .txt files in the directory
    let entries = fs::read_dir(dir)?;

    for entry in entries {
        let entry = entry?;
        let path = entry.path();

        if path.is_file() && path.extension().and_then(|s| s.to_str()) == Some("txt") {
            let file_name = path
                .file_stem()
                .and_then(|s| s.to_str())
                .ok_or_else(|| {
                    crate::error::Error::InvalidParameter(format!(
                        "Invalid filename: {}",
                        path.display()
                    ))
                })?;
            let text = fs::read_to_string(&path)?;

            // Determine output path
            let output_path = if let Some(ref out_dir) = opts.output {
                PathBuf::from(out_dir).join(format!("{}.wav", file_name))
            } else {
                path.with_extension("wav")
            };

            println!("Processing: {}", path.display());

            let tts_opts = TtsOptions {
                narrator: opts.narrator.clone(),
                emotion: opts.emotion.clone(),
                output: output_path.to_string_lossy().to_string(),
                speed: opts.speed,
                pitch: opts.pitch,
            };

            // Generate speech
            let tts_result = if opts.use_platform_tts {
                let platform_tts = PlatformTts::new();
                platform_tts.generate_speech(&text, &output_path.to_string_lossy())
            } else {
                match VoicepeakTts::new() {
                    Ok(voicepeak) => voicepeak.generate_speech(&text, &tts_opts),
                    Err(_) => {
                        eprintln!("VOICEPEAK not found, falling back to platform TTS");
                        let platform_tts = PlatformTts::new();
                        platform_tts.generate_speech(&text, &output_path.to_string_lossy())
                    }
                }
            };

            if let Err(e) = tts_result {
                eprintln!("Error processing {}: {}", path.display(), e);
                continue;
            }

            // Play audio if not in silent mode
            if !opts.silent {
                let player = AudioPlayer::new();
                if let Err(e) = player.play(&output_path.to_string_lossy()) {
                    eprintln!("Error playing {}: {}", output_path.display(), e);
                }
            }
        }
    }

    Ok(())
}
