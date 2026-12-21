use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::Value;
use store::{MediaJob, MediaStep, RetentionCut, RetentionJob, RetentionOutput, Sha256Hex, StepOutput, Trim, WorkKind};
use studio::{Game, VideoStream};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::api::AppState;
use crate::worker::{RunningStep, WorkerStatus};

/// A step output may differ from its input by this much before it is refused.
const MAX_DURATION_DRIFT_S: f64 = 1.0;
/// A match window shorter than this inside the recording is a wrong offset, not a match.
const MIN_TRIM_S: f64 = 1.0;
/// Ages move on without any upload, so the worker looks for retention work at least this often.
const PASS_INTERVAL: Duration = Duration::from_secs(60 * 60);
/// Width of a thumbnail of a removed fight.
const THUMBNAIL_WIDTH: u32 = 480;
/// Enough of FFmpeg's stderr to say why it failed, short enough for the UI.
const MAX_REASON_CHARS: usize = 400;
/// `CREATE_NO_WINDOW`, so `ffmpeg` and `ffprobe` open no console window over the Windows app.
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[cfg(windows)]
fn command(program: &Path) -> Command {
    let mut cmd = Command::new(program);
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

#[cfg(not(windows))]
fn command(program: &Path) -> Command {
    Command::new(program)
}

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
        let out = command(&self.ffmpeg).arg("-version").stdin(Stdio::null()).output().await;
        match out {
            Ok(out) if out.status.success() => {
                Ok(String::from_utf8_lossy(&out.stdout).lines().next().unwrap_or_default().to_owned())
            }
            _ => Err(not_found()),
        }
    }

    /// A JPEG of the frame at `video_s` of `input`, at most `max_width` pixels wide. `None` when `input`
    /// ends before `video_s`.
    pub async fn frame(&self, input: &Path, video_s: f64, filter: &str) -> Result<Option<Vec<u8>>, String> {
        let out = command(&self.ffmpeg)
            .args(["-nostdin", "-v", "error", "-ss"])
            .arg(format!("{video_s:.3}"))
            .arg("-i")
            .arg(input)
            .args(["-frames:v", "1", "-vf"])
            .arg(filter)
            .args(["-q:v", "4", "-f", "image2pipe", "-c:v", "mjpeg", "pipe:1"])
            .stdin(Stdio::null())
            .kill_on_drop(true)
            .output()
            .await
            .map_err(|e| format!("cannot run ffmpeg at `{}`: {e}", self.ffmpeg.display()))?;
        // FFmpeg 7 and later fail with "received no packets" on a seek past the end, older ones write nothing.
        let past_end = String::from_utf8_lossy(&out.stderr).contains("received no packets");
        if !out.status.success() && !past_end {
            return Err(format!("ffmpeg failed ({}): {}", out.status, last_line(&out.stderr)));
        }
        Ok((out.status.success() && !out.stdout.is_empty()).then_some(out.stdout))
    }

    async fn probe(&self, file: &Path) -> Result<Probe, String> {
        let out = command(&self.ffprobe)
            .args(["-v", "error", "-select_streams", "v:0", "-of", "json", "-show_entries"])
            .arg("stream=codec_name,width,height,avg_frame_rate,bit_rate:format=duration,bit_rate")
            .arg(file)
            .stdin(Stdio::null())
            .kill_on_drop(true)
            .output()
            .await
            .map_err(|e| format!("cannot run ffprobe at `{}`: {e}", self.ffprobe.display()))?;
        match out.status.success().then(|| Probe::parse(&out.stdout)).flatten() {
            Some(probe) => Ok(probe),
            None => Err(format!("ffprobe cannot read a video: {}", last_line(&out.stderr))),
        }
    }

    async fn has_audio(&self, file: &Path) -> Result<bool, String> {
        let out = command(&self.ffprobe)
            .args(["-v", "error", "-select_streams", "a", "-show_entries", "stream=index", "-of", "csv=p=0"])
            .arg(file)
            .stdin(Stdio::null())
            .kill_on_drop(true)
            .output()
            .await
            .map_err(|e| format!("cannot run ffprobe at `{}`: {e}", self.ffprobe.display()))?;
        if !out.status.success() {
            return Err(format!("ffprobe cannot read the streams: {}", last_line(&out.stderr)));
        }
        Ok(!out.stdout.trim_ascii().is_empty())
    }

    /// `report` turns FFmpeg's progress into a share of `expected_s` of output.
    async fn ffmpeg(&self, args: Vec<String>, output: &Path, report: Option<Report<'_>>) -> Result<(), String> {
        let mut cmd = command(&self.ffmpeg);
        cmd.args(["-nostdin", "-y", "-v", "error"]);
        if report.is_some() {
            cmd.args(PROGRESS_ARGS);
        }
        cmd.args(args).arg(output);
        let out = run_reporting(cmd, report).await.map_err(|e| format!("cannot run ffmpeg: {e}"))?;
        if out.status.success() {
            Ok(())
        } else {
            Err(format!("ffmpeg failed ({}): {}", out.status, last_line(&out.stderr)))
        }
    }

    /// Decodes every video and audio frame of `file` and throws them away. Fails on the first decode error.
    async fn decode(&self, file: &Path, report: Report<'_>) -> Result<(), String> {
        let mut cmd = command(&self.ffmpeg);
        cmd.args(["-nostdin", "-v", "error", "-xerror"]).args(PROGRESS_ARGS);
        cmd.arg("-i").arg(file).args(["-map", "0:v:0", "-map", "0:a?", "-f", "null", "-"]);
        let out = run_reporting(cmd, Some(report)).await.map_err(|e| format!("cannot run ffmpeg: {e}"))?;
        if out.status.success() {
            Ok(())
        } else {
            Err(format!("output does not decode ({}): {}", out.status, last_line(&out.stderr)))
        }
    }

    /// Writes the thumbnails and the thinned file of `job`, and checks them. Leaves the input alone.
    async fn retain(&self, job: &RetentionJob, worker: &WorkerStatus) -> Result<RetentionOutput, String> {
        if !job.thumbnails.is_empty() || matches!(job.cut, RetentionCut::Thin { .. }) {
            self.version().await?;
        }
        let mut thumbnails = Vec::with_capacity(job.thumbnails.len());
        for shot in &job.thumbnails {
            let mut args = vec!["-ss".to_owned(), format!("{:.3}", shot.video_s), "-i".to_owned()];
            args.push(job.input.display().to_string());
            args.extend(["-frames:v", "1", "-q:v", "4", "-vf"].map(str::to_owned));
            args.push(format!("scale=w={THUMBNAIL_WIDTH}:h=-2"));
            self.ffmpeg(args, &shot.output, None)
                .await
                .map_err(|e| format!("thumbnail at {:.0} s: {e}", shot.match_s))?;
            thumbnails.push((shot.match_s, hash(shot.output.clone()).await?));
        }
        let RetentionCut::Thin { segments, output, .. } = &job.cut else {
            return Ok(RetentionOutput { thinned: None, thumbnails });
        };
        let audio = self.has_audio(&job.input).await.map_err(|e| format!("input unreadable, {e}"))?;
        let profile = job.game.encode_profile();
        let mut args = vec!["-i".to_owned(), job.input.display().to_string(), "-filter_complex".to_owned()];
        args.push(thin_graph(segments, audio, &profile.scale_filter()));
        args.extend(["-map", "[v]"].map(str::to_owned));
        if audio {
            args.extend(["-map", "[a]"].map(str::to_owned));
        }
        args.extend(profile.encoder_args());
        let expected_s: f64 = segments.iter().map(|(start, end)| end - start).sum();
        let report = Report::new(expected_s, worker);
        self.ffmpeg(args, output, Some(report.between(0.0, ENCODE_SHARE))).await?;
        let Probe { duration_s, video } = self.probe(output).await.map_err(|e| format!("output unreadable, {e}"))?;
        if (duration_s - expected_s).abs() > MAX_DURATION_DRIFT_S {
            return Err(format!("output lasts {duration_s:.2} s but the kept spans {expected_s:.2} s"));
        }
        self.decode(output, report.between(ENCODE_SHARE, 1.0)).await?;
        let sha256 = hash(output.clone()).await?;
        Ok(RetentionOutput { thinned: Some(StepOutput { sha256, duration_s, video }), thumbnails })
    }

    /// Writes `job.output` from `job.input` and checks it. Leaves the input alone.
    async fn run(&self, job: &MediaJob, worker: &WorkerStatus) -> Result<Done, String> {
        self.version().await?;
        let input_s = self.probe(&job.input).await.map_err(|e| format!("input unreadable, {e}"))?.duration_s;
        let mut cmd = command(&self.ffmpeg);
        cmd.args(["-nostdin", "-y", "-v", "error"]).args(PROGRESS_ARGS);
        let expected_s = match job.trim {
            Some(Trim { start_s, end_s }) => {
                cmd.args(["-ss", &format!("{start_s:.3}"), "-t", &format!("{:.3}", end_s - start_s)]);
                let expected_s = end_s.min(input_s) - start_s;
                if expected_s < MIN_TRIM_S {
                    return Err(format!(
                        "the match window, {start_s:.0} s to {end_s:.0} s, is outside the recording, which lasts {input_s:.0} s"
                    ));
                }
                expected_s
            }
            None => input_s,
        };
        cmd.arg("-i").arg(&job.input);
        match job.step {
            MediaStep::Cut => cmd.args(["-map", "0:v", "-map", "0:a?", "-c", "copy", "-movflags", "+faststart"]),
            MediaStep::Compress => cmd.args(job.game.encode_profile().ffmpeg_args()),
        };
        cmd.arg(&job.output);
        let reencodes = job.step == MediaStep::Compress;
        let report = Report::new(expected_s, worker);
        let report = if reencodes { report.between(0.0, ENCODE_SHARE) } else { report };
        let out = run_reporting(cmd, Some(report)).await.map_err(|e| format!("cannot run ffmpeg: {e}"))?;
        if !out.status.success() {
            return Err(format!("ffmpeg failed ({}): {}", out.status, last_line(&out.stderr)));
        }
        let Probe { duration_s: output_s, video } =
            self.probe(&job.output).await.map_err(|e| format!("output unreadable, {e}"))?;
        if (output_s - expected_s).abs() > MAX_DURATION_DRIFT_S {
            return Err(format!("output lasts {output_s:.2} s but should last {expected_s:.2} s"));
        }
        if reencodes {
            self.decode(&job.output, report.between(ENCODE_SHARE, 1.0)).await?;
        }
        let (input, output) = (job.input.clone(), job.output.clone());
        tokio::task::spawn_blocking(move || {
            let bytes_in = std::fs::metadata(&input)?.len();
            let bytes_out = std::fs::metadata(&output)?.len();
            Ok::<_, std::io::Error>(Done {
                output: StepOutput { sha256: store::hash_file(&output)?, duration_s: output_s, video },
                bytes_in,
                bytes_out,
            })
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| format!("cannot hash the output: {e}"))
    }
}

