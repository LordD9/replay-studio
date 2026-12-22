use crate::model::*;

/// Two losses closer than this belong to the same fight.
const FIGHT_GAP_S: f64 = 28.0;
const FIGHT_PAD_BEFORE_S: f64 = 14.0;
const FIGHT_PAD_AFTER_S: f64 = 8.0;
/// A lone loss counts as a fight from this rating up.
const FIGHT_SOLO_RATING: f64 = 6.0;
/// Destroyed buildings carry no rating in the log.
const BUILDING_RATING: f64 = 4.0;
const NECRON_BANK_DOM: f64 = 70.0;
const BANK_REQ: f64 = 650.0;
const BANK_WINDOW_MIN_S: f64 = 25.0;
const BANK_TICK_MIN_S: f64 = 1.0;
const BANK_TICK_MAX_S: f64 = 30.0;
const BANK_FIRST_TICK_S: f64 = 6.0;

const FACTION_TAGS: [(&str, Faction); 4] = [
    ("_nec_", Faction::Necrons),
    ("_spm_", Faction::SpaceMarines),
    ("_ork_", Faction::Orks),
    ("_adm_", Faction::AdeptusMechanicus),
];

/// The log's `PlayerId` when it names a player, else the player whose faction built first.
pub fn local_player(players: &[Player], player_id: Option<&str>, events: &[Event]) -> Option<String> {
    if let Some(p) = players.iter().find(|p| Some(p.user_id.as_str()) == player_id) {
        return Some(p.user_id.clone());
    }
    let first_own = events.iter().find_map(|e| match &e.kind {
        EventKind::UnitProduced(x) | EventKind::StructureBuilt(x) => Some(x.id.as_str()),
        _ => None,
    })?;
    let faction = FACTION_TAGS.iter().find(|(tag, _)| first_own.contains(tag))?.1.clone();
    players.iter().find(|p| p.faction == faction).map(|p| p.user_id.clone())
}

/// `bdg_com_*` are neutral map structures, not player losses.
fn is_neutral_structure(id: &str) -> bool {
    id.starts_with("bdg_com_")
}

enum Loss {
    Unit(f64),
    Building,
}

impl Loss {
    fn of(e: &Event) -> Option<Self> {
        match &e.kind {
            EventKind::UnitLost(x) => Some(Loss::Unit(x.rating.unwrap_or(1.0))),
            EventKind::StructureDestroyed(x) if !is_neutral_structure(&x.id) => Some(Loss::Building),
            _ => None,
        }
    }

    fn rating(&self) -> f64 {
        match self {
            Loss::Unit(r) => *r,
            Loss::Building => BUILDING_RATING,
        }
    }
}

struct Cluster {
    first_t: f64,
    last_t: f64,
    losses: Vec<(usize, Loss)>,
}

pub fn fights(events: &[Event]) -> Vec<Fight> {
    let mut clusters: Vec<Cluster> = Vec::new();
    for (i, e) in events.iter().enumerate() {
        let Some(loss) = Loss::of(e) else { continue };
        match clusters.last_mut() {
            Some(c) if e.t - c.last_t <= FIGHT_GAP_S => {
                c.last_t = e.t;
                c.losses.push((i, loss));
            }
            _ => clusters.push(Cluster { first_t: e.t, last_t: e.t, losses: vec![(i, loss)] }),
        }
    }

    clusters
        .into_iter()
        .filter(|c| {
            c.losses.len() >= 2
                || c.losses.iter().any(|(_, l)| matches!(l, Loss::Building) || l.rating() >= FIGHT_SOLO_RATING)
        })
        .enumerate()
        .map(|(n, c)| {
            let units_lost = c.losses.iter().filter(|(_, l)| matches!(l, Loss::Unit(_))).count();
            let total_rating: f64 = c.losses.iter().map(|(_, l)| l.rating()).sum();
            let severity = if total_rating >= 20.0 || units_lost >= 4 {
                Severity::Critical
            } else if total_rating >= 10.0 || units_lost >= 2 {
                Severity::Major
            } else {
                Severity::Skirmish
            };
            Fight {
                index: n + 1,
                start_s: (c.first_t - FIGHT_PAD_BEFORE_S).max(0.0),
                end_s: c.last_t + FIGHT_PAD_AFTER_S,
                units_lost,
                buildings_lost: c.losses.len() - units_lost,
                total_rating,
                severity,
                events: c.losses.into_iter().map(|(i, _)| i).collect(),
            }
        })
        .collect()
}

