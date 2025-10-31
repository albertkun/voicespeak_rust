pub mod cli;
pub mod error;
pub mod tts;
pub mod audio;
pub mod processor;

pub use error::{Error, Result};
pub use processor::ProcessOptions;