/// Where a step reports how far FFmpeg got, for an output of `expected_s` seconds. The share it reports
/// goes from `from` to `to` of the step, so the phases of one step add up to a single bar.
#[derive(Clone, Copy)]
struct Report<'a> {
    expected_s: f64,
    worker: &'a WorkerStatus,
    from: f64,
    to: f64,
}

/// Share of a re-encoding step taken by writing its output. The full decode that checks it takes the rest.
const ENCODE_SHARE: f64 = 0.8;

impl<'a> Report<'a> {
    fn new(expected_s: f64, worker: &'a WorkerStatus) -> Self {
        Self { expected_s, worker, from: 0.0, to: 1.0 }
    }

    /// The same report, squeezed into the part of the step from `from` to `to`.
    fn between(self, from: f64, to: f64) -> Self {
        Self { from, to, ..self }
    }
}

/// Global options, so they go before the output file: FFmpeg ignores options that trail it.
const PROGRESS_ARGS: [&str; 3] = ["-progress", "pipe:1", "-nostats"];

/// Runs `cmd` to its end. With `report`, `cmd` carries [`PROGRESS_ARGS`] and its stdout is read as it comes.
async fn run_reporting(mut cmd: Command, report: Option<Report<'_>>) -> std::io::Result<std::process::Output> {
    let stdout = if report.is_some() { Stdio::piped() } else { Stdio::null() };
    cmd.stdin(Stdio::null()).stdout(stdout).stderr(Stdio::piped()).kill_on_drop(true);
    let mut child = cmd.spawn()?;
    let stdout = child.stdout.take();
    let read = async {
        let (Some(stdout), Some(report)) = (stdout, report) else { return };
        let mut lines = BufReader::new(stdout).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            if let Some(share) = progress_share(&line, report.expected_s) {
                report.worker.progress(report.from + share * (report.to - report.from));
            }
        }
    };
    let (output, ()) = tokio::join!(child.wait_with_output(), read);
    output
}

