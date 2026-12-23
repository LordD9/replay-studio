use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, RunEvent, Url, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt as _};
use tauri_plugin_dialog::DialogExt;
use tokio::sync::oneshot;
use tracing_subscriber::fmt::writer::MakeWriterExt;
use updater::{AutoUpdate, Program, Repo, Updater};

use crate::app::{App, Detected, LOCAL_LISTEN, Paths, Pick, Shell};
use crate::services::{OnUpdate, Report};
use crate::token::{self, Tokens};
use crate::tray::{self, TrayText};

/// The window's origin. Its `/api` calls come back to [`App::handle`], never to the network.
const SCHEME: &str = "studio";
const MAIN: &str = "main";
/// Given by launch at login: start in the tray, window hidden.
const HIDDEN: &str = "--hidden";
const ICON: &[u8] = include_bytes!("../icons/32x32.png");
/// zipsign public key of the release archives, the same as the CLI's. See docs/release.md.
const RELEASE_KEY: updater::VerifyingKey = *include_bytes!("../../replay-studio/release-key.pub");
const VERSION: &str = env!("CARGO_PKG_VERSION");
const SHUTDOWN: Duration = Duration::from_secs(5);
/// An upload moves between two ticks of the agent, so the tray reads it this often too.
const TRAY_REFRESH: Duration = Duration::from_secs(2);

pub fn run() -> ExitCode {
    match try_run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            tracing::error!("Replay Studio stopped: {e}");
            eprintln!("Replay Studio stopped: {e}");
            ExitCode::FAILURE
        }
    }
}

fn try_run() -> Result<(), String> {
    let data_dir = agent::default_data_dir().ok_or("no data folder found for Replay Studio")?;
    let _log_guard = init_logging(&data_dir)?;
    let hidden = std::env::args().any(|arg| arg == HIDDEN);
    let studio = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|handle, _, _| show(handle, None)))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![HIDDEN])))
        .plugin(tauri_plugin_dialog::init())
        .register_asynchronous_uri_scheme_protocol(SCHEME, |ctx, request, responder| {
            let Some(app) = ctx.app_handle().try_state::<Arc<App>>().map(|app| Arc::clone(&app)) else {
                let mut starting = tauri::http::Response::new(Vec::new());
                *starting.status_mut() = tauri::http::StatusCode::SERVICE_UNAVAILABLE;
                return responder.respond(starting);
            };
            tauri::async_runtime::spawn(async move { responder.respond(app.handle(request).await) });
        })
        .setup(move |studio| Ok(setup(studio.handle(), data_dir, hidden)?))
        .build(tauri::generate_context!())
        .map_err(|e| e.to_string())?;
    studio.run(|handle, event| match event {
        RunEvent::ExitRequested { code: None, api, .. } => api.prevent_exit(),
        RunEvent::Exit => {
            if let Some(app) = handle.try_state::<Arc<App>>() {
                let app = Arc::clone(&app);
                tauri::async_runtime::block_on(async move { tokio::time::timeout(SHUTDOWN, app.stop()).await.ok() });
            }
        }
        _ => {}
    });
    Ok(())
}

fn setup(handle: &AppHandle, data_dir: PathBuf, hidden: bool) -> Result<(), String> {
    let settings = handle.path().app_config_dir().map_err(|e| e.to_string())?.join("settings.json");
    let tokens = Tokens::new(std::env::var(token::ENV).ok());
    let restart = handle.clone();
    let on_update: OnUpdate = Arc::new(move || restart.request_restart());
    let paths = Paths { settings, data_dir, listen: LOCAL_LISTEN };
    let app =
        App::new(paths, tokens, Box::new(TauriShell(handle.clone())), auto_update(), on_update, Detected::on_this_pc());
    handle.manage(Arc::clone(&app));
    let set_up = app.settings().ok().flatten().is_some();
    open_window(handle, if set_up { "/" } else { "/setup" }, !(set_up && hidden)).map_err(|e| e.to_string())?;
    install_tray(handle, &app).map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn(async move {
        if let Err(e) = app.start().await {
            tracing::error!("cannot start: {e}");
            app.fail(e.to_string());
        }
    });
    Ok(())
}

fn url(path: &str) -> Result<Url, String> {
    let origin = if cfg!(windows) { format!("http://{SCHEME}.localhost") } else { format!("{SCHEME}://localhost") };
    format!("{origin}{path}").parse().map_err(|e: url::ParseError| e.to_string())
}

fn open_window(handle: &AppHandle, path: &str, visible: bool) -> Result<(), String> {
    let window = WebviewWindowBuilder::new(handle, MAIN, WebviewUrl::CustomProtocol(url(path)?))
        .title("Replay Studio")
        .inner_size(1280.0, 820.0)
        .min_inner_size(900.0, 600.0)
        .visible(visible)
        .build()
        .map_err(|e| e.to_string())?;
    let hide = window.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
            hide.hide().ok();
        }
    });
    Ok(())
}

/// Brings the window back, on `path` when given.
fn show(handle: &AppHandle, path: Option<&str>) {
    let Some(window) = handle.get_webview_window(MAIN) else {
        return;
    };
    if let Some(url) = path.and_then(|path| url(path).ok()) {
        window.navigate(url).ok();
    }
    window.show().ok();
    window.unminimize().ok();
    window.set_focus().ok();
}

fn pause_label(recording: bool) -> &'static str {
    if recording { "Pause recording" } else { "Resume recording" }
}

fn text_of(app: &App, report: &Report) -> TrayText {
    tray::tray_text(report, app.uploads().ok().as_ref(), app.language())
}

