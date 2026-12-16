use std::env::{self, VarError};
use std::io::Write;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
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
    /// Serve the ingest API, the read API and MCP over HTTP. Set REPLAY_STUDIO_TOKEN to require a bearer token.
    Serve {
        #[arg(long)]
        data_dir: PathBuf,
        #[arg(long, default_value = "127.0.0.1:17420")]
        listen: SocketAddr,
    },
}

fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Command::Parse { log } => parse(&log),
        Command::Serve { data_dir, listen } => serve(data_dir, listen),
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

fn serve(data_dir: PathBuf, listen: SocketAddr) -> Result<(), String> {
    let token = match env::var("REPLAY_STUDIO_TOKEN") {
        Ok(token) if !token.is_empty() => Some(token),
        Ok(_) | Err(VarError::NotPresent) => None,
        Err(VarError::NotUnicode(_)) => return Err("REPLAY_STUDIO_TOKEN is not valid UTF-8".to_owned()),
    };
    let ffmpeg = server::Ffmpeg::new(
        env::var_os("REPLAY_STUDIO_FFMPEG").filter(|path| !path.is_empty()).unwrap_or_else(|| "ffmpeg".into()),
    );
    let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build().map_err(|e| e.to_string())?;
    runtime.block_on(server::serve(server::Config { data_dir, listen, token, ffmpeg })).map_err(|e| e.to_string())
}
