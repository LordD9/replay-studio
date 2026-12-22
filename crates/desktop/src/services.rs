use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use agent::{
    Activity, Agent, CancellationToken, Client, GameProfile, NvidiaApp, NvidiaEndpoint, Pickup, ProcessWatch, Queue,
    Recovery, UploadMonitor,
};
use studio::Game;
use tokio::sync::watch;
use tokio::task::JoinHandle;
use updater::AutoUpdate;

use crate::settings::{Mode, Settings};
use crate::upstream::{self, Upstream};

const POLL: Duration = Duration::from_secs(1);
/// How long a stop waits for background work, such as an FFmpeg job, before cutting it.
const SHUTDOWN: Duration = Duration::from_secs(5);

/// What runs for some settings. Two equal plans need no restart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// Where the window's `/api` calls and the agent's uploads go.
    pub server: String,
    /// The server this app runs itself, in all-in-one mode.
    pub serve: Option<SocketAddr>,
    pub token: Option<String>,
    /// One agent runs for each game, on its log. A game missing here has no watcher.
    pub games: BTreeMap<Game, PathBuf>,
    /// `None` when recording is off.
    pub gallery: Option<PathBuf>,
}

impl Plan {
    /// `listen` is where the all-in-one server listens.
    pub fn new(settings: &Settings, token: Option<String>, listen: SocketAddr) -> Self {
        let (server, serve) = match &settings.mode {
            Mode::AllInOne {} => (format!("http://{listen}"), Some(listen)),
            Mode::Remote { url } => (url.to_string(), None),
        };
        Self {
            server,
            serve,
            token,
            games: settings.games.clone(),
            gallery: settings.recording.then(|| settings.gallery.clone()),
        }
    }
}

/// What the tray shows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    /// After the last agent tick. `None` until the agent runs.
    pub activity: Option<Activity>,
    /// The services stopped, or did not start, on this error.
    pub error: Option<String>,
}

/// Called once a newer binary is installed. The process should restart into it.
pub type OnUpdate = Arc<dyn Fn() + Send + Sync>;

/// The agent, and the server in all-in-one mode, running on the current tokio runtime.
pub struct Services {
    plan: Plan,
    upstream: Upstream,
    stop: CancellationToken,
    server: Option<JoinHandle<()>>,
    agent: JoinHandle<Option<AutoUpdate>>,
}

#[derive(Debug, thiserror::Error)]
#[error("{path}: {source}")]
pub struct StartError {
    path: PathBuf,
    source: std::io::Error,
}

impl Services {
    /// `uploads` hears how the recording uploads go.
    pub fn start(
        plan: Plan,
        data_dir: &Path,
        updates: Option<AutoUpdate>,
        report: watch::Sender<Report>,
        uploads: UploadMonitor,
        on_update: OnUpdate,
    ) -> Result<Self, StartError> {
        let queue_dir = queue_dir(data_dir);
        let open_queue = || {
            Queue::open(&queue_dir)
                .map(|queue| queue.with_monitor(uploads.clone()))
                .map_err(|source| StartError { path: queue_dir.clone(), source })
        };
        let recovery_dir = recovery_dir(data_dir);
        let recovery = Recovery::open(&recovery_dir).map_err(|source| StartError { path: recovery_dir, source })?;
        let stop = CancellationToken::new();
        report.send_replace(Report::default());
        let (game_running, gate) = watch::channel(false);
        let server = plan.serve.map(|listen| {
            let config = server::Config {
                data_dir: data_dir.join("server"),
                listen,
                token: plan.token.clone(),
                ffmpeg: ffmpeg(),
                gate: server::Gate::game_running(gate),
            };
            let report = report.clone();
            let stopped = stop.clone().cancelled_owned();
            tokio::spawn(async move {
                if let Err(e) = server::serve_until(config, stopped).await {
                    tracing::error!("the Replay Studio server stopped: {e}");
                    report.send_modify(|r| r.error = Some(e.to_string()));
                }
            })
        });
        let mut agents = Vec::new();
        for (&game, log) in &plan.games {
            agents.push(agent(game, log, &plan, open_queue()?, recovery.clone()).with_stop(stop.clone()));
        }
        let games: Vec<_> = plan.games.keys().map(|game| game.as_str()).collect();
        tracing::info!(server = plan.server, recording = plan.gallery.is_some(), ?games, "agent started");
        let agent = tokio::spawn(drive(agents, updates, stop.clone(), report, game_running, on_update));
        let upstream = Upstream::new(&plan.server, plan.token.clone(), upstream::TIMEOUT);
        Ok(Self { plan, upstream, stop, server, agent })
    }

    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    pub fn upstream(&self) -> &Upstream {
        &self.upstream
    }

