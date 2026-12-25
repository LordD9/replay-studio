use std::fmt;
use std::net::IpAddr;
use std::str::FromStr;
use std::time::Duration;

use reqwest::{Url, redirect};
use serde_json::Value;

/// The League of Legends Live Client Data API endpoint exposed while a match is running.
const RIOT_LIVE_URL: &str = "https://127.0.0.1:2999/liveclientdata/allgamedata";

/// A Live Client Data URL on this PC: a loopback IP, not a name a hosts file could send elsewhere. The client
/// serves a self-signed certificate, so the poller skips the certificate check, which is only safe on this machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoopbackUrl(String);

impl LoopbackUrl {
    pub fn riot() -> Self {
        Self(RIOT_LIVE_URL.to_owned())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotLoopback;

impl fmt::Display for NotLoopback {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the Live Client Data URL must be http(s) on a loopback IP, with no user or password")
    }
}

impl std::error::Error for NotLoopback {}

impl FromStr for LoopbackUrl {
    type Err = NotLoopback;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let url = Url::parse(s).map_err(|_| NotLoopback)?;
        let loopback = url
            .host_str()
            .is_some_and(|host| host.trim_matches(['[', ']']).parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback()));
        let anonymous = url.username().is_empty() && url.password().is_none();
        if loopback && anonymous && matches!(url.scheme(), "http" | "https") {
            Ok(Self(url.into()))
        } else {
            Err(NotLoopback)
        }
    }
}

/// Summary of the most recent snapshot returned by [`LiveLolTail::poll`].
#[derive(Debug, Clone, PartialEq)]
pub struct LiveLolUpdate {
    pub match_id: String,
    /// Local time of this PC, `YYYY-MM-DDTHH:mm:ss`.
    pub started_at: String,
    pub duration_s: f64,
    pub over: bool,
}

/// Polls the League of Legends Live Client Data API and buffers snapshots as JSONL.
#[derive(Debug)]
pub struct LiveLolTail {
    url: String,
    client: reqwest::Client,
    max_bytes: usize,
    match_id: Option<String>,
    started_at: Option<String>,
    buf: Vec<u8>,
    last_game_time: Option<f64>,
    ended: bool,
}

impl LiveLolTail {
    pub fn new(url: LoopbackUrl, max_bytes: usize) -> Self {
        let client = reqwest::Client::builder()
            .danger_accept_invalid_certs(true)
            .redirect(redirect::Policy::none())
            .no_proxy()
            .timeout(Duration::from_secs(2))
            .build()
            .unwrap_or_default();
        Self {
            url: url.0,
            client,
            max_bytes,
            match_id: None,
            started_at: None,
            buf: Vec::new(),
            last_game_time: None,
            ended: false,
        }
    }

    pub fn set_url(&mut self, url: LoopbackUrl) {
        self.url = url.0;
    }

    /// Queries the Live Client Data API once. Returns `None` if the endpoint is unreachable,
    /// returns a non-2xx status, or returns a body that is not a valid game snapshot.
    pub async fn poll(&mut self) -> Option<LiveLolUpdate> {
        let res = self.client.get(&self.url).send().await.ok()?;
        if !res.status().is_success() {
            return None;
        }
        let mut val: Value = res.json().await.ok()?;
        let obj = val.as_object_mut()?;
        let game_time = obj.get("gameData")?.get("gameTime")?.as_f64()?;
        let is_over = obj.get("events").and_then(|e| e.get("Events")).and_then(Value::as_array).is_some_and(|events| {
            events.iter().any(|ev| ev.get("EventName").and_then(Value::as_str) == Some("GameEnd"))
        });

        let (match_id, started_at) = match (&self.match_id, &self.started_at) {
            (Some(id), Some(started)) => (id.clone(), started.clone()),
            _ => {
                let started = jiff::Timestamp::now()
                    .to_zoned_datetime(jiff::tz::TimeZone::system())
                    .datetime()
                    .to_string()
                    .chars()
                    .take(19)
                    .collect::<String>();
                let slug = local_champion_slug(obj);
                let id = format!("lol-{}-{slug}", started.replace([':', '-'], ""));
                self.started_at = Some(started.clone());
                self.match_id = Some(id.clone());
                (id, started)
            }
        };

        let duplicate = self.last_game_time.is_some_and(|prev| (game_time - prev).abs() < f64::EPSILON);
        if !duplicate || is_over {
            obj.insert("matchId".to_owned(), Value::String(match_id.clone()));
            obj.insert("startedAt".to_owned(), Value::String(started_at.clone()));
            if let Ok(line) = serde_json::to_vec(&val)
                && self.buf.len() + line.len() < self.max_bytes
            {
                self.buf.extend_from_slice(&line);
                self.buf.push(b'\n');
            }
            self.last_game_time = Some(game_time);
            self.ended |= is_over;
        }

        Some(LiveLolUpdate { match_id, started_at, duration_s: game_time, over: self.ended })
    }

    pub fn has_match(&self) -> bool {
        !self.buf.is_empty()
    }

    /// Returns the buffered `(match_id, jsonl)` and resets internal state for the next match.
    pub fn take_log(&mut self) -> Option<(String, Vec<u8>)> {
        let match_id = self.match_id.take();
        self.started_at = None;
        let buf = std::mem::take(&mut self.buf);
        self.last_game_time = None;
        self.ended = false;
        if buf.is_empty() {
            return None;
        }
        Some((match_id?, buf))
    }
}

fn non_empty_str<'a>(obj: &'a serde_json::Map<String, Value>, key: &str) -> Option<&'a str> {
    obj.get(key).and_then(Value::as_str).filter(|s| !s.is_empty())
}

fn local_champion_slug(root: &serde_json::Map<String, Value>) -> String {
    let Some(active) = root.get("activePlayer").and_then(Value::as_object) else {
        return "unknown".to_owned();
    };
    let active_ids = [
        non_empty_str(active, "riotId"),
        non_empty_str(active, "riotIdGameName"),
        non_empty_str(active, "summonerName"),
    ];
    let Some(players) = root.get("allPlayers").and_then(Value::as_array) else {
        return "unknown".to_owned();
    };
    for player in players.iter().filter_map(Value::as_object) {
        let player_ids = [
            non_empty_str(player, "riotId"),
            non_empty_str(player, "riotIdGameName"),
            non_empty_str(player, "summonerName"),
        ];
        let matched = active_ids.iter().flatten().any(|aid| player_ids.iter().flatten().any(|pid| pid == aid));
        if matched && let Some(champ) = non_empty_str(player, "championName") {
            let slug = lol::champion_slug(champ);
            if !slug.is_empty() {
                return slug;
            }
        }
    }
    "unknown".to_owned()
}
