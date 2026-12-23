use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use reqwest::redirect::Policy;
use reqwest::{StatusCode, Url};
use serde::de::DeserializeOwned;
use tokio::sync::Mutex;
use tokio::time::Instant;

use super::wire::{GearResponse, MythicPlusRows, TalentsResponse};

pub const PRODUCTION_URL: &str = "https://parses.gg/api";

/// Builds change once a day, so six hours keeps the answer fresh enough and the requests rare.
pub const DEFAULT_TTL: Duration = Duration::from_secs(6 * 60 * 60);

/// parses.gg allows 20 requests a second. One every 50 ms stays under it however many callers wait.
pub const DEFAULT_MIN_GAP: Duration = Duration::from_millis(50);

const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);

/// Which slice of the field a build count is drawn from: everyone, so the sample is the whole pool.
pub const COHORT: &str = "all";

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("could not reach parses.gg: {0}")]
    Network(String),
    #[error("parses.gg answered {status} to /{path}")]
    Status { path: String, status: u16 },
    #[error("parses.gg answered /{path} with something unreadable: {reason}")]
    Decode { path: String, reason: String },
    #[error("`{0}` is not a usable parses.gg address")]
    BadBase(String),
}

struct Cached<T> {
    fetched: Instant,
    /// `None` when parses.gg answered 404, which it does for a spec and tier it holds nothing about.
    value: Option<Arc<T>>,
}

struct Cache<T>(HashMap<String, Cached<T>>);

impl<T> Default for Cache<T> {
    fn default() -> Self {
        Self(HashMap::new())
    }
}

#[derive(Default)]
struct State {
    last_request: Option<Instant>,
    rows: Cache<MythicPlusRows>,
    talents: Cache<TalentsResponse>,
    gear: Cache<GearResponse>,
}

/// Reads the open parses.gg API. Answers are kept for `ttl`, a 404 included, and requests leave at least `min_gap`
/// apart. Clones share the cache.
#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
    base: Url,
    ttl: Duration,
    min_gap: Duration,
    state: Arc<Mutex<State>>,
}

impl Client {
    pub fn new() -> Result<Self, Error> {
        Self::with_base_url(PRODUCTION_URL)
    }

    /// `base` is the address of `/api`, for example `http://127.0.0.1:8080/api`.
    pub fn with_base_url(base: &str) -> Result<Self, Error> {
        let http = reqwest::Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .redirect(Policy::none())
            .user_agent(concat!("replay-studio/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|e| Error::Network(e.without_url().to_string()))?;
        let base = Url::parse(base).map_err(|_| Error::BadBase(base.to_owned()))?;
        if base.cannot_be_a_base() {
            return Err(Error::BadBase(base.to_string()));
        }
        Ok(Self { http, base, ttl: DEFAULT_TTL, min_gap: DEFAULT_MIN_GAP, state: Arc::default() })
    }

    #[must_use]
    pub fn with_ttl(mut self, ttl: Duration) -> Self {
        self.ttl = ttl;
        self
    }

    #[must_use]
    pub fn with_min_gap(mut self, min_gap: Duration) -> Self {
        self.min_gap = min_gap;
        self
    }

    /// Every Mythic+ row of `GET /builds`: which spec has parses at which tier and season, with how many.
    pub async fn mythic_plus_rows(&self) -> Result<Arc<MythicPlusRows>, Error> {
        Ok(self.fetch(&["builds"], &[], |s| &mut s.rows).await?.unwrap_or_default())
    }

    /// `None` when parses.gg holds no talent build for this spec at this tier.
    pub async fn talents(
        &self,
        spec_id: u32,
        tier: &str,
        partition: &str,
    ) -> Result<Option<Arc<TalentsResponse>>, Error> {
        self.fetch(
            &["builds", &spec_id.to_string(), tier, "talents"],
            &[("partition", partition), ("cohort", COHORT)],
            |s| &mut s.talents,
        )
        .await
    }

    /// `None` when parses.gg holds no gear for this spec at this tier.
    pub async fn gear(&self, spec_id: u32, tier: &str, partition: &str) -> Result<Option<Arc<GearResponse>>, Error> {
        self.fetch(
            &["builds", &spec_id.to_string(), tier, "gear"],
            &[("partition", partition), ("cohort", COHORT)],
            |s| &mut s.gear,
        )
        .await
    }

    /// The lock is held across the request: concurrent callers for the same address wait and then read the cache,
    /// and every request leaves `min_gap` after the last.
    async fn fetch<T: DeserializeOwned>(
        &self,
        segments: &[&str],
        query: &[(&str, &str)],
        cache: impl Fn(&mut State) -> &mut Cache<T>,
    ) -> Result<Option<Arc<T>>, Error> {
        let mut url = self.base.clone();
        url.path_segments_mut().map_err(|()| Error::BadBase(self.base.to_string()))?.pop_if_empty().extend(segments);
        if !query.is_empty() {
            url.query_pairs_mut().extend_pairs(query);
        }
        let key = url.as_str().to_owned();
        let path = segments.join("/");

        let mut state = self.state.lock().await;
        let state = &mut *state;
        if let Some(hit) = cache(state).0.get(&key).filter(|c| c.fetched.elapsed() < self.ttl) {
            return Ok(hit.value.clone());
        }
        if let Some(last) = state.last_request {
            tokio::time::sleep_until(last + self.min_gap).await;
        }
        let response = self.http.get(url).send().await;
        state.last_request = Some(Instant::now());
        let response = response.map_err(|e| Error::Network(e.without_url().to_string()))?;
        let value = match response.status() {
            StatusCode::NOT_FOUND => None,
            status if status.is_success() => {
                let bytes = response.bytes().await.map_err(|e| Error::Network(e.without_url().to_string()))?;
                let parsed = serde_json::from_slice(&bytes)
                    .map_err(|e| Error::Decode { path: path.clone(), reason: e.to_string() })?;
                Some(Arc::new(parsed))
            }
            status => return Err(Error::Status { path, status: status.as_u16() }),
        };
        cache(state).0.insert(key, Cached { fetched: Instant::now(), value: value.clone() });
        Ok(value)
    }
}
