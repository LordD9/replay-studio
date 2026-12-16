use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use rmcp::ServiceExt;
use rmcp::model::{CallToolRequestParams, CallToolResult};
use rmcp::service::ServiceError;
use rmcp::transport::StreamableHttpClientTransport;
use serde::Deserialize;

use super::{Pickup, Recorder, RecorderError};

/// An answer can take a while when the overlay is busy, but a hung NVIDIA App must not hang the agent.
const CALL_TIMEOUT: Duration = Duration::from_secs(10);

/// Where to reach the NVIDIA App MCP server.
#[derive(Debug, Clone)]
pub enum NvidiaEndpoint {
    Url(String),
    /// NVIDIA App writes its live URL there, fallback port included. Read before every call because the port
    /// can change when NVIDIA App restarts. [`Self::DEFAULT_URL`] when the file or its `http` field is missing.
    DiscoveryFile(PathBuf),
}

impl NvidiaEndpoint {
    pub const DEFAULT_URL: &str = "http://127.0.0.1:13508/mcp";

    /// `%LOCALAPPDATA%\NVIDIA Corporation\NvAppMcpServer\server.json`.
    pub fn windows_default() -> Self {
        match std::env::var_os("LOCALAPPDATA") {
            Some(dir) => Self::DiscoveryFile(Path::new(&dir).join("NVIDIA Corporation/NvAppMcpServer/server.json")),
            None => Self::Url(Self::DEFAULT_URL.to_owned()),
        }
    }

    /// The URL to call now.
    pub fn url(&self) -> String {
        #[derive(Deserialize)]
        struct Discovery {
            http: Option<String>,
        }
        match self {
            Self::Url(url) => url.clone(),
            Self::DiscoveryFile(path) => std::fs::read_to_string(path)
                .ok()
                .and_then(|json| serde_json::from_str::<Discovery>(&json).ok())
                .and_then(|d| d.http)
                .unwrap_or_else(|| Self::DEFAULT_URL.to_owned()),
        }
    }
}

/// Records through the NVIDIA App overlay. The user enables the In-Game Overlay and "MCP server access" once.
#[derive(Debug)]
pub struct NvidiaApp {
    endpoint: NvidiaEndpoint,
    pickup: Pickup,
    started: Option<SystemTime>,
}

impl NvidiaApp {
    pub fn new(endpoint: NvidiaEndpoint, pickup: Pickup) -> Self {
        Self { endpoint, pickup, started: None }
    }

    async fn toggle_recording(&self, enable: bool) -> Result<(), RecorderError> {
        let url = self.endpoint.url();
        let unreachable = |reason: String| RecorderError::Unreachable { url: url.clone(), reason };
        let call = async {
            let client = ().serve(StreamableHttpClientTransport::from_uri(url.as_str())).await?;
            let mut arguments = serde_json::Map::new();
            arguments.insert("action".into(), "toggle_recording".into());
            arguments.insert("enable".into(), enable.into());
            let result =
                client.call_tool(CallToolRequestParams::new("nvapp_overlay_capture").with_arguments(arguments)).await;
            client.cancel().await.ok();
            Ok::<_, Box<dyn std::error::Error + Send + Sync>>(result)
        };
        match tokio::time::timeout(CALL_TIMEOUT, call).await {
            Err(_) => Err(unreachable(format!("no answer within {CALL_TIMEOUT:?}"))),
            Ok(Err(e)) => Err(unreachable(e.to_string())),
            Ok(Ok(Ok(result))) if result.is_error == Some(true) => Err(RecorderError::OverlayNotReady(text(&result))),
            Ok(Ok(Ok(_))) => Ok(()),
            Ok(Ok(Err(ServiceError::McpError(e)))) => Err(RecorderError::OverlayNotReady(e.message.into_owned())),
            Ok(Ok(Err(e))) => Err(unreachable(e.to_string())),
        }
    }
}

impl Recorder for NvidiaApp {
    async fn start(&mut self) -> Result<(), RecorderError> {
        let since = SystemTime::now();
        self.toggle_recording(true).await?;
        self.started = Some(since);
        Ok(())
    }

    async fn stop(&mut self) -> Result<PathBuf, RecorderError> {
        let since = self.started.ok_or(RecorderError::NotRecording)?;
        self.toggle_recording(false).await?;
        self.started = None;
        self.pickup.finished_since(since).await
    }
}

/// NVIDIA App answers in prose, with an `errorCode` object for overlay failures.
fn text(result: &CallToolResult) -> String {
    let texts: Vec<&str> = result.content.iter().filter_map(|c| c.as_text()).map(|t| t.text.as_str()).collect();
    match (texts.is_empty(), &result.structured_content) {
        (true, Some(structured)) => structured.to_string(),
        _ => texts.join(" "),
    }
}
