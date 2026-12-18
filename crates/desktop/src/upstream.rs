use std::time::Duration;

use axum::http::{self, HeaderMap, HeaderValue, StatusCode, header};
use serde::Serialize;
use ts_rs::TS;

use crate::settings::ServerUrl;

/// A home server stopped by Sablier answers once its container is up, which can take up to 2 minutes.
pub const TIMEOUT: Duration = Duration::from_secs(150);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// Largest slice of a video fetched per request. A response is held in memory whole before the window gets
/// it, so an open range (`bytes=0-`) would load the full recording.
pub const MEDIA_CHUNK: u64 = 4 * 1024 * 1024;

/// A Replay Studio server the window's `/api` calls go to, with the token added on the way.
#[derive(Debug, Clone)]
pub struct Upstream {
    base: String,
    token: Option<String>,
    client: reqwest::Client,
    timeout: Duration,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ProxyError {
    #[error("the server refused the token, change it in the settings")]
    Unauthorized,
    #[error("the server cannot be reached: {0}")]
    Unreachable(String),
    #[error("the server did not answer within {} seconds", .0.as_secs())]
    Timeout(Duration),
}

impl ProxyError {
    /// What the window gets instead of the server's answer, in the `{ "error": ... }` shape of the API.
    pub fn into_response(self) -> http::Response<Vec<u8>> {
        let status = match self {
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::Unreachable(_) => StatusCode::BAD_GATEWAY,
            Self::Timeout(_) => StatusCode::GATEWAY_TIMEOUT,
        };
        json_response(status, &serde_json::json!({ "error": self.to_string() }))
    }
}

pub(crate) fn json_response(status: StatusCode, body: &impl Serialize) -> http::Response<Vec<u8>> {
    let mut response = http::Response::new(serde_json::to_vec(body).unwrap_or_default());
    *response.status_mut() = status;
    response.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("application/json"));
    response
}

/// Headers the window must not choose: the token is added here, and the transport ones belong to this hop.
/// `Origin` is the window's own (`tauri.localhost`), never the server's host, so the server would refuse every
/// write as cross-site when no token rides along. Only the window reaches this proxy, through the app's URI scheme.
const DROPPED_REQUEST_HEADERS: [header::HeaderName; 6] = [
    header::AUTHORIZATION,
    header::HOST,
    header::ORIGIN,
    header::CONNECTION,
    header::CONTENT_LENGTH,
    header::TRANSFER_ENCODING,
];
const DROPPED_RESPONSE_HEADERS: [header::HeaderName; 3] =
    [header::CONNECTION, header::CONTENT_LENGTH, header::TRANSFER_ENCODING];

impl Upstream {
    pub fn new(base: &str, token: Option<String>, timeout: Duration) -> Self {
        let client = reqwest::Client::builder().connect_timeout(CONNECT_TIMEOUT.min(timeout)).timeout(timeout).build();
        Self {
            base: base.trim_end_matches('/').to_owned(),
            token,
            client: client.unwrap_or_else(|_| reqwest::Client::new()),
            timeout,
        }
    }

    pub fn base(&self) -> &str {
        &self.base
    }

    /// Sends `request` to the same path and query on the server. Any status but 401 comes back as is.
    pub async fn forward(&self, request: http::Request<Vec<u8>>) -> Result<http::Response<Vec<u8>>, ProxyError> {
        let (parts, body) = request.into_parts();
        let path = parts.uri.path_and_query().map_or("/", |p| p.as_str());
        let mut headers = parts.headers;
        for name in DROPPED_REQUEST_HEADERS {
            headers.remove(name);
        }
        if let Some(range) = headers.get(header::RANGE).and_then(|v| v.to_str().ok()).and_then(bounded_range)
            && let Ok(value) = HeaderValue::from_str(&range)
        {
            headers.insert(header::RANGE, value);
        }
        if let Some(token) = &self.token
            && let Ok(value) = HeaderValue::from_str(&format!("Bearer {token}"))
        {
            headers.insert(header::AUTHORIZATION, value);
        }
        let sent = self
            .client
            .request(parts.method, format!("{}{path}", self.base))
            .headers(headers)
            .body(body)
            .send()
            .await
            .map_err(|e| self.error(&e))?;
        if sent.status() == StatusCode::UNAUTHORIZED {
            return Err(ProxyError::Unauthorized);
        }
        let status = sent.status();
        let mut headers: HeaderMap = sent.headers().clone();
        for name in DROPPED_RESPONSE_HEADERS {
            headers.remove(name);
        }
        let body = sent.bytes().await.map_err(|e| self.error(&e))?;
        let mut response = http::Response::new(body.to_vec());
        *response.status_mut() = status;
        *response.headers_mut() = headers;
        Ok(response)
    }

    fn error(&self, e: &reqwest::Error) -> ProxyError {
        if e.is_timeout() && !e.is_connect() {
            ProxyError::Timeout(self.timeout)
        } else {
            let mut reason = e.to_string();
            let mut source = std::error::Error::source(e);
            while let Some(cause) = source {
                reason = format!("{reason}: {cause}");
                source = cause.source();
            }
            ProxyError::Unreachable(reason)
        }
    }
}

