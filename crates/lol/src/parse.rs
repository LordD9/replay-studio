use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

use crate::analysis;
use crate::model::{
    ItemTiming, LolEvent, LolItem, LolMatch, LolPlayer, LolTimelinePoint, Outcome, Position, Team, champion_slug,
};

#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("no valid Live Client Data snapshots found")]
    Empty,
    #[error("invalid JSON on line {line}: {source}")]
    Json {
        line: usize,
        #[source]
        source: serde_json::Error,
    },
}

/// Raw snapshot shape from `https://127.0.0.1:2999/liveclientdata/allgamedata`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawSnapshot {
    #[serde(default)]
    match_id: Option<String>,
    #[serde(default)]
    started_at: Option<String>,
    active_player: RawActivePlayer,
    #[serde(default)]
    all_players: Vec<RawPlayer>,
    #[serde(default)]
    events: RawEvents,
    game_data: RawGameData,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawActivePlayer {
    #[serde(default)]
    riot_id: Option<String>,
    #[serde(default)]
    riot_id_game_name: Option<String>,
    #[serde(default)]
    summoner_name: Option<String>,
    #[serde(default)]
    level: u32,
    #[serde(default)]
    current_gold: f64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawPlayer {
    #[serde(default)]
    riot_id: Option<String>,
    #[serde(default)]
    riot_id_game_name: Option<String>,
    #[serde(default)]
    summoner_name: Option<String>,
    #[serde(default)]
    champion_name: String,
    #[serde(default)]
    team: String,
    #[serde(default)]
    position: String,
    #[serde(default)]
    is_bot: bool,
    #[serde(default)]
    level: u32,
    #[serde(default)]
    scores: RawScores,
    #[serde(default)]
    items: Vec<RawItem>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawScores {
    #[serde(default)]
    kills: u32,
    #[serde(default)]
    deaths: u32,
    #[serde(default)]
    assists: u32,
    #[serde(default)]
    creep_score: u32,
    #[serde(default)]
    ward_score: f64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawItem {
    #[serde(default)]
    item_id: u32,
    #[serde(default)]
    display_name: String,
    #[serde(default)]
    count: u32,
    #[serde(default)]
    price: u32,
    #[serde(default)]
    slot: u8,
}

#[derive(Debug, Default, Deserialize)]
struct RawEvents {
    #[serde(default, rename = "Events")]
    events: Vec<RawEvent>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct RawEvent {
    #[serde(default, rename = "EventID")]
    event_id: u64,
    #[serde(default)]
    event_name: String,
    #[serde(default)]
    event_time: f64,
    #[serde(default)]
    killer_name: Option<String>,
    #[serde(default)]
    victim_name: Option<String>,
    #[serde(default)]
    assisters: Vec<String>,
    #[serde(default)]
    turret_killed: Option<String>,
    #[serde(default)]
    inhib_killed: Option<String>,
    #[serde(default)]
    dragon_type: Option<String>,
    #[serde(default)]
    multi_kill_length: Option<u32>,
    #[serde(default)]
    result: Option<String>,
    #[serde(default)]
    stolen: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawGameData {
    #[serde(default)]
    game_mode: Option<String>,
    #[serde(default)]
    game_time: f64,
    #[serde(default)]
    map_name: Option<String>,
}

fn pick_name(riot_id: Option<&str>, riot_id_game_name: Option<&str>, summoner: Option<&str>) -> String {
    for candidate in [riot_id, riot_id_game_name, summoner].into_iter().flatten() {
        let trimmed = candidate.trim();
        if !trimmed.is_empty() {
            return trimmed.to_owned();
        }
    }
    String::new()
}

fn name_matches(a: &str, b: &str) -> bool {
    if a.is_empty() || b.is_empty() {
        return false;
    }
    if a.eq_ignore_ascii_case(b) {
        return true;
    }
    // Live Client Data events sometimes omit `#TAG` while `riotId` includes it.
    let base_a = a.split('#').next().unwrap_or(a);
    let base_b = b.split('#').next().unwrap_or(b);
    base_a.eq_ignore_ascii_case(base_b)
}

/// Threshold above which an item is tracked as a completed power spike.
const COMPLETED_ITEM_MIN_PRICE: u32 = 2000;

/// Parse a Live Client Data JSONL recording or a wrapped Riot Match-V5 JSON document into a `LolMatch`.
pub fn parse(input: &str) -> Result<LolMatch, ParseError> {
    let head = input.trim_start();
    if head.starts_with('{')
        && let Ok(val) = serde_json::from_str::<serde_json::Value>(head)
    {
        match val.get("format").and_then(serde_json::Value::as_str) {
            Some("riot_match_v5") => return crate::match_v5::parse_match_v5(head),
            Some("lol_lcu") => return crate::lcu::parse_lcu(head),
            _ => {}
        }
    }

    let mut snapshots: Vec<RawSnapshot> = Vec::new();
    for (idx, line) in input.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let snap: RawSnapshot =
            serde_json::from_str(trimmed).map_err(|source| ParseError::Json { line: idx + 1, source })?;
        snapshots.push(snap);
    }
    let Some(last) = snapshots.last() else {
        return Err(ParseError::Empty);
    };

    let local_riot_id = pick_name(
        last.active_player.riot_id.as_deref(),
        last.active_player.riot_id_game_name.as_deref(),
        last.active_player.summoner_name.as_deref(),
    );
    let local_game_name = last.active_player.riot_id_game_name.as_deref().unwrap_or(&local_riot_id).to_owned();

    // Merge events across all snapshots keyed by event_id so none are lost or duplicated.
    let mut events_by_id: BTreeMap<u64, LolEvent> = BTreeMap::new();
    let mut timeline: Vec<LolTimelinePoint> = Vec::with_capacity(snapshots.len());
    let mut seen_items: BTreeSet<u32> = BTreeSet::new();
    let mut item_timings: Vec<ItemTiming> = Vec::new();
    let mut match_id = snapshots.iter().find_map(|s| s.match_id.clone());
    let mut started_at = snapshots.iter().find_map(|s| s.started_at.clone());

    for snap in &snapshots {
        if match_id.is_none() {
            match_id = snap.match_id.clone();
        }
        if started_at.is_none() {
            started_at = snap.started_at.clone();
        }
        for ev in &snap.events.events {
            events_by_id.entry(ev.event_id).or_insert_with(|| LolEvent {
                event_id: ev.event_id,
                event_name: ev.event_name.clone(),
                t_s: ev.event_time,
                killer_name: ev.killer_name.clone(),
                victim_name: ev.victim_name.clone(),
                assisters: ev.assisters.clone(),
                turret_killed: ev.turret_killed.clone(),
                inhib_killed: ev.inhib_killed.clone(),
                dragon_type: ev.dragon_type.clone(),
                multi_kill_length: ev.multi_kill_length,
                result: ev.result.clone(),
                stolen: ev.stolen.as_deref().map(|s| s.eq_ignore_ascii_case("true")),
            });
        }

        if let Some(me) = snap.all_players.iter().find(|p| {
            let p_name = pick_name(p.riot_id.as_deref(), p.riot_id_game_name.as_deref(), p.summoner_name.as_deref());
            name_matches(&p_name, &local_riot_id) || name_matches(&p_name, &local_game_name)
        }) {
            timeline.push(LolTimelinePoint {
                t_s: snap.game_data.game_time,
                level: snap.active_player.level.max(me.level),
                current_gold: snap.active_player.current_gold,
                creep_score: me.scores.creep_score,
                kills: me.scores.kills,
                deaths: me.scores.deaths,
                assists: me.scores.assists,
                ward_score: me.scores.ward_score,
            });
            for item in &me.items {
                if item.price >= COMPLETED_ITEM_MIN_PRICE && seen_items.insert(item.item_id) {
                    item_timings.push(ItemTiming {
                        t_s: snap.game_data.game_time.max(0.0).round() as u32,
                        item_id: item.item_id,
                        display_name: item.display_name.clone(),
                        price: item.price,
                    });
                }
            }
        }
    }

    let events: Vec<LolEvent> = events_by_id.into_values().collect();
    let players: Vec<LolPlayer> = last
        .all_players
        .iter()
        .map(|p| {
            let riot_id = pick_name(p.riot_id.as_deref(), p.riot_id_game_name.as_deref(), p.summoner_name.as_deref());
            let is_local = name_matches(&riot_id, &local_riot_id) || name_matches(&riot_id, &local_game_name);
            LolPlayer {
                riot_id,
                champion_slug: champion_slug(&p.champion_name),
                champion_name: p.champion_name.clone(),
                team: Team::from_riot(&p.team),
                position: Position::from_riot(&p.position),
                is_local,
                is_ai: p.is_bot,
                level: p.level,
                kills: p.scores.kills,
                deaths: p.scores.deaths,
                assists: p.scores.assists,
                creep_score: p.scores.creep_score,
                ward_score: p.scores.ward_score,
                items: p
                    .items
                    .iter()
                    .map(|it| LolItem {
                        item_id: it.item_id,
                        display_name: it.display_name.clone(),
                        count: it.count,
                        price: it.price,
                        slot: it.slot,
                    })
                    .collect(),
            }
        })
        .collect();

    let outcome = events
        .iter()
        .rev()
        .find(|e| e.event_name == "GameEnd")
        .and_then(|e| e.result.as_deref())
        .map_or(Outcome::Incomplete, |res| {
            if res.eq_ignore_ascii_case("Win") {
                Outcome::Win
            } else if res.eq_ignore_ascii_case("Lose") || res.eq_ignore_ascii_case("Loss") {
                Outcome::Loss
            } else {
                Outcome::Incomplete
            }
        });

    let duration_s = events
        .iter()
        .map(|e| e.t_s)
        .chain(std::iter::once(last.game_data.game_time))
        .fold(0.0_f64, f64::max);

    let local_names: Vec<String> = [&local_riot_id, &local_game_name]
        .into_iter()
        .filter(|s| !s.is_empty())
        .cloned()
        .collect();

    let kpis = analysis::compute_kpis(&players, &events, &timeline, duration_s, &local_names, item_timings);
    let highlights = analysis::compute_highlights(&players, &events, duration_s, &local_names);

    let derived_id = match_id.unwrap_or_else(|| {
        let champ = players.iter().find(|p| p.is_local).map_or("unknown", |p| p.champion_slug.as_str());
        let stamp = started_at.as_deref().unwrap_or("live");
        format!("lol-{stamp}-{champ}")
    });

    Ok(LolMatch {
        match_id: derived_id,
        started_at,
        game_mode: last.game_data.game_mode.clone(),
        map_name: last.game_data.map_name.clone(),
        duration_s,
        outcome,
        players,
        events,
        timeline,
        kpis,
        highlights,
    })
}

pub(crate) fn matches_any(name: Option<&str>, targets: &[String]) -> bool {
    let Some(name) = name else { return false };
    targets.iter().any(|t| name_matches(name, t))
}
