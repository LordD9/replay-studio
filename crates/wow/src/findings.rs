//! What went wrong in a run and what it cost, from the log alone. No model is involved: the order of the list is the
//! only judgement, and it is a sort on one unit.
//!
//! The unit is `Cost`, seconds. Every kind says in its own doc what the seconds are. A `Cost` is the time the player
//! or the group lost to the mistake, except for `Evidence::HeldCooldown`, whose seconds are cooldown seconds that did
//! nothing: the effect of a cooldown is not in the log, so turning those into group time is left to the reader.
//!
//! A cooldown is judged by its base value (`data.rs`): talents only shorten it, so "ready by base cooldown" is a
//! fact, and a cooldown that is not may still be ready. The findings never claim an ability was unavailable.
//!
//! A run that is `LogStart::MidKey` has no data before its log. Every time here is read from the log, and no
//! cooldown is assumed ready from a cast the log does not hold.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::data::{Ability, Kit, avoidable_in, interruptible_in, kit};
use crate::model::*;

/// Each death of a player adds 5 s to the key's timer (Blizzard's Mythic+ rules). The log agrees: key-nalorakk-9 (a
/// key logged from its start, two group deaths) completed in 1 569.5 s of key time against 1 557.6 s between its first
/// `CHALLENGE_MODE_START` and its `CHALLENGE_MODE_END`, 11.9 s apart.
const DEATH_PENALTY_MS: u32 = 5000;

/// A missed interrupt costs one global cooldown, 1.5 s (`GCD: 1.5 seconds` in the SimulationCraft dump of every
/// class): the time a healer needs to answer one cast that went through. The log gives the damage of that cast to the
/// player only, so the group's cost is not measured.
const MISSED_INTERRUPT_COST_MS: u32 = 1500;

/// A pause between two casts that is longer than a 2.5 s hard cast and the 1.5 s global cooldown before it is not a
/// cast in progress.
const IDLE_GAP_MS: u32 = 4000;

/// A cooldown cast this long before the first damage of a pull is a pull timer, not a use out of combat. The default
/// pull timer of the game is 10 s.
const PRE_PULL_MS: u32 = 10_000;

/// Time lost, in milliseconds so that costs add and sort exactly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Cost(u32);

impl Cost {
    pub fn from_millis(ms: u32) -> Cost {
        Cost(ms)
    }

    pub fn as_millis(self) -> u32 {
        self.0
    }

    pub fn as_seconds(self) -> f64 {
        f64::from(self.0) / 1000.0
    }

