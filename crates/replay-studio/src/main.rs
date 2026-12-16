use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, about = "Replay Studio: game logs to matches, fights and coaching")]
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
    let result = match Cli::parse().command {
        Command::Parse { log } => parse(&log),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn parse(log: &Path) -> Result<(), String> {
    let bytes = std::fs::read(log).map_err(|e| format!("{}: {e}", log.display()))?;
    let matches = dow4::parse(&String::from_utf8_lossy(&bytes));
    let mut out = std::io::stdout().lock();
    serde_json::to_writer_pretty(&mut out, &matches).map_err(|e| e.to_string())?;
    writeln!(out).map_err(|e| e.to_string())
}