/// Share of the output written, from a line of `ffmpeg -progress`.
fn progress_share(line: &str, expected_s: f64) -> Option<f64> {
    let written_us: f64 = line.strip_prefix("out_time_us=")?.trim().parse().ok()?;
    (expected_s > 0.0).then(|| (written_us / 1e6 / expected_s).clamp(0.0, 1.0))
}

/// Trims each segment from the input, joins them, then scales like the `Compressed` step.
fn thin_graph(segments: &[(f64, f64)], audio: bool, scale: &str) -> String {
    let mut graph = String::new();
    let mut joined = String::new();
    for (n, (start, end)) in segments.iter().enumerate() {
        let _ = write!(graph, "[0:v]trim=start={start:.3}:end={end:.3},setpts=PTS-STARTPTS[v{n}];");
        let _ = write!(joined, "[v{n}]");
        if audio {
            let _ = write!(graph, "[0:a]atrim=start={start:.3}:end={end:.3},asetpts=PTS-STARTPTS[a{n}];");
            let _ = write!(joined, "[a{n}]");
        }
    }
    let (streams, audio_out) = if audio { ("a=1", "[a]") } else { ("a=0", "") };
    let _ = write!(graph, "{joined}concat=n={}:v=1:{streams}[joined]{audio_out};[joined]{scale}[v]", segments.len());
    graph
}

