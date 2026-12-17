//! A fake NVIDIA App: an MCP server with the two overlay tools the recorder may call, and a gallery folder
//! where stopping a recording writes the video in chunks, as NVIDIA App does while it finalises the file.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use agent::{NvidiaApp, NvidiaEndpoint, Pickup, Recorder, RecorderError};
use axum::Router;
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock, ServerCapabilities, ServerConfig};
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};
use rmcp::{ErrorData, ServerHandler, schemars, tool, tool_handler, tool_router};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::net::TcpListener;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

const CHUNK: usize = 1000;
const CHUNKS: usize = 3;
const CHUNK_GAP: Duration = Duration::from_millis(150);

#[derive(Clone, Copy)]
enum Behaviour {
    Records,
    SavesNothing,
    OverlayOff,
}

#[derive(Clone)]
struct FakeNvidia {
    behaviour: Behaviour,
    calls: Arc<Mutex<Vec<Value>>>,
    video: PathBuf,
    tool_router: ToolRouter<Self>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct CaptureParams {
    action: String,
    enable: Option<bool>,
}

#[tool_router]
impl FakeNvidia {
    #[tool(description = "Overlay capture actions")]
    async fn nvapp_overlay_capture(
        &self,
        Parameters(p): Parameters<CaptureParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.record(json!({ "tool": "nvapp_overlay_capture", "action": p.action, "enable": p.enable }));
        match (self.behaviour, p.enable) {
            (Behaviour::OverlayOff, _) => {
                return Ok(CallToolResult::structured_error(
                    json!({ "errorCode": "overlay_not_available", "retriable": true }),
                ));
            }
            (Behaviour::Records, Some(false)) => {
                tokio::spawn(write_in_chunks(self.video.clone()));
            }
            _ => {}
        }
        Ok(CallToolResult::success(vec![ContentBlock::text("Done.")]))
    }

    #[tool(description = "Overlay status")]
    async fn nvapp_overlay_get_status(&self) -> Result<CallToolResult, ErrorData> {
        self.record(json!({ "tool": "nvapp_overlay_get_status" }));
        Ok(CallToolResult::structured(json!({ "recordingActive": false })))
    }
}

impl FakeNvidia {
    fn record(&self, call: Value) {
        if let Ok(mut calls) = self.calls.lock() {
            calls.push(call);
        }
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for FakeNvidia {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
    }
}

async fn write_in_chunks(video: PathBuf) -> std::io::Result<()> {
    use tokio::io::AsyncWriteExt;
    let mut file = tokio::fs::File::create(&video).await?;
    for _ in 0..CHUNKS {
        tokio::time::sleep(CHUNK_GAP).await;
        file.write_all(&[0; CHUNK]).await?;
        file.flush().await?;
    }
    tokio::fs::write(video.with_file_name("screenshot.png"), b"png").await
}

struct Fake {
    addr: SocketAddr,
    calls: Arc<Mutex<Vec<Value>>>,
    gallery: tempfile::TempDir,
}

impl Fake {
    fn game_folder(&self) -> PathBuf {
        self.gallery.path().join("NVIDIA").join("DawnOfWar4")
    }

    fn calls(&self) -> Vec<Value> {
        self.calls.lock().map(|c| c.clone()).unwrap_or_default()
    }

    fn url(&self) -> String {
        format!("http://{}/mcp", self.addr)
    }

