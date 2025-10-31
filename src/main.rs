use clap::Parser;
use voicespeak::cli::Args;
use voicespeak::processor::{process_directory, process_text, ProcessOptions};

fn main() {
    let args = Args::parse();

    // Validate arguments
    if let Err(e) = args.validate() {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }

    // Create process options
    let opts = ProcessOptions {
        narrator: args.narrator,
        emotion: args.emotion,
        output: args.output,
        speed: args.speed,
        pitch: args.pitch,
        silent: args.silent,
        use_platform_tts: args.platform_tts,
    };

    // Process based on mode
    let result = if let Some(ref dir) = args.directory {
        process_directory(dir, &opts)
    } else if let Some(ref text) = args.text {
        process_text(text, &opts)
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
