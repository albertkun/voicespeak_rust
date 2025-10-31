use crate::error::{Error, Result};
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Command;

/// Narrator voice mappings
fn get_narrator_map() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();
    map.insert("f1", "Japanese Female 1");
    map.insert("f2", "Japanese Female 2");
    map.insert("f3", "Japanese Female 3");
    map.insert("m1", "Japanese Male 1");
    map.insert("m2", "Japanese Male 2");
    map.insert("m3", "Japanese Male 3");
    map.insert("c", "Japanese Female Child");
    map
}

/// Emotion mappings
fn get_emotion_map() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();
    map.insert("happy", "happy=100");
    map.insert("fun", "fun=100");
    map.insert("angry", "angry=100");
    map.insert("sad", "sad=100");
    map
}

/// TTS options
#[derive(Clone, Debug)]
pub struct TtsOptions {
    pub narrator: Option<String>,
    pub emotion: Option<String>,
    pub output: String,
    pub speed: Option<i32>,
    pub pitch: Option<i32>,
}

/// VOICEPEAK TTS engine
pub struct VoicepeakTts {
    executable_path: PathBuf,
}

impl VoicepeakTts {
    pub fn new() -> Result<Self> {
        let path = Self::find_voicepeak_path()?;
        Ok(Self {
            executable_path: path,
        })
    }

    fn find_voicepeak_path() -> Result<PathBuf> {
        #[cfg(target_os = "macos")]
        {
            let path = PathBuf::from("/Applications/voicepeak.app/Contents/MacOS/voicepeak");
            if path.exists() {
                return Ok(path);
            }
        }

        #[cfg(target_os = "windows")]
        {
            let path = PathBuf::from(r"C:\Program Files\VOICEPEAK\voicepeak.exe");
            if path.exists() {
                return Ok(path);
            }
        }

        Err(Error::VoicepeakError(
            "VOICEPEAK executable not found".to_string(),
        ))
    }

    pub fn generate_speech(&self, text: &str, opts: &TtsOptions) -> Result<()> {
        let mut args = Vec::new();

        // Add narrator
        if let Some(ref narrator) = opts.narrator {
            let narrator_map = get_narrator_map();
            if let Some(narrator_name) = narrator_map.get(narrator.as_str()) {
                args.push("--narrator".to_string());
                args.push(narrator_name.to_string());
            } else {
                return Err(Error::InvalidParameter(format!(
                    "Invalid narrator: {}",
                    narrator
                )));
            }
        }

        // Add emotion
        if let Some(ref emotion) = opts.emotion {
            let emotion_map = get_emotion_map();
            if let Some(emotion_val) = emotion_map.get(emotion.as_str()) {
                args.push("--emotion".to_string());
                args.push(emotion_val.to_string());
            } else {
                return Err(Error::InvalidParameter(format!(
                    "Invalid emotion: {}",
                    emotion
                )));
            }
        }

        // Add output
        args.push("-o".to_string());
        args.push(opts.output.clone());

        // Add text
        args.push("-s".to_string());
        args.push(text.to_string());

        // Add speed
        if let Some(speed) = opts.speed {
            args.push("--speed".to_string());
            args.push(speed.to_string());
        }

        // Add pitch
        if let Some(pitch) = opts.pitch {
            args.push("--pitch".to_string());
            args.push(pitch.to_string());
        }

        // Execute VOICEPEAK
        let output = Command::new(&self.executable_path)
            .args(&args)
            .output()
            .map_err(|e| Error::VoicepeakError(format!("Failed to execute VOICEPEAK: {}", e)))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(Error::VoicepeakError(format!(
                "VOICEPEAK command failed: {}",
                stderr
            )));
        }

        Ok(())
    }
}

/// Platform TTS fallback
pub struct PlatformTts;

impl Default for PlatformTts {
    fn default() -> Self {
        Self::new()
    }
}

impl PlatformTts {
    pub fn new() -> Self {
        Self
    }

    pub fn generate_speech(&self, text: &str, output_path: &str) -> Result<()> {
        #[cfg(target_os = "linux")]
        {
            self.linux_tts(text, output_path)
        }

        #[cfg(target_os = "windows")]
        {
            self.windows_tts(text, output_path)
        }

        #[cfg(target_os = "macos")]
        {
            self.macos_tts(text, output_path)
        }

        #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
        {
            Err(Error::UnsupportedPlatform(
                "Platform TTS not supported on this OS".to_string(),
            ))
        }
    }

    #[cfg(target_os = "linux")]
    fn linux_tts(&self, text: &str, output_path: &str) -> Result<()> {
        // Try espeak-ng first, then fall back to espeak
        let espeak_cmd = if Command::new("espeak-ng").arg("--version").output().is_ok() {
            "espeak-ng"
        } else if Command::new("espeak").arg("--version").output().is_ok() {
            "espeak"
        } else {
            return Err(Error::TtsError(
                "Neither espeak-ng nor espeak found. Please install one of them.".to_string(),
            ));
        };

        let output = Command::new(espeak_cmd)
            .arg("-w")
            .arg(output_path)
            .arg(text)
            .output()
            .map_err(|e| Error::TtsError(format!("Failed to execute {}: {}", espeak_cmd, e)))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(Error::TtsError(format!("{} failed: {}", espeak_cmd, stderr)));
        }

        Ok(())
    }

    #[cfg(target_os = "macos")]
    fn macos_tts(&self, text: &str, output_path: &str) -> Result<()> {
        // Use 'say' command on macOS
        let output = Command::new("say")
            .arg("-o")
            .arg(output_path)
            .arg("--data-format=LEF32@22050")
            .arg(text)
            .output()
            .map_err(|e| Error::TtsError(format!("Failed to execute 'say': {}", e)))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(Error::TtsError(format!("'say' command failed: {}", stderr)));
        }

        // Convert AIFF to WAV using afconvert
        let output_pathbuf = std::path::Path::new(output_path);
        let aiff_path = output_pathbuf.with_extension("aiff");
        std::fs::rename(output_path, &aiff_path)?;

        let output = Command::new("afconvert")
            .arg("-f")
            .arg("WAVE")
            .arg("-d")
            .arg("LEI16@22050")
            .arg(&aiff_path)
            .arg(output_path)
            .output()
            .map_err(|e| Error::TtsError(format!("Failed to execute 'afconvert': {}", e)))?;

        // Clean up AIFF file
        let _ = std::fs::remove_file(&aiff_path);

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(Error::TtsError(format!(
                "'afconvert' command failed: {}",
                stderr
            )));
        }

        Ok(())
    }

    #[cfg(target_os = "windows")]
    fn windows_tts(&self, text: &str, output_path: &str) -> Result<()> {
        // Use PowerShell with System.Speech for Windows TTS
        let ps_script = format!(
            r#"
Add-Type -AssemblyName System.Speech
$synth = New-Object System.Speech.Synthesis.SpeechSynthesizer
$synth.SetOutputToWaveFile('{}')
$synth.Speak('{}')
$synth.Dispose()
"#,
            output_path.replace('\\', "\\\\"),
            text.replace('\'', "''")
        );

        let output = Command::new("powershell")
            .arg("-Command")
            .arg(&ps_script)
            .output()
            .map_err(|e| Error::TtsError(format!("Failed to execute PowerShell: {}", e)))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(Error::TtsError(format!("PowerShell TTS failed: {}", stderr)));
        }

        Ok(())
    }
}