fn install_tray(handle: &AppHandle, app: &Arc<App>) -> tauri::Result<()> {
    let settings = app.settings().ok().flatten();
    let current = app.report().borrow().clone();
    let first = text_of(app, &current);
    let open = MenuItem::with_id(handle, "open", "Open Studio", true, None::<&str>)?;
    let uploads = MenuItem::with_id(handle, "uploads", &first.line, true, None::<&str>)?;
    let pause = MenuItem::with_id(
        handle,
        "pause",
        pause_label(settings.as_ref().is_none_or(|s| s.recording)),
        settings.is_some(),
        None::<&str>,
    )?;
    let preferences = MenuItem::with_id(handle, "settings", "Settings", true, None::<&str>)?;
    let quit = MenuItem::with_id(handle, "quit", "Quit Replay Studio", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(handle)?;
    let menu = Menu::with_items(handle, &[&open, &uploads, &pause, &preferences, &separator, &quit])?;
    let base = Image::from_bytes(ICON)?;
    let (rgba, size) = (base.rgba().to_vec(), base.width());
    let icon = move |state| Image::new_owned(tray::with_dot(&rgba, size, state), size, size);
    let toggle = Arc::clone(app);
    let opens = Arc::new(Mutex::new(first.opens));
    let line_opens = Arc::clone(&opens);
    let tray_icon = TrayIconBuilder::with_id(MAIN)
        .icon(icon(first.state))
        .tooltip(&first.tooltip)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |handle, event| match event.id().as_ref() {
            "open" => show(handle, None),
            "uploads" => show(handle, Some(*line_opens.lock().unwrap_or_else(PoisonError::into_inner))),
            "settings" => show(handle, Some("/settings")),
            "quit" => handle.exit(0),
            "pause" => {
                let app = Arc::clone(&toggle);
                tauri::async_runtime::spawn(async move {
                    let recording = app.settings().ok().flatten().is_some_and(|s| s.recording);
                    if let Err(e) = app.set_recording(!recording).await {
                        tracing::warn!("cannot switch recording: {e}");
                    }
                });
            }
            _ => {}
        })
        .on_tray_icon_event(|tray_icon, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                show(tray_icon.app_handle(), None);
            }
        })
        .build(handle)?;
    let app = Arc::clone(app);
    let mut report = app.report();
    tauri::async_runtime::spawn(async move {
        let mut shown = first;
        let mut refresh = tokio::time::interval(TRAY_REFRESH);
        loop {
            let current = report.borrow_and_update().clone();
            let text = text_of(&app, &current);
            if text.state != shown.state {
                tray_icon.set_icon(Some(icon(text.state))).ok();
            }
            if text.tooltip != shown.tooltip {
                tray_icon.set_tooltip(Some(&text.tooltip)).ok();
            }
            if text.line != shown.line {
                uploads.set_text(&text.line).ok();
            }
            *opens.lock().unwrap_or_else(PoisonError::into_inner) = text.opens;
            shown = text;
            let settings = app.settings().ok().flatten();
            pause.set_enabled(settings.is_some()).ok();
            pause.set_text(pause_label(settings.is_none_or(|s| s.recording))).ok();
            tokio::select! {
                changed = report.changed() => if changed.is_err() { return },
                _ = refresh.tick() => {}
            }
        }
    });
    Ok(())
}

struct TauriShell(AppHandle);

impl Shell for TauriShell {
    fn pick(&self, what: Pick, start: Option<&Path>) -> oneshot::Receiver<Option<PathBuf>> {
        let (done, picked) = oneshot::channel();
        let mut dialog = self.0.dialog().file();
        if let Some(start) = start {
            dialog = dialog.set_directory(start);
        }
        let reply = move |path: Option<tauri_plugin_dialog::FilePath>| {
            done.send(path.and_then(|p| p.into_path().ok())).ok();
        };
        match what {
            Pick::Gallery => dialog.set_title("Folder where NVIDIA App saves recordings").pick_folder(reply),
            Pick::PlayerLog => {
                dialog.set_title("Dawn of War IV Player.log").add_filter("Game log", &["log"]).pick_file(reply)
            }
            Pick::WowLogs => dialog.set_title("World of Warcraft Logs folder").pick_folder(reply),
            Pick::Video => dialog.set_title("Video of the replay").add_filter("MP4 video", &["mp4"]).pick_file(reply),
        }
        picked
    }

    fn set_launch_at_login(&self, on: bool) -> Result<(), String> {
        let autostart = self.0.autolaunch();
        if on { autostart.enable() } else { autostart.disable() }.map_err(|e| e.to_string())
    }
}

fn auto_update() -> Option<AutoUpdate> {
    if std::env::var_os("REPLAY_STUDIO_AUTO_UPDATE").is_some_and(|v| v == "0") {
        tracing::info!("auto-update off");
        return None;
    }
    Some(AutoUpdate::new(Updater::new(Repo::default(), Program::Desktop, VERSION, RELEASE_KEY)))
}

/// Logs to `<data_dir>/logs`, one file per day, the last 7 kept. The window has no console.
fn init_logging(data_dir: &Path) -> Result<tracing_appender::non_blocking::WorkerGuard, String> {
    let dir = data_dir.join("logs");
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let files = tracing_appender::rolling::Builder::new()
        .rotation(tracing_appender::rolling::Rotation::DAILY)
        .filename_prefix("replay-studio-desktop")
        .filename_suffix("log")
        .max_log_files(7)
        .build(&dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?;
    let (files, guard) = tracing_appender::non_blocking(files);
    tracing_subscriber::fmt()
        .with_ansi(false)
        .with_max_level(tracing::Level::INFO)
        .with_writer(std::io::stderr.and(files))
        .try_init()
        .map_err(|e| e.to_string())?;
    Ok(guard)
}
