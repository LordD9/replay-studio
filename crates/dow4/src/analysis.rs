//! Derived stats. Thresholds are copied from the legacy `telemetry.mjs` and still need tuning on real games.

use crate::model::*;

/// Two losses closer than this belong to the same fight.
const FIGHT_GAP_S: f64 = 28.0;
const FIGHT_PAD_BEFORE_S: f64 = 14.0;
const FIGHT_PAD_AFTER_S: f64 = 8.0;
/// Rating given to a destroyed building, which carries none.
const BUILDING_RATING: f64 = 4.0;
const NECRON_BANK_DOM: f64 = 70.0;
const BANK_REQ: f64 = 650.0;
const BANK_WINDOW_MIN_S: f64 = 25.0;

/// Local player: the `PlayerId` of the log if it matches a player, else the faction of the first own unit or building.
pub fn local_player(
    players: &[Player],
    player_id: Option<&str>,
    events: &[Event],
) -> Option<String> {
    if let Some(p) = players
        .iter()
        .find(|p| Some(p.user_id.as_str()) == player_id)
    {
        return Some(p.user_id.clone());
    }
    let first_own = events
        .iter()
        .find(|e| matches!(e.kind, EventKind::UnitProduced | EventKind::StructureBuilt))?
        .id
        .as_deref()?;
    let faction = [
        ("_nec_", Faction::Necrons),
        ("_spm_", Faction::SpaceMarines),
        ("_ork_", Faction::Orks),
        ("_adm_", Faction::AdeptusMechanicus),
    ]
    .into_iter()
    .find(|(tag, _)| first_own.contains(tag))?
    .1;
    players
        .iter()
        .find(|p| p.faction == faction)
        .map(|p| p.user_id.clone())
}

/// `bdg_com_*` are neutral map structures, not player losses.
fn is_neutral(e: &Event) -> bool {
    e.id.as_deref().is_some_and(|id| id.starts_with("bdg_com_"))
}

fn loss_rating(e: &Event) -> Option<f64> {
    match e.kind {
        EventKind::UnitLost => Some(e.rating.unwrap_or(1.0)),
        EventKind::StructureDestroyed if !is_neutral(e) => Some(BUILDING_RATING),
        _ => None,
    }
}

pub fn fights(events: &[Event]) -> Vec<Fight> {
    let mut clusters: Vec<Vec<usize>> = Vec::new();
    let mut last_t = f64::NEG_INFINITY;
    for (i, e) in events.iter().enumerate() {
        if loss_rating(e).is_none() {
            continue;
        }
        match clusters.last_mut() {
            Some(c) if e.t - last_t <= FIGHT_GAP_S => c.push(i),
            _ => clusters.push(vec![i]),
        }
        last_t = e.t;
    }

    clusters
        .into_iter()
        .filter(|c| {
            c.len() >= 2
                || c.iter().any(|&i| {
                    events[i].kind == EventKind::StructureDestroyed
                        || loss_rating(&events[i]).unwrap_or(0.0) >= 6.0
                })
        })
        .enumerate()
        .map(|(n, c)| {
            let units_lost = c
                .iter()
                .filter(|&&i| events[i].kind == EventKind::UnitLost)
                .count();
            let total_rating: f64 = c.iter().filter_map(|&i| loss_rating(&events[i])).sum();
            let start_s = (events[c[0]].t - FIGHT_PAD_BEFORE_S).max(0.0);
            let end_s = events[*c.last().expect("clusters are never empty")].t + FIGHT_PAD_AFTER_S;
            let severity = if total_rating >= 20.0 || units_lost >= 4 {
                Severity::Critical
            } else if total_rating >= 10.0 || units_lost >= 2 {
                Severity::Major
            } else {
                Severity::Skirmish
            };
            Fight {
                index: n + 1,
                start_s,
                end_s,
                units_lost,
                buildings_lost: c.len() - units_lost,
                total_rating,
                severity,
                events: c,
            }
        })
        .collect()
}

pub fn kpis(events: &[Event], resources: &[ResourceSample], local: Option<&Faction>) -> Kpis {
    let count = |kind| events.iter().filter(|e| e.kind == kind).count() as u32;
    let first = |pred: &dyn Fn(&Event) -> bool| events.iter().find(|e| pred(e)).map(|e| e.t);
    let id_is = |e: &Event, kind: EventKind, f: &dyn Fn(&str) -> bool| {
        e.kind == kind && e.id.as_deref().is_some_and(f)
    };

    let tier = |n: u8| {
        first(&|e| {
            id_is(e, EventKind::UpgradeFinished, &|id| {
                id == format!("upg_nec_hq_upgrade{n}")
            })
        })
        .or_else(|| {
            first(&|e| {
                id_is(e, EventKind::StructureBuilt, &|id| {
                    ["spm", "ork", "adm"]
                        .iter()
                        .any(|f| id == format!("bdg_{f}_production{}", n + 1))
                })
            })
        })
        .or_else(|| {
            first(&|e| {
                id_is(e, EventKind::UpgradeFinished, &|id| {
                    ["spm", "ork", "adm"]
                        .iter()
                        .any(|f| id == format!("upg_{f}_hq_upgrade{n}"))
                })
            })
        })
    };

    let necrons = local == Some(&Faction::Necrons);
    let banking = |r: &ResourceSample| {
        if necrons {
            r.current.dom >= NECRON_BANK_DOM
        } else {
            r.current.req >= BANK_REQ
        }
    };
    let mut banking_seconds = 0.0;
    let mut banking_windows = Vec::new();
    let mut open: Option<f64> = None;
    for (i, r) in resources.iter().enumerate() {
        let dt = if i == 0 {
            6.0
        } else {
            (r.t - resources[i - 1].t).clamp(1.0, 30.0)
        };
        match (banking(r), open) {
            (true, None) => {
                banking_seconds += dt;
                open = Some(r.t);
            }
            (true, Some(_)) => banking_seconds += dt,
            (false, Some(start)) => {
                if r.t - start >= BANK_WINDOW_MIN_S {
                    banking_windows.push(Window {
                        start_s: start,
                        end_s: r.t,
                    });
                }
                open = None;
            }
            (false, None) => {}
        }
    }
    if let (Some(start), Some(last)) = (open, resources.last())
        && last.t - start >= BANK_WINDOW_MIN_S
    {
        banking_windows.push(Window {
            start_s: start,
            end_s: last.t,
        });
    }

    Kpis {
        units_produced: count(EventKind::UnitProduced),
        units_lost: count(EventKind::UnitLost),
        units_killed: None,
        vehicles_killed: None,
        structures_built: count(EventKind::StructureBuilt),
        structures_lost: events
            .iter()
            .filter(|e| e.kind == EventKind::StructureDestroyed && !is_neutral(e))
            .count() as u32,
        researches_finished: count(EventKind::ResearchFinished),
        captures: count(EventKind::PointCaptured),
        max_bank_dom: resources.iter().map(|r| r.current.dom).fold(0.0, f64::max),
        max_bank_req: resources.iter().map(|r| r.current.req).fold(0.0, f64::max),
        banking_seconds,
        banking_windows,
        t2_s: tier(1),
        t3_s: tier(2),
        total_req_earned: None,
        total_power_earned: None,
    }
}