    /// Lets the agent finish its tick and the server its requests. A recording upload gives way within one
    /// request. Hands back the update schedule.
    pub async fn stop(self) -> Option<AutoUpdate> {
        self.stop.cancel();
        if let Some(server) = self.server {
            let abort = server.abort_handle();
            if tokio::time::timeout(SHUTDOWN, server).await.is_err() {
                abort.abort();
            }
        }
        self.agent.await.ok().flatten()
    }
}

/// The agent's upload queue, which the window's "Attach a video" also feeds.
pub fn queue_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("queue")
}

/// Missed recordings and the videos that may replace them.
pub fn recovery_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("recovery")
}

/// Where a lost recording may be: the gallery, the user's Videos folder and the folder NVIDIA App is set to.
fn search_folders(gallery: Option<&Path>) -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = gallery.map(Path::to_owned).into_iter().collect();
    for folder in [Pickup::user_videos().map(|p| p.gallery), NvidiaApp::configured_gallery()].into_iter().flatten() {
        if !folders.contains(&folder) {
            folders.push(folder);
        }
    }
    folders
}

fn agent(game: Game, log: &Path, plan: &Plan, queue: Queue, recovery: Recovery) -> Agent<NvidiaApp, ProcessWatch> {
    let profile = GameProfile::of(game);
    let recorder = match &plan.gallery {
        Some(gallery) if cfg!(windows) => Some(NvidiaApp::new(NvidiaEndpoint::windows_default(), Pickup::new(gallery))),
        Some(_) => {
            tracing::info!("recording needs NVIDIA App on Windows, uploading logs only");
            None
        }
        None => None,
    };
    let watch = ProcessWatch::new(profile.process_names);
    Agent::new(profile, log.to_owned(), Client::new(&plan.server, plan.token.clone()), queue, recorder, watch)
        .with_recovery(recovery, search_folders(plan.gallery.as_deref()))
}

/// Ticks the agents of the enabled games one after the other every second until stopped, so two never drain
/// the shared queue at once. Installs an update only while all are idle. Tells `game_running` whether a game
/// runs, so the media worker of the all-in-one server waits.
async fn drive(
    mut agents: Vec<Agent<NvidiaApp, ProcessWatch>>,
    mut updates: Option<AutoUpdate>,
    stopped: CancellationToken,
    report: watch::Sender<Report>,
    game_running: watch::Sender<bool>,
    on_update: OnUpdate,
) -> Option<AutoUpdate> {
    let mut interval = tokio::time::interval(POLL);
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        tokio::select! {
            _ = interval.tick() => {}
            () = stopped.cancelled() => return updates,
        }
        for agent in &mut agents {
            agent.tick().await;
        }
        let activity = Activity::merged(agents.iter_mut().map(Agent::activity));
        let idle = activity.idle();
        game_running.send_if_modified(|running| std::mem::replace(running, activity.game_running) != *running);
        report.send_modify(|r| r.activity = Some(activity));
        if let Some(schedule) = updates.as_mut()
            && schedule.due()
            && idle
            && schedule.check_and_install().await
        {
            on_update();
            return updates;
        }
    }
}

fn ffmpeg() -> server::Ffmpeg {
    server::Ffmpeg::new(
        std::env::var_os("REPLAY_STUDIO_FFMPEG").filter(|path| !path.is_empty()).unwrap_or_else(|| "ffmpeg".into()),
    )
}