    fn from_seconds(s: f64) -> Cost {
        Cost((s * 1000.0).round().clamp(0.0, f64::from(u32::MAX)) as u32)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingKind {
    Death,
    AvoidableDamage,
    MissedInterrupt,
    HeldCooldown,
    IdleInCombat,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    pub cost: Cost,
    /// Milliseconds since `Run::started_at`, the moment to show on the timeline.
    pub at_ms: u32,
    pub evidence: Evidence,
}

impl Finding {
    pub fn kind(&self) -> FindingKind {
        match self.evidence {
            Evidence::Death { .. } => FindingKind::Death,
            Evidence::AvoidableDamage { .. } => FindingKind::AvoidableDamage,
            Evidence::MissedInterrupt { .. } => FindingKind::MissedInterrupt,
            Evidence::HeldCooldown { .. } => FindingKind::HeldCooldown,
            Evidence::IdleInCombat { .. } => FindingKind::IdleInCombat,
        }
    }
}

impl Evidence {
    /// Every spell id the evidence names: the spell that killed, the spells that hurt in the seconds before and the
    /// defensives that were ready, the avoidable or interruptible spell, the cooldown and the interrupt.
    pub fn spell_ids(&self) -> Vec<u32> {
        let of_cause = |cause: &Cause| match cause {
            Cause::Spell { spell_id } => Some(*spell_id),
            Cause::Melee | Cause::Environment => None,
        };
        match self {
            Evidence::Death { cause, last_seconds, defensives_ready, .. } => {
                let killing = match cause {
                    DeathCause::KillingBlow { cause, .. } => of_cause(cause),
                    DeathCause::Unknown => None,
                };
                killing
                    .into_iter()
                    .chain(last_seconds.iter().filter_map(|s| of_cause(&s.cause)))
                    .chain(defensives_ready.iter().map(|d| d.spell_id))
                    .collect()
            }
            Evidence::AvoidableDamage { spell_id, .. } | Evidence::HeldCooldown { spell_id, .. } => vec![*spell_id],
            Evidence::MissedInterrupt { enemy_spell_id, interrupt_spell_id, .. } => {
                vec![*enemy_spell_id, *interrupt_spell_id]
            }
            Evidence::IdleInCombat { .. } => Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Evidence {
    /// `Cost` is the seconds the player was dead (until their next cast, which a resurrection allows, or the end of
    /// the log) plus the 5 s the key's timer takes for a death.
    Death {
        dead_ms: u32,
        penalty_ms: u32,
        cause: DeathCause,
        /// What hurt the player in the 10 s before, by spell, the biggest first.
        last_seconds: Vec<SpellDamage>,
        /// Defensives of the player's spec that they cast at some point in the run, and whose base cooldown was over
        /// at the death.
        defensives_ready: Vec<ReadyAbility>,
    },
    /// Damage the player took from one spell the knowledge base calls avoidable, `Cost` being that damage divided by
    /// the healing the player received per second while alive in combat: seconds of a healer's time. The killing blow
    /// of a death is not counted, its cost is in the death.
    AvoidableDamage {
        spell_id: u32,
        damage: u64,
        hits: u32,
        /// `healing_taken` over the seconds the player was alive in combat, rounded. The whole key's healing goes
        /// over the combat seconds only, so it errs high and the cost low.
        healing_per_s: u64,
    },
    /// A cast the knowledge base says to interrupt went through, within range of the player's interrupt, which the
    /// base cooldown says was ready the whole time. `Cost` is one global cooldown.
    MissedInterrupt {
        enemy_spell_id: u32,
        source: Guid,
        distance_yd: u32,
        interrupt_spell_id: u32,
        ready_by_base_cooldown_since_ms: u32,
    },
    HeldCooldown {
        spell_id: u32,
        cooldown_s: u32,
        misuse: CooldownMisuse,
    },
    /// Gaps between two casts longer than 4 s (`IDLE_GAP_MS`) while the player was alive in a fight, in one stretch of
    /// it. `Cost` is what each gap holds beyond those 4 s, the longest a cast and its global cooldown take. The first
    /// cast and the end of the fight are not gaps. A channel, a run or a mechanic that keeps a player off their spells
    /// counts as well: the log cannot tell it from not casting.
    IdleInCombat {
        fight: Span,
        gaps: u32,
        idle_ms: u32,
        longest: Span,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DeathCause {
    /// The last hit of the recap.
    KillingBlow {
        cause: Cause,
        source: Option<Guid>,
        amount: u32,
        overkill: u32,
        /// The spell is in the dungeon's avoidable list.
        avoidable: bool,
    },
    /// The recap holds no damage: the log broke off, or a hit the parser does not read.
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SpellDamage {
    pub cause: Cause,
    pub damage: u64,
    pub hits: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ReadyAbility {
    pub spell_id: u32,
    /// When the ability's base cooldown ended: its last cast plus the cooldown, or the cooldown after the log opens
    /// when it was not cast before.
    pub ready_by_base_cooldown_at_ms: u32,
}

/// `Cost` is in cooldown seconds that produced nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CooldownMisuse {
    /// Ready by its base cooldown through at least one more full cooldown of the player's alive fighting time. The
    /// cost is that time. The stretch before the first cast is not judged: the log does not say the player had the
    /// ability then.
    HeldWhileReady { ready_at_ms: u32, held_in_combat_ms: u32, used_at_ms: Option<u32> },
    /// Cast with no fight within `PRE_PULL_MS` after it. The cost is the cooldown, thrown away.
    UsedOutOfCombat { used_at_ms: u32 },
}

/// Every finding of the run, the costliest first. Ties go to the earlier moment, then to the kind.
pub fn findings(run: &Run) -> Vec<Finding> {
    let spec = run.players.iter().find(|p| p.local).and_then(|p| p.spec_id);
    let kit = spec.and_then(kit);
    let dead = dead_spans(run);
    let alive_combat = minus(&run.combat, &dead);
    let mut out = Vec::new();
    deaths(run, kit, &dead, &mut out);
    avoidable(run, &alive_combat, &mut out);
    if let Some(kit) = kit {
        missed_interrupts(run, kit, &dead, &mut out);
        held_cooldowns(run, kit, &alive_combat, &mut out);
    }
    idle(run, &alive_combat, &mut out);
    out.sort_by(|a, b| b.cost.cmp(&a.cost).then(a.at_ms.cmp(&b.at_ms)).then(a.kind().cmp(&b.kind())));
    out
}

/// From each death to the player's next cast, which only the living make, or to the end of the log.
fn dead_spans(run: &Run) -> Vec<Span> {
    run.local
        .deaths
        .iter()
        .map(|d| {
            let next = run.local.casts.partition_point(|c| c.t_ms <= d.t_ms);
            let back = run.local.casts.get(next).map_or(run.log_end_ms, |c| c.t_ms);
            Span { start_ms: d.t_ms, end_ms: back.max(d.t_ms) }
        })
        .collect()
}

/// `spans` without `holes`, both in order and apart.
fn minus(spans: &[Span], holes: &[Span]) -> Vec<Span> {
    let mut out = Vec::new();
    for s in spans {
        let mut start = s.start_ms;
        for h in holes.iter().filter(|h| h.end_ms > s.start_ms && h.start_ms < s.end_ms) {
            if h.start_ms > start {
                out.push(Span { start_ms: start, end_ms: h.start_ms });
            }
            start = start.max(h.end_ms);
        }
        if start < s.end_ms {
            out.push(Span { start_ms: start, end_ms: s.end_ms });
        }
    }
    out
}

fn overlap_ms(a: Span, b: Span) -> u32 {
    b.end_ms.min(a.end_ms).saturating_sub(b.start_ms.max(a.start_ms))
}

fn within(spans: &[Span], t_ms: u32) -> bool {
    spans.iter().any(|s| s.start_ms <= t_ms && t_ms < s.end_ms)
}

fn cast_before(run: &Run, spell_id: u32, t_ms: u32) -> Option<u32> {
    run.local.casts.iter().rev().find(|c| c.spell_id == spell_id && c.t_ms < t_ms).map(|c| c.t_ms)
}

/// When the base cooldown of `ability` was over at `t_ms`, or None when it may not have been. A cast before the log
/// is invisible, so an ability never cast yet is ready only from one cooldown after the log opens.
fn ready_since(run: &Run, ability: &Ability, t_ms: u32) -> Option<u32> {
    let cooldown_ms = ability.cooldown_s * 1000;
    let at = cast_before(run, ability.spell_id, t_ms).map_or(cooldown_ms, |c| c + cooldown_ms);
    (at <= t_ms).then_some(at)
}

/// The player has cast it at some point in the run, so they have it: the log does not list talents.
fn known(run: &Run, ability: &Ability) -> bool {
    run.local.casts.iter().any(|c| c.spell_id == ability.spell_id)
}

fn deaths(run: &Run, kit: Option<&Kit>, dead: &[Span], out: &mut Vec<Finding>) {
    let avoidable_ids = avoidable_in(run.dungeon.slug);
    for (death, span) in run.local.deaths.iter().zip(dead) {
        let hits: Vec<_> = death
            .recap
            .iter()
            .filter_map(|e| match e {
                RecapEvent::Damage { cause, source, amount, overkill, .. } => Some((cause, source, *amount, *overkill)),
                RecapEvent::Heal { .. } => None,
            })
            .collect();
        let cause = match hits.last() {
            Some((cause, source, amount, overkill)) => DeathCause::KillingBlow {
                cause: (*cause).clone(),
                source: (*source).clone(),
                amount: *amount,
                overkill: *overkill,
                avoidable: matches!(cause, Cause::Spell { spell_id } if avoidable_ids.contains(spell_id)),
            },
            None => DeathCause::Unknown,
        };
        let mut by_cause: BTreeMap<&Cause, (u64, u32)> = BTreeMap::new();
        for (cause, _, amount, _) in &hits {
            let entry = by_cause.entry(cause).or_default();
            entry.0 += u64::from(*amount);
            entry.1 += 1;
        }
        let mut last_seconds: Vec<SpellDamage> = by_cause
            .into_iter()
            .map(|(cause, (damage, hits))| SpellDamage { cause: cause.clone(), damage, hits })
            .collect();
        last_seconds.sort_by_key(|d| std::cmp::Reverse(d.damage));
        let defensives_ready = kit
            .map(|k| k.defensives.iter())
            .into_iter()
            .flatten()
            .filter(|a| known(run, a))
            .filter_map(|a| {
                Some(ReadyAbility {
                    spell_id: a.spell_id,
                    ready_by_base_cooldown_at_ms: ready_since(run, a, death.t_ms)?,
                })
            })
            .collect();
        let dead_ms = span.end_ms - span.start_ms;
        out.push(Finding {
            cost: Cost::from_millis(dead_ms + DEATH_PENALTY_MS),
            at_ms: death.t_ms,
            evidence: Evidence::Death { dead_ms, penalty_ms: DEATH_PENALTY_MS, cause, last_seconds, defensives_ready },
        });
    }
}

fn avoidable(run: &Run, alive_combat: &[Span], out: &mut Vec<Finding>) {
    let ids = avoidable_in(run.dungeon.slug);
    let fighting_ms: u32 = alive_combat.iter().map(|s| s.end_ms - s.start_ms).sum();
    if ids.is_empty() || fighting_ms == 0 || run.local.healing_taken == 0 {
        return;
    }
    let healing_per_s = run.local.healing_taken as f64 / (f64::from(fighting_ms) / 1000.0);
    let mut by_spell: BTreeMap<u32, (u64, u32, (u32, u32))> = BTreeMap::new();
    for h in &run.local.hits {
        let Cause::Spell { spell_id } = h.cause else { continue };
        if h.overkill > 0 || !ids.contains(&spell_id) {
            continue;
        }
        let entry = by_spell.entry(spell_id).or_default();
        entry.0 += u64::from(h.amount);
        entry.1 += 1;
        if h.amount > entry.2.0 {
            entry.2 = (h.amount, h.t_ms);
        }
    }
    for (spell_id, (damage, hits, (_, at_ms))) in by_spell {
        out.push(Finding {
            cost: Cost::from_seconds(damage as f64 / healing_per_s),
            at_ms,
            evidence: Evidence::AvoidableDamage { spell_id, damage, hits, healing_per_s: healing_per_s.round() as u64 },
        });
    }
}

fn missed_interrupts(run: &Run, kit: &Kit, dead: &[Span], out: &mut Vec<Finding>) {
    let (Some(interrupt), ids) = (&kit.interrupt, interruptible_in(run.dungeon.slug)) else { return };
    for cast in &run.enemy_casts {
        let Some(distance_yd) = cast.distance_yd else { continue };
        if cast.outcome != CastOutcome::Completed
            || !ids.contains(&cast.spell_id)
            || distance_yd > interrupt.range_yd
            || within(dead, cast.t_ms)
        {
            continue;
        }
        let Some(ready_at) = ready_since(run, &interrupt.ability, cast.t_ms) else { continue };
        let used_meanwhile = run
            .local
            .casts
            .iter()
            .any(|c| c.spell_id == interrupt.ability.spell_id && (cast.t_ms..=cast.end_ms).contains(&c.t_ms));
        if used_meanwhile {
            continue;
        }
        out.push(Finding {
            cost: Cost::from_millis(MISSED_INTERRUPT_COST_MS),
            at_ms: cast.t_ms,
            evidence: Evidence::MissedInterrupt {
                enemy_spell_id: cast.spell_id,
                source: cast.source.clone(),
                distance_yd,
                interrupt_spell_id: interrupt.ability.spell_id,
                ready_by_base_cooldown_since_ms: ready_at,
            },
        });
    }
}

fn held_cooldowns(run: &Run, kit: &Kit, alive_combat: &[Span], out: &mut Vec<Finding>) {
    for ability in kit.majors {
        let uses: Vec<u32> =
            run.local.casts.iter().filter(|c| c.spell_id == ability.spell_id).map(|c| c.t_ms).collect();
        let cooldown_ms = ability.cooldown_s * 1000;
        for (i, &used) in uses.iter().enumerate() {
            let fights = || run.combat.iter();
            if !fights().any(|s| s.start_ms.saturating_sub(PRE_PULL_MS) <= used && used <= s.end_ms) {
                out.push(Finding {
                    cost: Cost::from_millis(cooldown_ms),
                    at_ms: used,
                    evidence: Evidence::HeldCooldown {
                        spell_id: ability.spell_id,
                        cooldown_s: ability.cooldown_s,
                        misuse: CooldownMisuse::UsedOutOfCombat { used_at_ms: used },
                    },
                });
            }
            let ready_at = used + cooldown_ms;
            let next = uses.get(i + 1).copied();
            let window = Span { start_ms: ready_at, end_ms: next.unwrap_or(run.log_end_ms) };
            let held: u32 = alive_combat.iter().map(|s| overlap_ms(*s, window)).sum();
            if window.start_ms < window.end_ms && held >= cooldown_ms {
                out.push(Finding {
                    cost: Cost::from_millis(held),
                    at_ms: ready_at,
                    evidence: Evidence::HeldCooldown {
                        spell_id: ability.spell_id,
                        cooldown_s: ability.cooldown_s,
                        misuse: CooldownMisuse::HeldWhileReady {
                            ready_at_ms: ready_at,
                            held_in_combat_ms: held,
                            used_at_ms: next,
                        },
                    },
                });
            }
        }
    }
}

fn idle(run: &Run, alive_combat: &[Span], out: &mut Vec<Finding>) {
    for fight in alive_combat {
        let times = run.local.casts.iter().map(|c| c.t_ms).filter(|t| (fight.start_ms..fight.end_ms).contains(t));
        let (mut gaps, mut idle_ms, mut longest) = (0u32, 0u32, Span { start_ms: 0, end_ms: 0 });
        let mut previous: Option<u32> = None;
        for t in times {
            if let Some(p) = previous
                && t - p > IDLE_GAP_MS
            {
                gaps += 1;
                idle_ms += t - p - IDLE_GAP_MS;
                if t - p > longest.end_ms - longest.start_ms {
                    longest = Span { start_ms: p, end_ms: t };
                }
            }
            previous = Some(t);
        }
        if gaps > 0 {
            out.push(Finding {
                cost: Cost::from_millis(idle_ms),
                at_ms: longest.start_ms,
                evidence: Evidence::IdleInCombat { fight: *fight, gaps, idle_ms, longest },
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(start_ms: u32, end_ms: u32) -> Span {
        Span { start_ms, end_ms }
    }

    #[test]
    fn minus_cuts_holes_out_of_spans() {
        let spans = [span(0, 100), span(200, 300)];
        let holes = [span(50, 60), span(90, 210), span(290, 400)];
        assert_eq!(minus(&spans, &holes), [span(0, 50), span(60, 90), span(210, 290)]);
    }

    #[test]
    fn cost_rounds_to_the_millisecond() {
        assert_eq!(Cost::from_seconds(1.2345).as_millis(), 1235);
        assert_eq!(Cost::from_seconds(-3.0).as_millis(), 0);
    }
}
