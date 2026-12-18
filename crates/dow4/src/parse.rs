use std::collections::HashMap;

use serde_json::Value;

use crate::analysis;
use crate::model::*;

/// A `Player.log` line announcing a telemetry event. Its JSON payload is on the next line.
const MARKER: &str = "Telemetry Event sent:";
/// `[MultiplayerSystem] [Debug] Team 2 added to surrendered teams.`, logged once the match ends by
/// surrender. It carries no session id and belongs to the match whose telemetry came last. The game's
/// `match_result` still says `win` for the team that surrendered (DoW4 1.0.8).
const SURRENDER: (&str, &str) = ("Team ", " added to surrendered teams");

pub fn parse(log: &str) -> Vec<Match> {
    let lines: Vec<&str> = log.lines().collect();
    let mut order: Vec<String> = Vec::new();
    let mut raw: HashMap<String, RawMatch> = HashMap::new();
    let mut latest: Option<String> = None;

    for pair in lines.windows(2) {
        if let Some(team) = surrendered_team(pair[0]) {
            if let Some(m) = latest.as_ref().and_then(|sid| raw.get_mut(sid)) {
                m.surrendered.get_or_insert(team);
            }
            continue;
        }
        let Some(name) = pair[0].split_once(MARKER).map(|(_, n)| n.trim()) else {
            continue;
        };
        let Ok(payload) = serde_json::from_str::<Value>(pair[1].trim()) else {
            continue;
        };
        let Some(sid) = payload.get("GameSessionId").and_then(Value::as_str) else {
            continue;
        };
        let m = raw.entry(sid.to_owned()).or_insert_with(|| {
            order.push(sid.to_owned());
            RawMatch::new(sid, &payload)
        });
        m.apply(name, &payload);
        latest = Some(sid.to_owned());
    }

    order.into_iter().filter_map(|sid| raw.remove(&sid)).map(RawMatch::finish).collect()
}

struct RawMatch {
    session_id: String,
    local_player_id: Option<String>,
    started_at: Option<String>,
    scenario_id: Option<String>,
    match_config: Option<String>,
    game_mode: Option<GameMode>,
    version: Option<String>,
    players: Vec<Player>,
    won_at: Option<f64>,
    result: Option<Value>,
    /// Team number, as in `Player::team`, of the first team that surrendered.
    surrendered: Option<String>,
    current: Vec<(f64, Resources)>,
    income: Vec<Resources>,
    spent: Vec<Resources>,
    events: Vec<Event>,
}

impl RawMatch {
    fn new(sid: &str, first: &Value) -> Self {
        Self {
            session_id: sid.to_owned(),
            local_player_id: None,
            started_at: None,
            scenario_id: None,
            match_config: None,
            game_mode: None,
            version: str_field(first, "Version"),
            players: Vec::new(),
            won_at: None,
            result: None,
            surrendered: None,
            current: Vec::new(),
            income: Vec::new(),
            spent: Vec::new(),
            events: Vec::new(),
        }
    }

    fn apply(&mut self, name: &str, p: &Value) {
        if self.local_player_id.is_none() {
            self.local_player_id = str_field(p, "PlayerId");
        }
        let t = num_field(p, "MissionGameTime").unwrap_or(0.0);
        let entity = |kind: fn(Entity) -> EventKind| {
            str_field(p, "Identifier").map(|id| Event {
                t,
                kind: kind(Entity { id, entity_id: str_field(p, "EntityId"), rating: num_field(p, "Rating") }),
            })
        };
        match name {
            "multiplayer_game_started" => {
                self.started_at = str_field(p, "Timestamp").as_deref().and_then(iso_local_time);
                self.scenario_id = str_field(p, "ScenarioId");
                self.match_config = str_field(p, "MatchConfig");
                self.version = str_field(p, "Version").or(self.version.take());
                self.players = parse_players(p.get("Players"));
            }
            "multiplayer_current_resources" => self.current.push((t, resources(p))),
            "multiplayer_income_earned_resources" => self.income.push(resources(p)),
            "multiplayer_spent_resources" => self.spent.push(resources(p)),
            "multiplayer_unit_produced" => self.events.extend(entity(EventKind::UnitProduced)),
            "multiplayer_unit_killed" => self.events.extend(entity(EventKind::UnitLost)),
            "multiplayer_structure_built" => self.events.extend(entity(EventKind::StructureBuilt)),
            "multiplayer_structure_destroyed" => self.events.extend(entity(EventKind::StructureDestroyed)),
            "multiplayer_upgrade_finished" => self.events.extend(entity(EventKind::UpgradeFinished)),
            "multiplayer_research_finished" => self.events.extend(entity(EventKind::ResearchFinished)),
            "multiplayer_resource_point_captured" => {
                self.events.push(Event { t, kind: EventKind::PointCaptured { position: str_field(p, "Position") } })
            }
            "multiplayer_won" => self.won_at = Some(t),
            "match_result" => {
                self.game_mode = p.get("game_mode").and_then(Value::as_i64).map(|m| match m {
                    0 => GameMode::Annihilation,
                    1 => GameMode::Dropzone,
                    2 => GameMode::Domination,
                    n => GameMode::Other(n),
                });
                if self.scenario_id.is_none() {
                    self.scenario_id = str_field(p, "match_map");
                }
                self.result = Some(p.clone());
            }
            _ => {}
        }
    }

