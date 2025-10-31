use crate::audio::AudioPlayer;
use crate::error::Result;
use crate::tts::{PlatformTts, TtsOptions, VoicepeakTts};
use std::fs;
use std::path::{Path, PathBuf};

/// Process a single text input
pub fn process_text(
    text: &str,
    narrator: Option<String>,
    emotion: Option<String>,
    output: Option<String>,
    speed: Option<i32>,
    pitch: Option<i32>,
    silent: bool,
    use_platform_tts: bool,
) -> Result<()> {
    let has_output = output.is_some();
    let output_path = output.unwrap_or_else(|| "output.wav".to_string());

    let opts = TtsOptions {
        narrator,
        emotion,
        output: output_path.clone(),
        speed,
        pitch,
    };

    // Try VOICEPEAK first, fall back to platform TTS
    let tts_result = if use_platform_tts {
        let platform_tts = PlatformTts::new();
        platform_tts.generate_speech(text, &output_path)
    } else {
        match VoicepeakTts::new() {
            Ok(voicepeak) => voicepeak.generate_speech(text, &opts),
            Err(_) => {
                eprintln!("VOICEPEAK not found, falling back to platform TTS");
                let platform_tts = PlatformTts::new();
                platform_tts.generate_speech(text, &output_path)
            }
        }
    };

    tts_result?;

    // Play audio if not in silent mode
    if !silent {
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
pub fn process_directory(
    dir_path: &str,
    narrator: Option<String>,
    emotion: Option<String>,
    output_dir: Option<String>,
    speed: Option<i32>,
    pitch: Option<i32>,
    silent: bool,
    use_platform_tts: bool,
) -> Result<()> {
    let dir = Path::new(dir_path);
    if !dir.is_dir() {
        return Err(crate::error::Error::InvalidParameter(format!(
            "{} is not a directory",
            dir_path
        )));
    }

    // Create output directory if specified
    if let Some(ref out_dir) = output_dir {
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
            let output_path = if let Some(ref out_dir) = output_dir {
                PathBuf::from(out_dir).join(format!("{}.wav", file_name))
            } else {
                path.with_extension("wav")
            };

            println!("Processing: {}", path.display());

            let opts = TtsOptions {
                narrator: narrator.clone(),
                emotion: emotion.clone(),
                output: output_path.to_string_lossy().to_string(),
                speed,
                pitch,
            };

            // Generate speech
            let tts_result = if use_platform_tts {
                let platform_tts = PlatformTts::new();
                platform_tts.generate_speech(&text, &output_path.to_string_lossy())
            } else {
                match VoicepeakTts::new() {
                    Ok(voicepeak) => voicepeak.generate_speech(&text, &opts),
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
            if !silent {
                let player = AudioPlayer::new();
                if let Err(e) = player.play(&output_path.to_string_lossy()) {
                    eprintln!("Error playing {}: {}", output_path.display(), e);
                }
            }
        }
    }

    Ok(())
}
