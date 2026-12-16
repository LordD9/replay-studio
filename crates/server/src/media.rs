use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Instant;

use store::{MediaJob, MediaStep, StepOutput};
use tokio::process::Command;
use tokio::task::JoinHandle;

use crate::api::AppState;

/// A step output may differ from its input by this much before it is refused.
const MAX_DURATION_DRIFT_S: f64 = 1.0;
/// Enough of FFmpeg's stderr to say why it failed, short enough for the UI.
const MAX_REASON_CHARS: usize = 400;

/// The FFmpeg and ffprobe the worker runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ffmpeg {
    ffmpeg: PathBuf,
    ffprobe: PathBuf,
}

impl Ffmpeg {
    /// `ffprobe` is taken from the folder of `ffmpeg`, or from `PATH` when `ffmpeg` is a bare name.
    pub fn new(ffmpeg: impl Into<PathBuf>) -> Self {
        let ffmpeg = ffmpeg.into();
        let name = format!("ffprobe{}", std::env::consts::EXE_SUFFIX);
        let ffprobe = match ffmpeg.parent() {
            Some(dir) if !dir.as_os_str().is_empty() => dir.join(name),
            _ => PathBuf::from(name),
        };
        Self { ffmpeg, ffprobe }
    }

    /// The first line of `ffmpeg -version`.
    pub async fn version(&self) -> Result<String, String> {
        let not_found = || {
            format!(
                "ffmpeg not found at `{}`: set REPLAY_STUDIO_FFMPEG or put ffmpeg on PATH, then restart",
                self.ffmpeg.display()
            )
        };
        let out = Command::new(&self.ffmpeg).arg("-version").stdin(Stdio::null()).output().await;
        match out {
            Ok(out) if out.status.success() => {
                Ok(String::from_utf8_lossy(&out.stdout).lines().next().unwrap_or_default().to_owned())
            }
            _ => Err(not_found()),
        }
    }

    async fn duration_s(&self, file: &Path) -> Result<f64, String> {
        let out = Command::new(&self.ffprobe)
            .args(["-v", "error", "-show_entries", "format=duration", "-of", "default=noprint_wrappers=1:nokey=1"])
            .arg(file)
            .stdin(Stdio::null())
            .kill_on_drop(true)
            .output()
            .await
            .map_err(|e| format!("cannot run ffprobe at `{}`: {e}", self.ffprobe.display()))?;
        let text = String::from_utf8_lossy(&out.stdout);
        match text.trim().parse::<f64>() {
            Ok(d) if out.status.success() && d.is_finite() => Ok(d),
            _ => Err(format!("ffprobe cannot read a duration: {}", last_line(&out.stderr))),
        }
    }

    /// Writes `job.output` from `job.input` and checks it. Leaves the input alone.
    async fn run(&self, job: &MediaJob) -> Result<Done, String> {
        self.version().await?;
        let input_s = self.duration_s(&job.input).await.map_err(|e| format!("input unreadable, {e}"))?;
        let mut cmd = Command::new(&self.ffmpeg);
        cmd.args(["-nostdin", "-y", "-v", "error", "-i"]).arg(&job.input);
        match job.step {
            MediaStep::Cut => cmd.args(["-map", "0:v", "-map", "0:a?", "-c", "copy", "-movflags", "+faststart"]),
            MediaStep::Compress => cmd.args(job.game.encode_profile().ffmpeg_args()),
        };
        let out = cmd
            .arg(&job.output)
            .stdin(Stdio::null())
            .kill_on_drop(true)
            .output()
            .await
            .map_err(|e| format!("cannot run ffmpeg: {e}"))?;
        if !out.status.success() {
            return Err(format!("ffmpeg failed ({}): {}", out.status, last_line(&out.stderr)));
        }
        let output_s = self.duration_s(&job.output).await.map_err(|e| format!("output unreadable, {e}"))?;
        if (output_s - input_s).abs() > MAX_DURATION_DRIFT_S {
            return Err(format!("output lasts {output_s:.2} s but the input {input_s:.2} s"));
        }
        let (input, output) = (job.input.clone(), job.output.clone());
        tokio::task::spawn_blocking(move || {
            let bytes_in = std::fs::metadata(&input)?.len();
            let bytes_out = std::fs::metadata(&output)?.len();
            Ok::<_, std::io::Error>(Done {
                output: StepOutput { sha256: store::hash_file(&output)?, duration_s: output_s },
                bytes_in,
                bytes_out,
            })
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| format!("cannot hash the output: {e}"))
    }
}

struct Done {
    output: StepOutput,
    bytes_in: u64,
    bytes_out: u64,
}

fn last_line(stderr: &[u8]) -> String {
    let text = String::from_utf8_lossy(stderr);
    let line = text.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("no message").trim();
    line.chars().take(MAX_REASON_CHARS).collect()
}

fn step_name(step: MediaStep) -> &'static str {
    match step {
        MediaStep::Cut => "cut",
        MediaStep::Compress => "compress",
    }
}

/// Runs the media steps one at a time, oldest media first, until the runtime stops. Failed steps
/// from a previous run are retried once at start-up. Dropping the task kills a running FFmpeg.
pub fn spawn_media_worker(state: AppState, ffmpeg: Ffmpeg) -> JoinHandle<()> {
    tokio::spawn(async move {
        match ffmpeg.version().await {
            Ok(version) => eprintln!("media worker: {version}"),
            Err(e) => eprintln!("media worker: {e}. Recordings stay raw and playable."),
        }
        if let Err(e) = state.with_store(|s| s.retry_failed_media()).await {
            eprintln!("media worker: cannot reset failed steps: {e:?}");
        }
        loop {
            match state.with_store(|s| s.next_media_job()).await {
                Ok(Some(job)) => {
                    if !process(&state, &ffmpeg, job).await {
                        state.media_ready().notified().await;
                    }
                }
                Ok(None) => state.media_ready().notified().await,
                Err(e) => {
                    eprintln!("media worker: cannot read the queue: {e:?}");
                    state.media_ready().notified().await;
                }
            }
        }
    })
}

/// `false` when the outcome could not be stored, so the caller waits instead of retrying at once.
async fn process(state: &AppState, ffmpeg: &Ffmpeg, job: MediaJob) -> bool {
    let started = Instant::now();
    let (id, step) = (job.sha256.clone(), step_name(job.step));
    let outcome = ffmpeg.run(&job).await;
    let secs = started.elapsed().as_secs_f64();
    let stored = match outcome {
        Ok(done) => {
            eprintln!("media {id}: {step} done, {} bytes in, {} bytes out, {secs:.1} s", done.bytes_in, done.bytes_out);
            state.with_store(move |s| s.finish_media_step(&job, &done.output)).await
        }
        Err(reason) => {
            eprintln!("media {id}: {step} failed after {secs:.1} s: {reason}");
            state.with_store(move |s| s.fail_media_step(&job, &reason)).await
        }
    };
    match stored {
        Ok(()) => true,
        Err(e) => {
            eprintln!("media {id}: cannot store the {step} outcome: {e:?}");
            false
        }
    }
}
