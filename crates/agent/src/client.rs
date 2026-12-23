use reqwest::StatusCode;
use serde::Deserialize;
use serde_json::Value;
use store::{Ingested, MediaRequest, Sha256Hex};
use studio::Game;

#[derive(Debug, thiserror::Error)]
pub enum ClientError {
    #[error(transparent)]
    Http(#[from] reqwest::Error),
    #[error("server answered {status}: {message}")]
    Rejected { status: StatusCode, message: String },
}

/// What the server holds of a media file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct RemoteMedia {
    pub offset: u64,
    pub complete: bool,
}

pub(crate) enum Append {
    Accepted(RemoteMedia),
    /// The server holds a different number of bytes, for example after a lost reply.
    ResumeAt(u64),
    /// The finished file did not hash to the announced SHA-256. The server dropped it.
    Corrupted,
}

/// Talks to the `serve` HTTP API.
#[derive(Debug, Clone)]
pub struct Client {
    http: reqwest::Client,
    base: String,
    token: Option<String>,
}

impl Client {
    pub fn new(base_url: &str, token: Option<String>) -> Self {
        Self { http: reqwest::Client::new(), base: base_url.trim_end_matches('/').to_owned(), token }
    }

    pub async fn upload_log(&self, game: Game, log: Vec<u8>) -> Result<Ingested, ClientError> {
        self.post_log(log, self.request(reqwest::Method::POST, &format!("/api/v1/logs/{game}"))).await
    }

    /// Like `upload_log`, for a log already compressed with gzip. The server stores and hashes the log unpacked.
    pub async fn upload_gzip_log(&self, game: Game, gzip: Vec<u8>) -> Result<Ingested, ClientError> {
        let req = self
            .request(reqwest::Method::POST, &format!("/api/v1/logs/{game}"))
            .header(reqwest::header::CONTENT_ENCODING, "gzip");
        self.post_log(gzip, req).await
    }

    async fn post_log(&self, body: Vec<u8>, req: reqwest::RequestBuilder) -> Result<Ingested, ClientError> {
        let res = req.body(body).send().await?;
        serde_json::from_value(ok_json(res).await?).map_err(|e| rejected(StatusCode::OK, e.to_string()))
    }

    pub(crate) async fn begin(&self, req: &MediaRequest) -> Result<RemoteMedia, ClientError> {
        let body = serde_json::json!({
            "game": req.game, "match_id": req.match_id, "kind": req.kind, "sha256": req.sha256, "size": req.size,
            "match_start_offset_s": req.match_start_offset_s,
        });
        let res = self.request(reqwest::Method::POST, "/api/v1/media").json(&body).send().await?;
        serde_json::from_value(ok_json(res).await?).map_err(|e| rejected(StatusCode::OK, e.to_string()))
    }

    /// Announces a video for a match the server already has. `409` when the match has a video and `replace`
    /// is false.
    pub(crate) async fn attach(&self, req: &MediaRequest, replace: bool) -> Result<RemoteMedia, ClientError> {
        let body = serde_json::json!({
            "kind": req.kind, "sha256": req.sha256, "size": req.size,
            "match_start_offset_s": req.match_start_offset_s, "replace": replace,
        });
        let path = format!("/api/v1/matches/{}/{}/media", req.game, req.match_id);
        let res = self.request(reqwest::Method::POST, &path).json(&body).send().await?;
        serde_json::from_value(ok_json(res).await?).map_err(|e| rejected(StatusCode::OK, e.to_string()))
    }

    pub(crate) async fn append(&self, sha256: &Sha256Hex, offset: u64, chunk: Vec<u8>) -> Result<Append, ClientError> {
        let res = self
            .request(reqwest::Method::PATCH, &format!("/api/v1/media/{sha256}"))
            .header("upload-offset", offset)
            .body(chunk)
            .send()
            .await?;
        match res.status() {
            StatusCode::CONFLICT => {
                let body: Value = res.json().await?;
                match body["expected_offset"].as_u64() {
                    Some(at) => Ok(Append::ResumeAt(at)),
                    None => Err(rejected(StatusCode::CONFLICT, body["error"].to_string())),
                }
            }
            StatusCode::UNPROCESSABLE_ENTITY => Ok(Append::Corrupted),
            _ => {
                let body = ok_json(res).await?;
                Ok(Append::Accepted(serde_json::from_value(body).map_err(|e| rejected(StatusCode::OK, e.to_string()))?))
            }
        }
    }

    fn request(&self, method: reqwest::Method, path: &str) -> reqwest::RequestBuilder {
        let req = self.http.request(method, format!("{}{path}", self.base));
        match &self.token {
            Some(token) => req.bearer_auth(token),
            None => req,
        }
    }
}

async fn ok_json(res: reqwest::Response) -> Result<Value, ClientError> {
    let status = res.status();
    let body: Value = res.json().await.unwrap_or(Value::Null);
    if status.is_success() {
        Ok(body)
    } else {
        Err(rejected(status, body["error"].as_str().unwrap_or("no error message").to_owned()))
    }
}

fn rejected(status: StatusCode, message: String) -> ClientError {
    ClientError::Rejected { status, message }
}