/// Necron Citadel upgrades, by the tier they reach.
const NECRON_TIERS: [(&str, u8); 2] = [("upg_nec_hq_upgrade1", 2), ("upg_nec_hq_upgrade2", 3)];

/// Real logs suffix blueprint ids with a variant, such as `bdg_spm_production3_s1`.
pub(crate) fn without_variant(id: &str) -> &str {
    match id.rsplit_once("_s") {
        Some((base, n)) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => base,
        _ => id,
    }
}

/// `bdg_<faction>_production<n>` and `bdg_<faction>_researchcenter` are the steps of a build.
fn milestone_building(id: &str) -> Option<&str> {
    let base = without_variant(id);
    let (_, stem) = base.strip_prefix("bdg_")?.split_once('_')?;
    (stem.starts_with("production") || stem == "researchcenter").then_some(base)
}

fn progression(events: &[Event], local: Option<&Faction>) -> Progression {
    if local.is_some_and(Faction::has_tiers) {
        let reached = NECRON_TIERS
            .iter()
            .filter_map(|&(upgrade, tier)| {
                events.iter().find_map(|e| match &e.kind {
                    EventKind::UpgradeFinished(x) if x.id.starts_with(upgrade) => Some(TierReached { tier, t: e.t }),
                    _ => None,
                })
            })
            .collect();
        return Progression::Tiers { reached };
    }
    let mut built: Vec<Milestone> = Vec::new();
    for e in events {
        let EventKind::StructureBuilt(x) = &e.kind else { continue };
        let Some(building) = milestone_building(&x.id) else { continue };
        if built.iter().all(|m| m.building != building) {
            built.push(Milestone { t: e.t, building: building.to_owned() });
        }
    }
    Progression::Milestones { built }
}

fn banking(resources: &[ResourceSample], local: Option<&Faction>) -> (f64, Vec<Window>) {
    let is_banking = |r: &ResourceSample| match local {
        Some(Faction::Necrons) => r.current.dom >= NECRON_BANK_DOM,
        _ => r.current.req >= BANK_REQ,
    };
    let mut seconds = 0.0;
    let mut windows = Vec::new();
    let mut open: Option<f64> = None;
    let mut prev_t: Option<f64> = None;
    let mut close = |start: f64, end: f64| {
        if end - start >= BANK_WINDOW_MIN_S {
            windows.push(Window { start_s: start, end_s: end });
        }
    };
    for r in resources {
        let dt = prev_t.map_or(BANK_FIRST_TICK_S, |p| (r.t - p).clamp(BANK_TICK_MIN_S, BANK_TICK_MAX_S));
        prev_t = Some(r.t);
        if is_banking(r) {
            seconds += dt;
            open.get_or_insert(r.t);
        } else if let Some(start) = open.take() {
            close(start, r.t);
        }
    }
    if let (Some(start), Some(last)) = (open, resources.last()) {
        close(start, last.t);
    }
    (seconds, windows)
}

pub fn kpis(events: &[Event], resources: &[ResourceSample], local: Option<&Faction>) -> Kpis {
    let count = |pred: fn(&EventKind) -> bool| events.iter().filter(|e| pred(&e.kind)).count() as u32;
    let (banking_seconds, banking_windows) = banking(resources, local);

    Kpis {
        units_produced: count(|k| matches!(k, EventKind::UnitProduced(_))),
        units_lost: count(|k| matches!(k, EventKind::UnitLost(_))),
        units_killed: None,
        vehicles_killed: None,
        structures_built: count(|k| matches!(k, EventKind::StructureBuilt(_))),
        structures_lost: count(|k| matches!(k, EventKind::StructureDestroyed(x) if !is_neutral_structure(&x.id))),
        researches_finished: count(|k| matches!(k, EventKind::ResearchFinished(_))),
        captures: count(|k| matches!(k, EventKind::PointCaptured { .. })),
        max_bank_dom: resources.iter().map(|r| r.current.dom).fold(0.0, f64::max),
        max_bank_req: resources.iter().map(|r| r.current.req).fold(0.0, f64::max),
        banking_seconds,
        banking_windows,
        progression: progression(events, local),
        total_req_earned: None,
        total_power_earned: None,
    }
}
