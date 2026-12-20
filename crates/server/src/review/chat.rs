//! One call to an OpenAI-compatible `/chat/completions` endpoint that answers in JSON.

use std::time::Duration;

use reqwest::redirect::Policy;
use serde::{Deserialize, Serialize};
use serde_json::json;
use store::Agent;
use studio::TokenUsage;

/// A review answer is a few chapters and a diagram, plus the reasoning of models that count it in the same
/// budget (Mistral 5 Flash). It keeps a runaway answer from costing more.
const MAX_TOKENS: u32 = 64_000;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15 * 60);
/// Enough of an error body to say why the model refused, short enough for the UI.
const MAX_REASON_CHARS: usize = 400;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
enum Role {
    System,
    User,
    Assistant,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(super) enum Part {
    Text { text: String },
    ImageUrl { image_url: ImageUrl },
}

#[derive(Debug, Clone, Serialize)]
pub(super) struct ImageUrl {
    url: String,
}

impl Part {
    pub(super) fn text(text: impl Into<String>) -> Self {
        Part::Text { text: text.into() }
    }

    /// A JPEG as a `data:` URL, which every OpenAI-compatible vision API accepts.
    pub(super) fn jpeg(base64: &str) -> Self {
        Part::ImageUrl { image_url: ImageUrl { url: format!("data:image/jpeg;base64,{base64}") } }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
enum Content {
    Text(String),
    Parts(Vec<Part>),
}

#[derive(Debug, Clone, Serialize)]
pub(super) struct Message {
    role: Role,
    content: Content,
}

impl Message {
    pub(super) fn system(text: impl Into<String>) -> Self {
        Self { role: Role::System, content: Content::Text(text.into()) }
    }

    pub(super) fn user(text: impl Into<String>) -> Self {
        Self { role: Role::User, content: Content::Text(text.into()) }
    }

    pub(super) fn user_parts(parts: Vec<Part>) -> Self {
        Self { role: Role::User, content: Content::Parts(parts) }
    }

    pub(super) fn assistant(text: impl Into<String>) -> Self {
        Self { role: Role::Assistant, content: Content::Text(text.into()) }
    }
}

/// What the model said and what it cost.
pub(super) struct Reply {
    pub content: String,
    pub usage: TokenUsage,
}

#[derive(Deserialize)]
struct Completion {
    #[serde(default)]
    choices: Vec<Choice>,
    usage: Option<Usage>,
}

#[derive(Deserialize)]
struct Choice {
    message: Answer,
}

#[derive(Deserialize)]
struct Answer {
    content: Option<AnswerContent>,
}

/// Reasoning models such as Mistral 5 Flash answer with a list of parts, their `thinking` first, then the
/// `text`; the others with a string.
#[derive(Deserialize)]
#[serde(untagged)]
enum AnswerContent {
    Text(String),
    Parts(Vec<AnswerPart>),
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum AnswerPart {
    Text {
        text: String,
    },
    #[serde(other)]
    Other,
}

impl AnswerContent {
    fn text(self) -> Option<String> {
        match self {
            AnswerContent::Text(text) => Some(text),
            AnswerContent::Parts(parts) => {
                let text: String = parts
                    .into_iter()
                    .filter_map(|p| match p {
                        AnswerPart::Text { text } => Some(text),
                        AnswerPart::Other => None,
                    })
                    .collect();
                (!text.is_empty()).then_some(text)
            }
        }
    }
}

#[derive(Deserialize)]
struct Usage {
    #[serde(default)]
    prompt_tokens: u32,
    #[serde(default)]
    completion_tokens: u32,
}

pub(super) struct Chat {
    client: reqwest::Client,
    endpoint: String,
    model: String,
    token: Option<String>,
}

fn short(text: &str) -> String {
    text.trim().chars().take(MAX_REASON_CHARS).collect()
}

impl Chat {
    pub(super) fn new(agent: &Agent) -> Result<Self, String> {
        let client = reqwest::Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .redirect(Policy::none())
            .build()
            .map_err(|e| short(&e.without_url().to_string()))?;
        Ok(Self {
            client,
            endpoint: format!("{}/chat/completions", agent.url.trim_end_matches('/')),
            model: agent.model.clone(),
            token: agent.token.clone(),
        })
    }

    pub(super) async fn complete(&self, messages: &[Message]) -> Result<Reply, String> {
        let failed = |e: reqwest::Error| short(&e.without_url().to_string());
        let mut request = self.client.post(&self.endpoint).json(&json!({
            "model": self.model,
            "stream": false,
            "max_tokens": MAX_TOKENS,
            "response_format": { "type": "json_object" },
            "messages": messages,
        }));
        if let Some(token) = &self.token {
            request = request.bearer_auth(token);
        }
        let response = request.send().await.map_err(failed)?;
        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(format!("HTTP {status}: {}", short(&body)));
        }
        let completion: Completion = response.json().await.map_err(failed)?;
        let content = completion
            .choices
            .into_iter()
            .next()
            .and_then(|c| c.message.content)
            .and_then(AnswerContent::text)
            .ok_or_else(|| "the model answered with no content".to_owned())?;
        let usage = completion
            .usage
            .map(|u| TokenUsage { prompt_tokens: u.prompt_tokens, completion_tokens: u.completion_tokens })
            .unwrap_or_default();
        Ok(Reply { content, usage })
    }
}
