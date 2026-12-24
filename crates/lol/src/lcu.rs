use std::collections::BTreeMap;

use serde::Deserialize;

use crate::analysis;
use crate::match_v5::{epoch_ms_to_iso, map_name_from_id, resolve_name, team_from_id};
use crate::model::{
    LolEvent, LolItem, LolMatch, LolPlayer, LolTimelinePoint, Outcome, Position, champion_slug,
};
use crate::parse::ParseError;

#[derive(Debug, Deserialize)]
struct RawLcuWrapper {
    #[serde(rename = "format")]
    _format: String,
    puuid: String,
    #[serde(default)]
    champions: BTreeMap<String, String>,
    game: RawLcuGame,
    #[serde(default)]
    timeline: Option<RawLcuTimeline>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawLcuGame {
    game_id: u64,
    #[serde(default)]
    game_creation: i64,
    #[serde(default)]
    game_duration: u64,
    #[serde(default)]
    game_mode: Option<String>,
    #[serde(default)]
    map_id: Option<u32>,
    #[serde(default)]
    participant_identities: Vec<RawLcuIdentity>,
    #[serde(default)]
    participants: Vec<RawLcuParticipant>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawLcuIdentity {
    participant_id: u32,
    player: RawLcuPlayerIdentity,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawLcuPlayerIdentity {
    #[serde(default)]
    puuid: String,
    #[serde(default)]
    game_name: Option<String>,
    #[serde(default)]
    tag_line: Option<String>,
    #[serde(default)]
    summoner_name: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawLcuParticipant {
    participant_id: u32,
    team_id: u32,
    champion_id: u32,
    #[serde(default)]
    stats: RawLcuStats,
    #[serde(default)]
    timeline: RawLcuParticipantTimeline,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawLcuStats {
    #[serde(default)]
    win: Option<bool>,
    #[serde(default)]
    kills: u32,
    #[serde(default)]
    deaths: u32,
    #[serde(default)]
    assists: u32,
    #[serde(default)]
    total_minions_killed: u32,
    #[serde(default)]
    neutral_minions_killed: u32,
    #[serde(default)]
    vision_score: u32,
    #[serde(default)]
    champ_level: u32,
    #[serde(default)]
    item0: u32,
    #[serde(default)]
    item1: u32,
    #[serde(default)]
    item2: u32,
    #[serde(default)]
    item3: u32,
    #[serde(default)]
    item4: u32,
    #[serde(default)]
    item5: u32,
    #[serde(default)]
    item6: u32,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawLcuParticipantTimeline {
    #[serde(default)]
    lane: String,
    #[serde(default)]
    role: String,
}

#[derive(Debug, Deserialize)]
struct RawLcuTimeline {
    #[serde(default)]
    frames: Vec<RawLcuFrame>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawLcuFrame {
    #[serde(default)]
    timestamp: i64,
    #[serde(default)]
    participant_frames: BTreeMap<String, RawLcuParticipantFrame>,
    #[serde(default)]
    events: Vec<RawLcuEvent>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawLcuParticipantFrame {
    #[serde(default)]
    level: u32,
    #[serde(default)]
    current_gold: f64,
    #[serde(default)]
    minions_killed: u32,
    #[serde(default)]
    jungle_minions_killed: u32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawLcuEvent {
    #[serde(default, rename = "type")]
    event_type: String,
    #[serde(default)]
    timestamp: i64,
    #[serde(default)]
    killer_id: Option<u32>,
    #[serde(default)]
    victim_id: Option<u32>,
    #[serde(default)]
    assisting_participant_ids: Vec<u32>,
    #[serde(default)]
    monster_type: Option<String>,
    #[serde(default)]
    monster_sub_type: Option<String>,
    #[serde(default)]
    building_type: Option<String>,
    #[serde(default)]
    lane_type: Option<String>,
}

fn identity_name(p: &RawLcuPlayerIdentity) -> String {
    let gn = p.game_name.as_deref().map(str::trim).unwrap_or("");
    let tl = p.tag_line.as_deref().map(str::trim).unwrap_or("");
    if !gn.is_empty() && !tl.is_empty() {
        return format!("{gn}#{tl}");
    }
    if !gn.is_empty() {
        return gn.to_owned();
    }
    p.summoner_name.as_deref().map(str::trim).unwrap_or("").to_owned()
}

fn position_from_lcu(lane: &str, role: &str) -> Position {
    match (lane.to_ascii_uppercase().as_str(), role.to_ascii_uppercase().as_str()) {
        ("TOP", _) => Position::Top,
        ("JUNGLE", _) => Position::Jungle,
        ("MIDDLE" | "MID", _) => Position::Middle,
        ("BOTTOM" | "BOT", "DUO_SUPPORT" | "SUPPORT") => Position::Support,
        ("BOTTOM" | "BOT", _) => Position::Bottom,
        (_, "DUO_SUPPORT" | "SUPPORT") => Position::Support,
        _ => Position::Unknown,
    }
}

/// Parse a wrapped local LCU match-history JSON document
/// (`{"format":"lol_lcu","puuid":...,"champions":{...},"game":{...},"timeline":{...}}`).
pub fn parse_lcu(input: &str) -> Result<LolMatch, ParseError> {
    let wrapper: RawLcuWrapper =
        serde_json::from_str(input).map_err(|source| ParseError::Json { line: 1, source })?;

    let mut id_to_puuid: BTreeMap<u32, String> = BTreeMap::new();
    let mut id_to_name: BTreeMap<u32, String> = BTreeMap::new();
    for ident in &wrapper.game.participant_identities {
        id_to_puuid.insert(ident.participant_id, ident.player.puuid.clone());
        let name = identity_name(&ident.player);
        if !name.is_empty() {
            id_to_name.insert(ident.participant_id, name);
        }
    }

    let mut local_pid: Option<u32> = None;
    let mut local_win: Option<bool> = None;
    let mut local_names: Vec<String> = Vec::new();

    let players: Vec<LolPlayer> = wrapper
        .game
        .participants
        .iter()
        .map(|p| {
            let pid = p.participant_id;
            let riot_id = id_to_name.get(&pid).cloned().unwrap_or_default();
            let puuid = id_to_puuid.get(&pid).map(String::as_str).unwrap_or("");
            let is_local = !wrapper.puuid.is_empty() && puuid == wrapper.puuid;
            if is_local {
                local_pid = Some(pid);
                local_win = p.stats.win;
                if !riot_id.is_empty() {
                    local_names.push(riot_id.clone());
                    if let Some(base) = riot_id.split('#').next()
                        && !base.is_empty()
                        && base != riot_id
                    {
                        local_names.push(base.to_owned());
                    }
                }
            }
            let champion_name = wrapper
                .champions
                .get(&p.champion_id.to_string())
                .cloned()
                .unwrap_or_else(|| format!("Champion{}", p.champion_id));
            let items: Vec<LolItem> = [
                p.stats.item0,
                p.stats.item1,
                p.stats.item2,
                p.stats.item3,
                p.stats.item4,
                p.stats.item5,
                p.stats.item6,
            ]
            .into_iter()
            .enumerate()
            .filter(|(_, id)| *id != 0)
            .map(|(slot, item_id)| LolItem {
                item_id,
                display_name: format!("Item {item_id}"),
                count: 1,
                price: 0,
                slot: slot as u8,
            })
            .collect();

            LolPlayer {
                riot_id,
                champion_slug: champion_slug(&champion_name),
                champion_name,
                team: team_from_id(p.team_id),
                position: position_from_lcu(&p.timeline.lane, &p.timeline.role),
                is_local,
                is_ai: false,
                level: p.stats.champ_level,
                kills: p.stats.kills,
                deaths: p.stats.deaths,
                assists: p.stats.assists,
                creep_score: p.stats.total_minions_killed + p.stats.neutral_minions_killed,
                ward_score: f64::from(p.stats.vision_score),
                items,
            }
        })
        .collect();

    let mut events: Vec<LolEvent> = Vec::new();
    let mut timeline: Vec<LolTimelinePoint> = Vec::new();
    let mut next_event_id: u64 = 1;
    let mut running_kills = 0u32;
    let mut running_deaths = 0u32;
    let mut running_assists = 0u32;
    let local_key = local_pid.map(|id| id.to_string());

    if let Some(raw_tl) = &wrapper.timeline {
        for frame in &raw_tl.frames {
            for ev in &frame.events {
                let t_s = ev.timestamp.max(0) as f64 / 1000.0;
                match ev.event_type.as_str() {
                    "CHAMPION_KILL" => {
                        if let Some(pid) = local_pid {
                            if ev.killer_id == Some(pid) {
                                running_kills += 1;
                            }
                            if ev.victim_id == Some(pid) {
                                running_deaths += 1;
                            }
                            if ev.assisting_participant_ids.contains(&pid) {
                                running_assists += 1;
                            }
                        }
                        let assisters: Vec<String> = ev
                            .assisting_participant_ids
                            .iter()
                            .filter_map(|id| id_to_name.get(id).cloned())
                            .collect();
                        events.push(LolEvent {
                            event_id: next_event_id,
                            event_name: "ChampionKill".to_owned(),
                            t_s,
                            killer_name: resolve_name(ev.killer_id, &id_to_name),
                            victim_name: resolve_name(ev.victim_id, &id_to_name),
                            assisters,
                            turret_killed: None,
                            inhib_killed: None,
                            dragon_type: None,
                            multi_kill_length: None,
                            result: None,
                            stolen: None,
                        });
                        next_event_id += 1;
                    }
                    "ELITE_MONSTER_KILL" => {
                        let (event_name, dragon_type) = match ev.monster_type.as_deref() {
                            Some("DRAGON") => ("DragonKill", ev.monster_sub_type.clone()),
                            Some("RIFTHERALD") => ("HeraldKill", None),
                            Some("HORDE") => ("HordeKill", None),
                            Some("BARON_NASHOR") => ("BaronKill", None),
                            _ => continue,
                        };
                        events.push(LolEvent {
                            event_id: next_event_id,
                            event_name: event_name.to_owned(),
                            t_s,
                            killer_name: resolve_name(ev.killer_id, &id_to_name),
                            victim_name: None,
                            assisters: Vec::new(),
                            turret_killed: None,
                            inhib_killed: None,
                            dragon_type,
                            multi_kill_length: None,
                            result: None,
                            stolen: None,
                        });
                        next_event_id += 1;
                    }
                    "BUILDING_KILL" => {
                        let (event_name, turret_killed, inhib_killed) = match ev.building_type.as_deref() {
                            Some("TOWER_BUILDING") => ("TurretKilled", ev.lane_type.clone(), None),
                            Some("INHIBITOR_BUILDING") => ("InhibKilled", None, ev.lane_type.clone()),
                            _ => continue,
                        };
                        events.push(LolEvent {
                            event_id: next_event_id,
                            event_name: event_name.to_owned(),
                            t_s,
                            killer_name: resolve_name(ev.killer_id, &id_to_name),
                            victim_name: None,
                            assisters: Vec::new(),
                            turret_killed,
                            inhib_killed,
                            dragon_type: None,
                            multi_kill_length: None,
                            result: None,
                            stolen: None,
                        });
                        next_event_id += 1;
                    }
                    _ => {}
                }
            }

            if let Some(key) = local_key.as_deref()
                && let Some(pf) = frame.participant_frames.get(key)
            {
                timeline.push(LolTimelinePoint {
                    t_s: frame.timestamp.max(0) as f64 / 1000.0,
                    level: pf.level,
                    current_gold: pf.current_gold,
                    creep_score: pf.minions_killed + pf.jungle_minions_killed,
                    kills: running_kills,
                    deaths: running_deaths,
                    assists: running_assists,
                    ward_score: 0.0,
                });
            }
        }
    }

    let outcome = match local_win {
        Some(true) => Outcome::Win,
        Some(false) => Outcome::Loss,
        None => Outcome::Incomplete,
    };

    let duration_s = wrapper.game.game_duration as f64;
    let started_at = epoch_ms_to_iso(wrapper.game.game_creation);
    let map_name = map_name_from_id(wrapper.game.map_id);
    let kpis = analysis::compute_kpis(&players, &events, &timeline, duration_s, &local_names, Vec::new());
    let highlights = analysis::compute_highlights(&players, &events, duration_s, &local_names);

    Ok(LolMatch {
        match_id: format!("LCU_{}", wrapper.game.game_id),
        started_at,
        game_mode: wrapper.game.game_mode,
        map_name,
        duration_s,
        outcome,
        players,
        events,
        timeline,
        kpis,
        highlights,
    })
}
