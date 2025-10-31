use clap::Parser;

/// VOICESPEAK CLI - Cross-platform TTS narration tool
#[derive(Parser, Debug)]
#[command(name = "voicespeak")]
#[command(about = "A cross-platform CLI app for system-wide TTS narration", long_about = None)]
pub struct Args {
    /// Text to convert to speech
    #[arg(value_name = "TEXT")]
    pub text: Option<String>,

    /// Directory to read text files from
    #[arg(short = 'd', long = "dir", value_name = "DIR")]
    pub directory: Option<String>,

    /// Output file path (or directory if processing multiple files)
    #[arg(short = 'o', long = "output", value_name = "PATH")]
    pub output: Option<String>,

    /// Narrator voice (f1, f2, f3, m1, m2, m3, c)
    #[arg(short = 'n', long = "narrator", value_name = "VOICE")]
    pub narrator: Option<String>,

    /// Emotion (happy, fun, angry, sad, natural)
    #[arg(short = 'e', long = "emotion", value_name = "EMOTION")]
    pub emotion: Option<String>,

    /// Speech speed (50-200)
    #[arg(long = "speed", value_name = "SPEED")]
    pub speed: Option<i32>,

    /// Pitch adjustment (-300 to 300)
    #[arg(long = "pitch", value_name = "PITCH")]
    pub pitch: Option<i32>,

    /// Silent mode (no audio playback)
    #[arg(long = "silent")]
    pub silent: bool,

    /// Use platform TTS instead of VOICEPEAK
    #[arg(long = "platform-tts")]
    pub platform_tts: bool,
}

impl Args {
    pub fn validate(&self) -> Result<(), String> {
        if self.text.is_none() && self.directory.is_none() {
            return Err("Either TEXT or --dir must be provided".to_string());
        }

        if let Some(speed) = self.speed {
            if !(50..=200).contains(&speed) {
                return Err(format!("Speed must be between 50 and 200, got {}", speed));
            }
        }

        if let Some(pitch) = self.pitch {
            if !(-300..=300).contains(&pitch) {
                return Err(format!("Pitch must be between -300 and 300, got {}", pitch));
            }
        }

        Ok(())
    }
}
