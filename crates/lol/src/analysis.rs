use crate::model::{
    ItemTiming, LolEvent, LolHighlight, LolKpis, LolPlayer, LolTimelinePoint, PhaseDeaths, Severity,
};
use crate::parse::matches_any;

const EARLY_END_S: f64 = 14.0 * 60.0;
const MID_END_S: f64 = 25.0 * 60.0;
const DEATH_PRE_WINDOW_S: f64 = 12.0;
const DEATH_POST_WINDOW_S: f64 = 5.0;
const OBJECTIVE_PRE_WINDOW_S: f64 = 10.0;
const OBJECTIVE_POST_WINDOW_S: f64 = 6.0;

fn cs_at(timeline: &[LolTimelinePoint], target_s: f64) -> Option<u32> {
    timeline
        .iter()
        .filter(|p| p.t_s <= target_s + 15.0 && p.t_s >= target_s - 60.0)
        .min_by(|a, b| (a.t_s - target_s).abs().total_cmp(&(b.t_s - target_s).abs()))
        .map(|p| p.creep_score)
}

pub(crate) fn compute_kpis(
    players: &[LolPlayer],
    events: &[LolEvent],
    timeline: &[LolTimelinePoint],
    duration_s: f64,
    local_names: &[String],
    item_timings: Vec<ItemTiming>,
) -> LolKpis {
    let Some(me) = players.iter().find(|p| p.is_local) else {
        return LolKpis { item_timings, ..LolKpis::default() };
    };

    let team_kills: u32 = players.iter().filter(|p| p.team == me.team).map(|p| p.kills).sum();
    let kill_participation =
        (team_kills > 0).then(|| f64::from(me.kills + me.assists) / f64::from(team_kills));

    let kda_ratio = if me.deaths == 0 {
        f64::from(me.kills + me.assists)
    } else {
        f64::from(me.kills + me.assists) / f64::from(me.deaths)
    };

    let minutes = (duration_s / 60.0).max(1.0);
    let cs_per_min = (f64::from(me.creep_score) / minutes * 100.0).round() / 100.0;

    let mut phase_deaths = PhaseDeaths::default();
    let mut dragons_killed = 0;
    let mut heralds_killed = 0;
    let mut horde_killed = 0;
    let mut barons_killed = 0;
    let mut turrets_killed = 0;

    let ally_names: Vec<String> = players.iter().filter(|p| p.team == me.team).map(|p| p.riot_id.clone()).collect();

    for ev in events {
        match ev.event_name.as_str() {
            "ChampionKill" if matches_any(ev.victim_name.as_deref(), local_names) => {
                if ev.t_s < EARLY_END_S {
                    phase_deaths.early += 1;
                } else if ev.t_s < MID_END_S {
                    phase_deaths.mid += 1;
                } else {
                    phase_deaths.late += 1;
                }
            }
            "DragonKill" if matches_any(ev.killer_name.as_deref(), &ally_names) => dragons_killed += 1,
            "HeraldKill" if matches_any(ev.killer_name.as_deref(), &ally_names) => heralds_killed += 1,
            "HordeKill" if matches_any(ev.killer_name.as_deref(), &ally_names) => horde_killed += 1,
            "BaronKill" if matches_any(ev.killer_name.as_deref(), &ally_names) => barons_killed += 1,
            "TurretKilled" if matches_any(ev.killer_name.as_deref(), &ally_names) => turrets_killed += 1,
            _ => {}
        }
    }

    LolKpis {
        kills: me.kills,
        deaths: me.deaths,
        assists: me.assists,
        kda_ratio: (kda_ratio * 100.0).round() / 100.0,
        creep_score: me.creep_score,
        cs_per_min,
        cs_at_10: cs_at(timeline, 600.0),
        cs_at_15: cs_at(timeline, 900.0),
        cs_at_20: cs_at(timeline, 1200.0),
        ward_score: me.ward_score,
        kill_participation: kill_participation.map(|kp| (kp * 1000.0).round() / 1000.0),
        phase_deaths,
        dragons_killed,
        heralds_killed,
        horde_killed,
        barons_killed,
        turrets_killed,
        item_timings,
    }
}

