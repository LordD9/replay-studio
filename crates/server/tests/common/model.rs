//! A fake OpenAI-compatible model: it records what it is sent and answers from a script.

use std::collections::VecDeque;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use axum::Json;
use axum::Router;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, Uri, header};
use axum::routing::post;
use serde_json::{Value, json};
use tokio::net::TcpListener;
use tokio::sync::Notify;

/// What the fake model received in one request.
#[derive(Debug, Clone)]
pub struct Seen {
    pub path: String,
    pub authorization: Option<String>,
    pub body: Value,
}

#[derive(Clone)]
pub struct Fake {
    seen: Arc<Mutex<Vec<Seen>>>,
    script: Arc<Mutex<VecDeque<(StatusCode, String)>>>,
    /// When set, a request waits for `notify_one` before it is answered.
    pub release: Option<Arc<Notify>>,
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Fake {
    pub fn seen(&self) -> Vec<Seen> {
        locked(&self.seen).clone()
    }

    pub fn requests(&self) -> usize {
        locked(&self.seen).len()
    }
}

async fn answer(
    State(fake): State<Fake>,
    uri: Uri,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> (StatusCode, String) {
    locked(&fake.seen).push(Seen {
        path: uri.path().to_owned(),
        authorization: headers.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()).map(str::to_owned),
        body,
    });
    if let Some(release) = &fake.release {
        release.notified().await;
    }
    locked(&fake.script)
        .pop_front()
        .unwrap_or((StatusCode::INTERNAL_SERVER_ERROR, "no answer left in the script".to_owned()))
}

/// Serves `/v1/chat/completions`, answering each request with the next entry of `script`.
pub async fn fake_model(
    script: Vec<(StatusCode, String)>,
    hold: bool,
) -> Result<(Fake, SocketAddr), Box<dyn std::error::Error>> {
    let fake =
        Fake { seen: Arc::default(), script: Arc::new(Mutex::new(script.into())), release: hold.then(Arc::default) };
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let router = Router::new().route("/v1/chat/completions", post(answer)).with_state(fake.clone());
    tokio::spawn(async move {
        let _ = axum::serve(listener, router).await;
    });
    Ok((fake, addr))
}

/// A chat completion whose message is `content`, with the token counts a model reports.
pub fn completion(content: impl ToString, prompt_tokens: u32, completion_tokens: u32) -> (StatusCode, String) {
    let body = json!({
        "choices": [{ "message": { "role": "assistant", "content": content.to_string() } }],
        "usage": { "prompt_tokens": prompt_tokens, "completion_tokens": completion_tokens },
    });
    (StatusCode::OK, body.to_string())
}
