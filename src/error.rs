use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("VOICEPEAK command failed: {0}")]
    VoicepeakError(String),

    #[error("Audio playback failed: {0}")]
    AudioPlaybackError(String),

    #[error("TTS generation failed: {0}")]
    TtsError(String),

    #[error("File I/O error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Invalid parameter: {0}")]
    InvalidParameter(String),

    #[error("Platform not supported: {0}")]
    UnsupportedPlatform(String),

    #[error("Rodio error: {0}")]
    RodioError(String),
}

pub type Result<T> = std::result::Result<T, Error>;