pub(crate) fn compute_highlights(
    players: &[LolPlayer],
    events: &[LolEvent],
    duration_s: f64,
    local_names: &[String],
) -> Vec<LolHighlight> {
    let local_team = players.iter().find(|p| p.is_local).map(|p| p.team);
    let ally_names: Vec<String> = local_team
        .map(|team| players.iter().filter(|p| p.team == team).map(|p| p.riot_id.clone()).collect())
        .unwrap_or_default();

    let clamp = |t: f64| t.clamp(0.0, duration_s.max(0.0));
    let mut out = Vec::new();

    for ev in events {
        match ev.event_name.as_str() {
            "ChampionKill" if matches_any(ev.victim_name.as_deref(), local_names) => {
                let by = ev.killer_name.as_deref().unwrap_or("unknown");
                out.push(LolHighlight {
                    start_s: clamp(ev.t_s - DEATH_PRE_WINDOW_S),
                    end_s: clamp(ev.t_s + DEATH_POST_WINDOW_S),
                    severity: Severity::High,
                    is_finding: true,
                    label: format!("death to {by}"),
                });
            }
            "Multikill" if matches_any(ev.killer_name.as_deref(), local_names) => {
                let n = ev.multi_kill_length.unwrap_or(2);
                if n >= 2 {
                    out.push(LolHighlight {
                        start_s: clamp(ev.t_s - OBJECTIVE_PRE_WINDOW_S),
                        end_s: clamp(ev.t_s + OBJECTIVE_POST_WINDOW_S),
                        severity: if n >= 3 { Severity::High } else { Severity::Medium },
                        is_finding: false,
                        label: format!("multikill x{n}"),
                    });
                }
            }
            "DragonKill" => {
                let side = if matches_any(ev.killer_name.as_deref(), &ally_names) { "ally" } else { "enemy" };
                let kind = ev.dragon_type.as_deref().unwrap_or("Dragon");
                out.push(LolHighlight {
                    start_s: clamp(ev.t_s - OBJECTIVE_PRE_WINDOW_S),
                    end_s: clamp(ev.t_s + OBJECTIVE_POST_WINDOW_S),
                    severity: Severity::Medium,
                    is_finding: false,
                    label: format!("{side} {kind} dragon"),
                });
            }
            "HeraldKill" => {
                let side = if matches_any(ev.killer_name.as_deref(), &ally_names) { "ally" } else { "enemy" };
                out.push(LolHighlight {
                    start_s: clamp(ev.t_s - OBJECTIVE_PRE_WINDOW_S),
                    end_s: clamp(ev.t_s + OBJECTIVE_POST_WINDOW_S),
                    severity: Severity::Medium,
                    is_finding: false,
                    label: format!("{side} Rift Herald"),
                });
            }
            "HordeKill" => {
                let side = if matches_any(ev.killer_name.as_deref(), &ally_names) { "ally" } else { "enemy" };
                out.push(LolHighlight {
                    start_s: clamp(ev.t_s - OBJECTIVE_PRE_WINDOW_S),
                    end_s: clamp(ev.t_s + OBJECTIVE_POST_WINDOW_S),
                    severity: Severity::Low,
                    is_finding: false,
                    label: format!("{side} Voidgrubs"),
                });
            }
            "BaronKill" => {
                let side = if matches_any(ev.killer_name.as_deref(), &ally_names) { "ally" } else { "enemy" };
                out.push(LolHighlight {
                    start_s: clamp(ev.t_s - OBJECTIVE_PRE_WINDOW_S),
                    end_s: clamp(ev.t_s + OBJECTIVE_POST_WINDOW_S),
                    severity: Severity::High,
                    is_finding: false,
                    label: format!("{side} Baron Nashor"),
                });
            }
            "InhibKilled" => {
                out.push(LolHighlight {
                    start_s: clamp(ev.t_s - OBJECTIVE_PRE_WINDOW_S),
                    end_s: clamp(ev.t_s + OBJECTIVE_POST_WINDOW_S),
                    severity: Severity::Medium,
                    is_finding: false,
                    label: "inhibitor destroyed".to_owned(),
                });
            }
            _ => {}
        }
    }

    out.sort_by(|a, b| a.start_s.total_cmp(&b.start_s));
    out
}