async fn hash(file: PathBuf) -> Result<store::Sha256Hex, String> {
    tokio::task::spawn_blocking(move || store::hash_file(&file))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| format!("cannot hash an output: {e}"))
}

/// Holds the worker while the game runs, in all-in-one mode. A server alone is always idle.
#[derive(Debug, Clone)]
pub struct Gate(Option<watch::Receiver<bool>>);

impl Gate {
    pub fn open() -> Self {
        Self(None)
    }

    /// `game_running` is true while the game process runs.
    pub fn game_running(game_running: watch::Receiver<bool>) -> Self {
        Self(Some(game_running))
    }

    /// Whether the game runs now, so [`Gate::idle`] would wait.
    fn holds(&self) -> bool {
        self.0.as_ref().is_some_and(|rx| *rx.borrow())
    }

    /// A closed channel counts as idle, so a stopped agent never holds the worker.
    async fn idle(&mut self) {
        if let Some(rx) = &mut self.0 {
            let _ = rx.wait_for(|running| !running).await;
        }
    }

    async fn busy(&mut self) {
        let running = match &mut self.0 {
            Some(rx) => rx.wait_for(|running| *running).await.is_ok(),
            None => false,
        };
        if !running {
            std::future::pending::<()>().await;
        }
    }
}

struct Probe {
    duration_s: f64,
    video: VideoStream,
}