    fn recorder(&self) -> NvidiaApp {
        NvidiaApp::new(NvidiaEndpoint::Url(self.url()), fast_pickup(self.gallery.path()))
    }
}

fn fast_pickup(gallery: &Path) -> Pickup {
    Pickup {
        gallery: gallery.to_owned(),
        poll: Duration::from_millis(20),
        settle: Duration::from_millis(400),
        timeout: Duration::from_secs(5),
    }
}

async fn fake(behaviour: Behaviour) -> TestResult<Fake> {
    let gallery = tempfile::tempdir()?;
    let game_folder = gallery.path().join("NVIDIA").join("DawnOfWar4");
    std::fs::create_dir_all(&game_folder)?;
    let calls = Arc::new(Mutex::new(Vec::new()));
    let server = FakeNvidia {
        behaviour,
        calls: calls.clone(),
        video: game_folder.join("Dawn of War IV 2026.12.16 - 21.04.11.01.mp4"),
        tool_router: FakeNvidia::tool_router(),
    };
    let mcp = StreamableHttpService::new(
        move || Ok(server.clone()),
        Arc::new(LocalSessionManager::default()),
        StreamableHttpServerConfig::default().disable_allowed_hosts(),
    );
    let router = Router::new().route_service("/mcp", mcp.clone()).route_service("/mcp/", mcp);
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    tokio::spawn(async move { axum::serve(listener, router).await });
    Ok(Fake { addr, calls, gallery })
}

#[tokio::test]
async fn start_then_stop_returns_the_new_video_once_it_stops_growing() -> TestResult {
    let fake = fake(Behaviour::Records).await?;
    let old = fake.game_folder().join("last match.mp4");
    std::fs::write(&old, [0; 10])?;
    std::fs::File::options().write(true).open(&old)?.set_modified(SystemTime::now() - Duration::from_secs(3600))?;

    let mut recorder = fake.recorder();
    recorder.start().await?;
    let video = recorder.stop().await?;

    assert_eq!(video, fake.game_folder().join("Dawn of War IV 2026.12.16 - 21.04.11.01.mp4"));
    assert_eq!(std::fs::metadata(&video)?.len(), 3000);
    assert_eq!(
        fake.calls(),
        [
            json!({ "tool": "nvapp_overlay_capture", "action": "toggle_recording", "enable": true }),
            json!({ "tool": "nvapp_overlay_capture", "action": "toggle_recording", "enable": false }),
        ]
    );
    Ok(())
}

#[tokio::test]
async fn the_discovery_file_gives_the_url() -> TestResult {
    let fake = fake(Behaviour::Records).await?;
    let discovery = fake.gallery.path().join("server.json");
    let server_json = json!({ "pipe": "nvapp-mcp", "http": format!("{}/", fake.url()), "version": "1.0.0", "pid": 4 });
    std::fs::write(&discovery, server_json.to_string())?;

    let mut recorder = NvidiaApp::new(NvidiaEndpoint::DiscoveryFile(discovery), fast_pickup(fake.gallery.path()));
    recorder.start().await?;

    assert_eq!(fake.calls().len(), 1);
    Ok(())
}

#[tokio::test]
async fn a_missing_discovery_file_falls_back_to_the_default_port() -> TestResult {
    let gallery = tempfile::tempdir()?;
    let mut recorder =
        NvidiaApp::new(NvidiaEndpoint::DiscoveryFile(gallery.path().join("server.json")), fast_pickup(gallery.path()));

    let err = recorder.start().await.err().ok_or("start succeeded without NVIDIA App")?;

    assert!(matches!(err, RecorderError::Unreachable { url, .. } if url == "http://127.0.0.1:13508/mcp"));
    Ok(())
}

#[tokio::test]
async fn a_closed_port_is_unreachable() -> TestResult {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    drop(listener);
    let gallery = tempfile::tempdir()?;
    let mut recorder = NvidiaApp::new(NvidiaEndpoint::Url(format!("http://{addr}/mcp")), fast_pickup(gallery.path()));

    let err = recorder.start().await.err().ok_or("start succeeded on a closed port")?;

    assert!(matches!(err, RecorderError::Unreachable { url, .. } if url == format!("http://{addr}/mcp")));
    Ok(())
}

#[tokio::test]
async fn an_overlay_error_is_overlay_not_ready() -> TestResult {
    let fake = fake(Behaviour::OverlayOff).await?;

    let err = fake.recorder().start().await.err().ok_or("start succeeded with the overlay off")?;

    assert_eq!(err.to_string(), r#"NVIDIA overlay not ready: {"errorCode":"overlay_not_available","retriable":true}"#);
    Ok(())
}

#[tokio::test]
async fn no_video_after_stop_is_no_file() -> TestResult {
    let fake = fake(Behaviour::SavesNothing).await?;
    let mut recorder = NvidiaApp::new(
        NvidiaEndpoint::Url(fake.url()),
        Pickup { timeout: Duration::from_millis(300), ..fast_pickup(fake.gallery.path()) },
    );

    recorder.start().await?;
    let err = recorder.stop().await.err().ok_or("stop found a video that was never written")?;

    assert!(matches!(err, RecorderError::NoFile { waited, .. } if waited == Duration::from_millis(300)));
    assert_eq!(fake.calls().len(), 2);
    Ok(())
}

#[tokio::test]
async fn stop_without_start_is_not_recording() -> TestResult {
    let gallery = tempfile::tempdir()?;
    let mut recorder =
        NvidiaApp::new(NvidiaEndpoint::Url("http://127.0.0.1:9/mcp".into()), fast_pickup(gallery.path()));

    assert!(matches!(recorder.stop().await, Err(RecorderError::NotRecording)));
    Ok(())
}

#[test]
fn the_gallery_nvidia_app_is_set_to_comes_from_its_registry_value() {
    let output = "\r\nHKEY_CURRENT_USER\\Software\\NVIDIA Corporation\\Global\\ShadowPlay\\NVSPCAPS\r\n    DefaultPathW    REG_BINARY    44003A005C0043006C006900700073000000\r\n\r\n";
    assert_eq!(NvidiaApp::gallery_from_reg_query(output), Some(PathBuf::from("D:\\Clips")));
    assert_eq!(
        NvidiaApp::gallery_from_reg_query("ERROR: The system was unable to find the specified registry key"),
        None
    );
}