    fn finish(mut self) -> Match {
        self.events.sort_by(|a, b| a.t.total_cmp(&b.t));
        let result = self.result.as_ref();
        let res_num = |k: &str| result.and_then(|r| num_field(r, k));

        let resources: Vec<ResourceSample> = self
            .current
            .iter()
            .enumerate()
            .map(|(i, &(t, current))| ResourceSample {
                t,
                current,
                income: self.income.get(i).copied(),
                spent: self.spent.get(i).copied(),
            })
            .collect();

        let duration_s = [
            res_num("MissionGameTime"),
            self.won_at,
            resources.last().map(|r| r.t),
            self.events.iter().rev().find(|e| matches!(e.kind, EventKind::UnitLost(_))).map(|e| e.t),
        ]
        .into_iter()
        .flatten()
        .fold(0.0, f64::max);

        let local = analysis::local_player(&self.players, self.local_player_id.as_deref(), &self.events);
        for p in &mut self.players {
            p.is_local = Some(&p.user_id) == local.as_ref();
            if p.is_local && p.hero_id.is_none() {
                p.hero_id = result.and_then(|r| str_field(r, "heros_chosen"));
            }
        }
        let local_team = self.players.iter().find(|p| p.is_local).map(|p| p.team.as_str());

        let outcome = match (self.surrendered.as_deref(), local_team) {
            (Some(gave_up), Some(team)) if gave_up == team => Outcome::Loss,
            (Some(_), Some(_)) => Outcome::Win,
            _ => match result.and_then(|r| str_field(r, "player_match_outcome")) {
                Some(o) if o.eq_ignore_ascii_case("win") => Outcome::Win,
                Some(_) => Outcome::Loss,
                None if self.won_at.is_some() => Outcome::Win,
                None => Outcome::Incomplete,
            },
        };
        let economy = self.players.iter().find(|p| p.is_local).map(|p| p.faction.clone());

        let fights = analysis::fights(&self.events);
        let mut kpis = analysis::kpis(&self.events, &resources, economy.as_ref());
        let count = |k| result.and_then(|r| r.get(k)).and_then(Value::as_u64).map(|n| n as u32);
        if let Some(n) = count("units_produced") {
            kpis.units_produced = kpis.units_produced.max(n);
        }
        if let Some(n) = count("total_losses") {
            kpis.units_lost = n;
        }
        kpis.units_killed = count("units_killed");
        kpis.vehicles_killed = count("vehicles_killed");
        kpis.total_req_earned = res_num("total_req_earned");
        kpis.total_power_earned = res_num("total_power_earned");

        Match {
            session_id: self.session_id,
            started_at: self.started_at,
            scenario_id: self.scenario_id,
            match_config: self.match_config,
            game_mode: self.game_mode,
            version: self.version,
            players: self.players,
            outcome,
            duration_s,
            resources,
            events: self.events,
            fights,
            kpis,
        }
    }
}

fn surrendered_team(line: &str) -> Option<String> {
    let (before, _) = line.split_once(SURRENDER.1)?;
    let (_, team) = before.rsplit_once(SURRENDER.0)?;
    (!team.is_empty() && team.bytes().all(|b| b.is_ascii_digit())).then(|| team.to_owned())
}

fn parse_players(v: Option<&Value>) -> Vec<Player> {
    // `Players` is sometimes a JSON array, sometimes that array encoded as a string.
    let owned;
    let arr = match v {
        Some(Value::String(s)) => {
            owned = serde_json::from_str::<Value>(s).unwrap_or(Value::Null);
            owned.as_array()
        }
        Some(v) => v.as_array(),
        None => None,
    };
    arr.into_iter()
        .flatten()
        .filter_map(|p| {
            let props = p.get("Properties").unwrap_or(&Value::Null);
            Some(Player {
                user_id: scalar(p.get("UserId")?)?,
                slot: p.get("SlotOrderId").and_then(Value::as_i64).unwrap_or(-1),
                is_ai: p.get("IsAi").and_then(Value::as_bool).unwrap_or(false),
                team: props.get("Team").and_then(scalar).unwrap_or_else(|| "?".into()),
                faction: faction(props.get("Faction").and_then(scalar).as_deref()),
                hero_id: str_field(props, "FactionHero").filter(|h| !h.is_empty()),
                is_local: false,
            })
        })
        .collect()
}

fn faction(id: Option<&str>) -> Faction {
    match id {
        Some("1") => Faction::SpaceMarines,
        Some("2") => Faction::Orks,
        Some("3") => Faction::Necrons,
        Some("4") => Faction::AdeptusMechanicus,
        other => Faction::Unknown(other.unwrap_or("").to_owned()),
    }
}

fn resources(p: &Value) -> Resources {
    let n = |k| num_field(p, k).unwrap_or(0.0);
    Resources {
        req: n("Requisition"),
        pow: n("Power"),
        dom: n("Dominion"),
        waaagh: n("Waaaagh"),
        cp: n("CommandPoints"),
    }
}

/// `MM/DD/YYYY HH:mm:ss` to `YYYY-MM-DDTHH:mm:ss`, which sorts as text.
fn iso_local_time(ts: &str) -> Option<String> {
    let (date, time) = ts.trim().split_once(' ')?;
    let mut d = date.split('/').map(str::parse::<u32>);
    let (month, day, year) = (d.next()?.ok()?, d.next()?.ok()?, d.next()?.ok()?);
    let mut t = time.split(':').map(str::parse::<u32>);
    let (h, m, s) = (t.next()?.ok()?, t.next()?.ok()?, t.next()?.ok()?);
    let valid = d.next().is_none()
        && t.next().is_none()
        && (1..=12).contains(&month)
        && (1..=31).contains(&day)
        && h < 24
        && m < 60
        && s < 60;
    valid.then(|| format!("{year:04}-{month:02}-{day:02}T{h:02}:{m:02}:{s:02}"))
}

fn scalar(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn str_field(v: &Value, k: &str) -> Option<String> {
    v.get(k).and_then(scalar)
}

/// Numbers may arrive as JSON numbers or numeric strings.
fn num_field(v: &Value, k: &str) -> Option<f64> {
    match v.get(k)? {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}