impl Probe {
    /// From `ffprobe -of json`. Every number but the dimensions comes as a string.
    fn parse(json: &[u8]) -> Option<Self> {
        let v: Value = serde_json::from_slice(json).ok()?;
        let bits = |v: &Value| v.as_str()?.parse::<u64>().ok();
        let stream = &v["streams"][0];
        let (num, den) = stream["avg_frame_rate"].as_str()?.split_once('/')?;
        let fps = num.parse::<f64>().ok()? / den.parse::<f64>().ok()?;
        let duration_s = v["format"]["duration"].as_str()?.parse::<f64>().ok()?;
        Some(Self {
            duration_s: Some(duration_s).filter(|d| d.is_finite())?,
            video: VideoStream {
                codec: stream["codec_name"].as_str()?.to_owned(),
                fps: Some(fps).filter(|f| f.is_finite() && *f > 0.0)?,
                bitrate_bps: bits(&stream["bit_rate"]).or_else(|| bits(&v["format"]["bit_rate"]))?,
                width: u32::try_from(stream["width"].as_u64()?).ok()?,
                height: u32::try_from(stream["height"].as_u64()?).ok()?,
            },
        })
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

/// Runs the media steps one at a time, oldest media first, then the retention steps, until the runtime
/// stops. Failed steps from a previous run are retried once at start-up. While `gate` says the game
/// runs nothing starts, and a running step is stopped and its output dropped. Dropping the task kills a
/// running FFmpeg.
pub fn spawn_media_worker(state: AppState, ffmpeg: Ffmpeg, mut gate: Gate) -> JoinHandle<()> {
    tokio::spawn(async move {
        match ffmpeg.version().await {
            Ok(version) => eprintln!("media worker: {version}"),
            Err(e) => eprintln!("media worker: {e}. Recordings stay raw and playable."),
        }
        if let Err(e) = state.with_store(|s| s.retry_failed_media()).await {
            eprintln!("media worker: cannot reset failed steps: {e:?}");
        }
        let mut pass = Pass::default();
        loop {
            state.worker().waiting_for_game(gate.holds());
            gate.idle().await;
            state.worker().waiting_for_game(false);
            let stored = match next(&state).await {
                Next::Step(job) => {
                    let output = job.output.clone();
                    let media = job.sha256.clone();
                    let match_id = state.with_store(move |s| s.media_match(&media)).await.ok().flatten();
                    state.worker().start(running(&job.sha256, job.game, match_id, job.step.into()));
                    let stored = tokio::select! {
                        stored = process(&state, &ffmpeg, job) => stored,
                        () = gate.busy() => abandon(&state, output).await,
                    };
                    state.worker().finish();
                    stored
                }
                Next::Retain(job) => {
                    let action = match job.cut {
                        RetentionCut::Thin { .. } => WorkKind::Thin,
                        RetentionCut::Drop => WorkKind::Drop,
                    };
                    state.worker().start(running(&job.sha256, job.game, Some(job.match_id.clone()), action));
                    let stopped = job.clone();
                    let stored = tokio::select! {
                        stored = retain(&state, &ffmpeg, job, &mut pass) => stored,
                        () = gate.busy() => abandon_retention(&state, stopped).await,
                    };
                    state.worker().finish();
                    stored
                }
                Next::Wait => {
                    pass.report();
                    tokio::select! {
                        () = state.media_ready().notified() => {}
                        () = tokio::time::sleep(PASS_INTERVAL) => {}
                    }
                    true
                }
            };
            if !stored {
                state.media_ready().notified().await;
            }
        }
    })
}

fn running(sha256: &Sha256Hex, game: Game, match_id: Option<String>, step: WorkKind) -> RunningStep {
    let started_at = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    RunningStep {
        sha256: sha256.clone(),
        game,
        match_id,
        step,
        started_at: i64::try_from(started_at).unwrap_or(i64::MAX),
        progress: None,
    }
}

enum Next {
    Step(MediaJob),
    Retain(RetentionJob),
    Wait,
}

/// Processing steps come before retention, so a new upload never waits behind a pass.
async fn next(state: &AppState) -> Next {
    match state.with_store(|s| s.next_media_job()).await {
        Ok(Some(job)) => return Next::Step(job),
        Ok(None) => {}
        Err(e) => {
            eprintln!("media worker: cannot read the queue: {e:?}");
            return Next::Wait;
        }
    }
    match state.with_store(|s| s.next_retention_job()).await {
        Ok(Some(job)) => Next::Retain(job),
        Ok(None) => Next::Wait,
        Err(e) => {
            eprintln!("media worker: cannot plan the retention pass: {e:?}");
            Next::Wait
        }
    }
}

/// What a retention pass did, logged once the pass has nothing left.
#[derive(Default)]
struct Pass {
    steps: u32,
    freed_bytes: u64,
}

impl Pass {
    fn report(&mut self) {
        if self.steps > 0 {
            tracing::info!(steps = self.steps, freed_bytes = self.freed_bytes, "retention pass done");
        }
        *self = Self::default();
    }
}

async fn abandon(state: &AppState, output: PathBuf) -> bool {
    eprintln!("media worker: the game started, the step stops and runs again later");
    let _ = tokio::fs::remove_file(output).await;
    state.media_ready().notify_one();
    true
}

async fn abandon_retention(state: &AppState, job: RetentionJob) -> bool {
    tracing::info!(media = %job.sha256, "the game started, the retention step stops and runs again later");
    let stored = state.with_store(move |s| s.abandon_retention(&job)).await.is_ok();
    state.media_ready().notify_one();
    stored
}

/// `false` when the outcome could not be stored, so the caller waits instead of retrying at once.
async fn retain(state: &AppState, ffmpeg: &Ffmpeg, job: RetentionJob, pass: &mut Pass) -> bool {
    let started = Instant::now();
    let (id, match_id, reason) = (job.sha256.clone(), job.match_id.clone(), job.reason);
    let (action, kept_path) = match &job.cut {
        RetentionCut::Thin { output, .. } => ("thin", Some(output.clone())),
        RetentionCut::Drop => ("drop", None),
    };
    let bytes_in = file_len(job.input.clone()).await;
    let outcome = ffmpeg.retain(&job, state.worker()).await;
    let secs = started.elapsed().as_secs_f64();
    let stored = match outcome {
        Ok(output) => {
            let bytes_out = match kept_path {
                Some(path) => file_len(path).await,
                None => 0,
            };
            let thumbnails = output.thumbnails.len();
            let stored = state.with_store(move |s| s.finish_retention(&job, &output)).await;
            if stored.is_ok() {
                let freed_bytes = bytes_in.saturating_sub(bytes_out);
                pass.steps += 1;
                pass.freed_bytes += freed_bytes;
                tracing::info!(media = %id, match_id, action, %reason, freed_bytes, thumbnails, secs, "retention step done");
            }
            stored
        }
        Err(why) => {
            tracing::warn!(media = %id, match_id, action, %reason, secs, why, "retention step failed, the file is kept");
            state.with_store(move |s| s.fail_retention(&job, &why)).await
        }
    };
    match stored {
        Ok(()) => true,
        Err(e) => {
            eprintln!("media {id}: cannot store the retention outcome: {e:?}");
            false
        }
    }
}

async fn file_len(path: PathBuf) -> u64 {
    tokio::fs::metadata(path).await.map_or(0, |m| m.len())
}

/// `false` when the outcome could not be stored, so the caller waits instead of retrying at once.
async fn process(state: &AppState, ffmpeg: &Ffmpeg, job: MediaJob) -> bool {
    let started = Instant::now();
    let (id, step) = (job.sha256.clone(), step_name(job.step));
    let outcome = ffmpeg.run(&job, state.worker()).await;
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

#[cfg(test)]
mod tests {
    use super::progress_share;

    #[test]
    fn progress_is_the_share_of_the_expected_output() {
        let got: Vec<Option<f64>> = ["out_time_us=30000000", "out_time_us=90000000", "frame=12", "out_time_us=N/A"]
            .into_iter()
            .map(|line| progress_share(line, 60.0))
            .collect();
        assert_eq!(got, [Some(0.5), Some(1.0), None, None]);
        assert_eq!(progress_share("out_time_us=1", 0.0), None);
    }
}
