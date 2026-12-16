use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    version,
    about = "Replay Studio: game logs to matches, fights and coaching"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Parse a Dawn of War IV Player.log and print its matches as JSON.
    Parse { log: PathBuf },
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Parse { log } => {
            let bytes = match std::fs::read(&log) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("{}: {e}", log.display());
                    return ExitCode::FAILURE;
                }
            };
            let matches = dow4::parse(&String::from_utf8_lossy(&bytes));
            println!(
                "{}",
                serde_json::to_string_pretty(&matches).expect("Match is always serializable")
            );
            ExitCode::SUCCESS
        }
    }
}
