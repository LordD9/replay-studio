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

/// NVIDIA App keeps its "Videos" folder setting in the ShadowPlay capture key.
const CAPTURE_KEY: &str = r"HKCU\Software\NVIDIA Corporation\Global\ShadowPlay\NVSPCAPS";
const GALLERY_VALUE: &str = "DefaultPathW";
/// `CREATE_NO_WINDOW`, so `reg.exe` flashes no console over the app.
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

impl NvidiaApp {
    pub fn new(endpoint: NvidiaEndpoint, pickup: Pickup) -> Self {
        Self { endpoint, pickup, started: None }
    }

    /// The folder NVIDIA App saves recordings to, as set in NVIDIA App. `None` off Windows, or when NVIDIA
    /// App never stored one.
    pub fn configured_gallery() -> Option<PathBuf> {
        if !cfg!(windows) {
            return None;
        }
        let mut reg = std::process::Command::new("reg");
        reg.args(["query", CAPTURE_KEY, "/v", GALLERY_VALUE]);
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut reg, CREATE_NO_WINDOW);
        let out = reg.output().ok().filter(|out| out.status.success())?;
        Self::gallery_from_reg_query(&String::from_utf8_lossy(&out.stdout))
    }

    /// Reads the output of `reg query` for the gallery value: a `REG_BINARY` in hex, the path in UTF-16LE
    /// ending with a NUL.
    pub fn gallery_from_reg_query(output: &str) -> Option<PathBuf> {
        let hex = output.lines().find_map(|line| {
            let mut words = line.split_whitespace();
            (words.next()? == GALLERY_VALUE && words.next()? == "REG_BINARY").then(|| words.next()).flatten()
        })?;
        let bytes: Vec<u8> = (0..hex.len())
            .step_by(2)
            .map(|at| hex.get(at..at + 2).and_then(|pair| u8::from_str_radix(pair, 16).ok()))
            .collect::<Option<_>>()?;
        let units: Vec<u16> = bytes.as_chunks::<2>().0.iter().map(|pair| u16::from_le_bytes(*pair)).collect();
        let path = String::from_utf16(&units).ok()?;
        let path = path.trim_end_matches('\0');
        (!path.is_empty()).then(|| PathBuf::from(path))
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