/// `bytes=N-` becomes `bytes=N-(N + MEDIA_CHUNK - 1)`. Any other range is kept.
pub fn bounded_range(range: &str) -> Option<String> {
    let start: u64 = range.strip_prefix("bytes=")?.strip_suffix('-')?.parse().ok()?;
    Some(format!("bytes={start}-{}", start + MEDIA_CHUNK - 1))
}

/// The answer to "test connection" in the first-run wizard and the settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "result", rename_all = "snake_case")]
#[ts(export)]
pub enum ConnectionTest {
    Ok,
    /// The server is up and wants another token.
    Unauthorized,
    Unreachable {
        reason: String,
    },
    Timeout {
        seconds: u64,
    },
    /// Something answers at this address, but not a Replay Studio server.
    NotReplayStudio {
        status: u16,
    },
}

/// The answer to "sign in" in the first-run wizard and the settings. The device token never leaves Rust.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "result", rename_all = "snake_case")]
#[ts(export)]
pub enum Pairing {
    /// The server created a device token, now in the OS credential store.
    Paired {
        device: String,
    },
    WrongCredentials,
    TooManyAttempts {
        retry_after_s: u64,
    },
    /// The server refused the request, for example an empty device name. `error` says why.
    Refused {
        error: String,
    },
    Unreachable {
        reason: String,
    },
    Timeout {
        seconds: u64,
    },
    NotReplayStudio {
        status: u16,
    },
    /// `REPLAY_STUDIO_TOKEN` is set on this PC and would be sent instead of a new token, so none is created.
    EnvironmentOverride,
}

/// A device token the server just created, with the name it was given.
pub struct Paired {
    pub token: String,
    pub device: String,
}

/// Asks the server for a device token with a username and password, in one call. `replaces` is the token
/// this PC holds: the server swaps it for the new one instead of adding a device.
pub async fn pair(
    url: &ServerUrl,
    username: &str,
    password: &str,
    device: &str,
    replaces: Option<&str>,
    timeout: Duration,
) -> Result<Paired, Pairing> {
    let upstream = Upstream::new(url.as_str(), None, timeout);
    let body = serde_json::json!({ "username": username, "password": password, "name": device, "replaces": replaces });
    let mut request = http::Request::new(serde_json::to_vec(&body).unwrap_or_default());
    *request.method_mut() = http::Method::POST;
    *request.uri_mut() = http::Uri::from_static("/api/v1/auth/devices");
    request.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("application/json"));
    let answer = upstream.forward(request).await.map_err(|e| match e {
        ProxyError::Unauthorized => Pairing::WrongCredentials,
        ProxyError::Unreachable(reason) => Pairing::Unreachable { reason },
        ProxyError::Timeout(waited) => Pairing::Timeout { seconds: waited.as_secs() },
    })?;
    let json: serde_json::Value = serde_json::from_slice(answer.body()).unwrap_or_default();
    let text = |value: &serde_json::Value| value.as_str().map(str::to_owned);
    match answer.status() {
        StatusCode::CREATED => match (text(&json["token"]), text(&json["device"]["name"])) {
            (Some(token), Some(device)) => Ok(Paired { token, device }),
            _ => Err(Pairing::NotReplayStudio { status: 201 }),
        },
        StatusCode::TOO_MANY_REQUESTS => {
            let wait = answer.headers().get(header::RETRY_AFTER).and_then(|v| v.to_str().ok()?.parse().ok());
            Err(Pairing::TooManyAttempts { retry_after_s: wait.unwrap_or(0) })
        }
        status if status.is_client_error() && json["error"].is_string() => {
            Err(Pairing::Refused { error: text(&json["error"]).unwrap_or_default() })
        }
        status => Err(Pairing::NotReplayStudio { status: status.as_u16() }),
    }
}

/// Checks `/healthz`, then an endpoint that needs the token.
pub async fn test_connection(url: &ServerUrl, token: Option<String>, timeout: Duration) -> ConnectionTest {
    let upstream = Upstream::new(url.as_str(), token, timeout);
    let get = |path: &str| {
        let mut request = http::Request::new(Vec::new());
        *request.uri_mut() = http::Uri::try_from(path).unwrap_or_default();
        upstream.forward(request)
    };
    let failed = |e: ProxyError| match e {
        ProxyError::Unauthorized => ConnectionTest::Unauthorized,
        ProxyError::Unreachable(reason) => ConnectionTest::Unreachable { reason },
        ProxyError::Timeout(waited) => ConnectionTest::Timeout { seconds: waited.as_secs() },
    };
    match get("/healthz").await {
        Ok(health) if health.status() == StatusCode::OK && health.body() == b"ok" => {}
        Ok(other) => return ConnectionTest::NotReplayStudio { status: other.status().as_u16() },
        Err(e) => return failed(e),
    }
    match get("/api/v1/matches?limit=1").await {
        Ok(answer) if answer.status() == StatusCode::OK => ConnectionTest::Ok,
        Ok(other) => ConnectionTest::NotReplayStudio { status: other.status().as_u16() },
        Err(e) => failed(e),
    }
}
