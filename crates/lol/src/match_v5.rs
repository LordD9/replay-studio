use std::collections::BTreeMap;

use serde::Deserialize;

use crate::analysis;
use crate::model::{
    LolEvent, LolItem, LolMatch, LolPlayer, LolTimelinePoint, Outcome, Position, Team, champion_slug,
};
use crate::parse::ParseError;

#[derive(Debug, Deserialize)]
struct RawWrapper {
    #[serde(rename = "format")]
    _format: String,
    puuid: String,
    #[serde(rename = "match")]
    raw_match: RawMatch,
    #[serde(default)]
    timeline: Option<RawTimeline>,
}

#[derive(Debug, Deserialize)]
struct RawMatch {
    metadata: RawMetadata,
    info: RawMatchInfo,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawMetadata {
    match_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawMatchInfo {
    #[serde(default)]
    game_creation: i64,
    #[serde(default)]
    game_duration: u64,
    #[serde(default)]
    game_mode: Option<String>,
    #[serde(default)]
    map_id: Option<u32>,
    #[serde(default)]
    participants: Vec<RawParticipant>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawParticipant {
    #[serde(default)]
    participant_id: u32,
    #[serde(default)]
    puuid: String,
    #[serde(default)]
    riot_id_game_name: Option<String>,
    #[serde(default)]
    riot_id_tagline: Option<String>,
    #[serde(default)]
    summoner_name: Option<String>,
    #[serde(default)]
    champion_name: String,
    #[serde(default)]
    team_id: u32,
    #[serde(default)]
    team_position: String,
    #[serde(default)]
    champ_level: u32,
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
    #[serde(default)]
    win: bool,
}

#[derive(Debug, Deserialize)]
struct RawTimeline {
    info: RawTimelineInfo,
}

#[derive(Debug, Deserialize)]
struct RawTimelineInfo {
    #[serde(default)]
    frames: Vec<RawFrame>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawFrame {
    #[serde(default)]
    timestamp: i64,
    #[serde(default)]
    participant_frames: BTreeMap<String, RawParticipantFrame>,
    #[serde(default)]
    events: Vec<RawTimelineEvent>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawParticipantFrame {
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
struct RawTimelineEvent {
    #[serde(rename = "type", default)]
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

fn format_riot_id(game_name: Option<&str>, tagline: Option<&str>, summoner: Option<&str>) -> String {
    let gn = game_name.map(str::trim).unwrap_or("");
    let tl = tagline.map(str::trim).unwrap_or("");
    if !gn.is_empty() && !tl.is_empty() {
        return format!("{gn}#{tl}");
    }
    if !gn.is_empty() {
        return gn.to_owned();
    }
    summoner.map(str::trim).unwrap_or("").to_owned()
}

pub(crate) fn team_from_id(team_id: u32) -> Team {
    match team_id {
        100 => Team::Blue,
        200 => Team::Red,
        _ => Team::Unknown,
    }
}

pub(crate) fn map_name_from_id(map_id: Option<u32>) -> Option<String> {
    map_id.map(|id| match id {
        11 => "Map11".to_owned(),
        12 => "Map12".to_owned(),
        other => format!("Map{other}"),
    })
}

/// Convert Unix epoch milliseconds to UTC `YYYY-MM-DDTHH:mm:ss` using integer math.
pub(crate) fn epoch_ms_to_iso(ms: i64) -> Option<String> {
    if ms <= 0 {
        return None;
    }
    let total_secs = ms.div_euclid(1000);
    let days = total_secs.div_euclid(86_400);
    let secs_of_day = total_secs.rem_euclid(86_400);
    let hour = secs_of_day / 3600;
    let minute = (secs_of_day % 3600) / 60;
    let second = secs_of_day % 60;

    // Howard Hinnant's civil_from_days algorithm (days since 1970-01-01).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    Some(format!("{year:04}-{m:02}-{d:02}T{hour:02}:{minute:02}:{second:02}"))
}

pub(crate) fn resolve_name(id: Option<u32>, map: &BTreeMap<u32, String>) -> Option<String> {
    id.and_then(|pid| map.get(&pid).cloned())
}

/// Parse a wrapped Riot Match-V5 JSON document (`{"format":"riot_match_v5","puuid":...,"match":...,"timeline":...}`).
pub fn parse_match_v5(input: &str) -> Result<LolMatch, ParseError> {
    let wrapper: RawWrapper =
        serde_json::from_str(input).map_err(|source| ParseError::Json { line: 1, source })?;

    let mut id_to_name: BTreeMap<u32, String> = BTreeMap::new();
    let mut local_pid: Option<u32> = None;
    let mut local_win: Option<bool> = None;
    let mut local_names: Vec<String> = Vec::new();

    let players: Vec<LolPlayer> = wrapper
        .raw_match
        .info
        .participants
        .iter()
        .map(|p| {
            let riot_id = format_riot_id(
                p.riot_id_game_name.as_deref(),
                p.riot_id_tagline.as_deref(),
                p.summoner_name.as_deref(),
            );
            let is_local = !wrapper.puuid.is_empty() && p.puuid == wrapper.puuid;
            if p.participant_id != 0 {
                id_to_name.insert(p.participant_id, riot_id.clone());
            }
            if is_local {
                local_pid = Some(p.participant_id);
                local_win = Some(p.win);
                if !riot_id.is_empty() {
                    local_names.push(riot_id.clone());
                }
                if let Some(gn) = p.riot_id_game_name.as_deref().map(str::trim).filter(|s| !s.is_empty())
                    && !local_names.iter().any(|n| n.eq_ignore_ascii_case(gn))
                {
                    local_names.push(gn.to_owned());
                }
            }

            let raw_items = [p.item0, p.item1, p.item2, p.item3, p.item4, p.item5, p.item6];
            let items: Vec<LolItem> = raw_items
                .into_iter()
                .enumerate()
                .filter_map(|(slot, item_id)| {
                    (item_id != 0).then(|| LolItem {
                        item_id,
                        display_name: format!("Item {item_id}"),
                        count: 1,
                        price: 0,
                        slot: slot as u8,
                    })
                })
                .collect();

            LolPlayer {
                riot_id,
                champion_slug: champion_slug(&p.champion_name),
                champion_name: p.champion_name.clone(),
                team: team_from_id(p.team_id),
                position: Position::from_riot(&p.team_position),
                is_local,
                is_ai: false,
                level: p.champ_level,
                kills: p.kills,
                deaths: p.deaths,
                assists: p.assists,
                creep_score: p.total_minions_killed + p.neutral_minions_killed,
                ward_score: f64::from(p.vision_score),
                items,
            }
        })
        .collect();

    let mut events: Vec<LolEvent> = Vec::new();
    let mut timeline: Vec<LolTimelinePoint> = Vec::new();
    let mut next_event_id: u64 = 1;
    let mut running_kills: u32 = 0;
    let mut running_deaths: u32 = 0;
    let mut running_assists: u32 = 0;

    if let Some(tl) = &wrapper.timeline {
        let local_key = local_pid.map(|id| id.to_string());
        for frame in &tl.info.frames {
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

    let duration_s = wrapper.raw_match.info.game_duration as f64;
    let started_at = epoch_ms_to_iso(wrapper.raw_match.info.game_creation);
    let map_name = map_name_from_id(wrapper.raw_match.info.map_id);
    let kpis = analysis::compute_kpis(&players, &events, &timeline, duration_s, &local_names, Vec::new());
    let highlights = analysis::compute_highlights(&players, &events, duration_s, &local_names);

    Ok(LolMatch {
        match_id: wrapper.raw_match.metadata.match_id,
        started_at,
        game_mode: wrapper.raw_match.info.game_mode,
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
