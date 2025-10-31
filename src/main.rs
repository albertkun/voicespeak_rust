use clap::Parser;
use voicespeak::cli::Args;
use voicespeak::processor::{process_directory, process_text};

fn main() {
    let args = Args::parse();

    // Validate arguments
    if let Err(e) = args.validate() {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }

    // Process based on mode
    let result = if let Some(ref dir) = args.directory {
        process_directory(
            dir,
            args.narrator,
            args.emotion,
            args.output,
            args.speed,
            args.pitch,
            args.silent,
            args.platform_tts,
        )
    } else if let Some(ref text) = args.text {
        process_text(
            text,
            args.narrator,
            args.emotion,
            args.output,
            args.speed,
            args.pitch,
            args.silent,
            args.platform_tts,
        )
    } else {
        eprintln!("Error: Either TEXT or --dir must be provided");
        std::process::exit(1);
    };

    match result {
        Ok(_) => {
            println!("TTS generation completed successfully");
        }
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}
