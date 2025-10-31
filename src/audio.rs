use crate::error::{Error, Result};
use rodio::{Decoder, OutputStream, Sink};
use std::fs::File;
use std::io::BufReader;

/// Audio player using rodio
pub struct AudioPlayer;

impl Default for AudioPlayer {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioPlayer {
    pub fn new() -> Self {
        Self
    }

    pub fn play(&self, wav_path: &str) -> Result<()> {
        // Get an output stream handle to the default physical sound device
        let (_stream, stream_handle) = OutputStream::try_default()
            .map_err(|e| Error::RodioError(format!("Failed to get output stream: {}", e)))?;

        // Load the audio file
        let file = File::open(wav_path)
            .map_err(Error::IoError)?;
        let source = Decoder::new(BufReader::new(file))
            .map_err(|e| Error::RodioError(format!("Failed to decode audio: {}", e)))?;

        // Create a sink and play the audio
        let sink = Sink::try_new(&stream_handle)
            .map_err(|e| Error::RodioError(format!("Failed to create sink: {}", e)))?;

        sink.append(source);
        sink.sleep_until_end();

        Ok(())
    }
}
