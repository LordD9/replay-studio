//! Following a player's priorities from one key to the next, with no model: a priority is a finding of a run, kept as
//! a `FindingKey` and the totals of that key, and the next run of the same player answers it with a `Verdict`.
//!
//! A key groups the findings that are the same mistake: one spell, or one ability, or all the idle gaps. The totals of
//! a key are the cost and the occurrences of all its findings in the run (`Finding::occurrences` says what one counts).
//!
//! Thresholds, all on the cost of the key (`Cost`, milliseconds, so the comparison is exact):
//!
//! - `Fixed`: the key has no finding in the new run.
//! - `Better`: the cost fell by at least a third (`now * 3 <= before * 2`), or, with a cost that did not rise by a
//!   third, there are fewer occurrences.
//! - `Worse`: the cost rose by at least a third (`now * 3 >= before * 4`). It wins over fewer occurrences.
//! - `Same`: everything else.
//! - `Unknown`: the logs cannot tell, whatever the numbers say. See `UnknownWhy`.
//!
//! A third is a change that two keys of different dungeons and lengths do not produce by themselves: the idle time of
//! the two real keys of #161, 22.4 s and 19.5 s, differs by 13 % and stays `Same`.

use serde::{Deserialize, Serialize};

use crate::data::{avoidable_in, avoidable_spells, interruptible_in, interruptible_spells, kit};
use crate::findings::{Cost, DeathCause, Evidence, Finding};
use crate::model::{Cause, LogStart, Run};

/// The cost falls to at most this share of the earlier one for `Better`: 2 over 3.
const BETTER_AT_MOST: (u64, u64) = (2, 3);
/// The cost rises to at least this share of the earlier one for `Worse`: 4 over 3.
const WORSE_AT_LEAST: (u64, u64) = (4, 3);

/// What makes two findings the same mistake, in two runs.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FindingKey {
    /// By what killed the player. None when the recap holds no damage.
    Death {
        cause: Option<Cause>,
    },
    AvoidableDamage {
        spell_id: u32,
    },
    /// By the spell that went through.
    MissedInterrupt {
        enemy_spell_id: u32,
    },
    HeldCooldown {
        spell_id: u32,
    },
    /// All the idle gaps of the run are one key.
    IdleInCombat,
}

impl Finding {
    pub fn key(&self) -> FindingKey {
        match &self.evidence {
            Evidence::Death { cause, .. } => FindingKey::Death {
                cause: match cause {
                    DeathCause::KillingBlow { cause, .. } => Some(cause.clone()),
                    DeathCause::Unknown => None,
                },
            },
            Evidence::AvoidableDamage { spell_id, .. } => FindingKey::AvoidableDamage { spell_id: *spell_id },
            Evidence::MissedInterrupt { enemy_spell_id, .. } => {
                FindingKey::MissedInterrupt { enemy_spell_id: *enemy_spell_id }
            }
            Evidence::HeldCooldown { spell_id, .. } => FindingKey::HeldCooldown { spell_id: *spell_id },
            Evidence::IdleInCombat { .. } => FindingKey::IdleInCombat,
        }
    }

    /// How many times the mistake happened: the hits of avoidable damage, the gaps of an idle stretch, one for the
    /// others.
    pub fn occurrences(&self) -> u32 {
        match &self.evidence {
            Evidence::AvoidableDamage { hits, .. } => *hits,
            Evidence::IdleInCombat { gaps, .. } => *gaps,
            Evidence::Death { .. } | Evidence::MissedInterrupt { .. } | Evidence::HeldCooldown { .. } => 1,
        }
    }
}

/// The cost and occurrences of all the findings of one key in a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Total {
    pub cost: Cost,
    pub occurrences: u32,
}

/// The totals of `key` in `findings`. None when the run has no finding of that key.
pub fn total(findings: &[Finding], key: &FindingKey) -> Option<Total> {
    let mut of_key = findings.iter().filter(|f| f.key() == *key).peekable();
    of_key.peek()?;
    let (cost, occurrences) = of_key.fold((0u32, 0u32), |(cost, n), f| {
        (cost.saturating_add(f.cost.as_millis()), n.saturating_add(f.occurrences()))
    });
    Some(Total { cost: Cost::from_millis(cost), occurrences })
}

/// A finding a review put first, as the next review reads it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Priority {
    pub key: FindingKey,
    /// Where the finding the review named is, in key seconds as the findings' timeline markers are.
    pub at_s: f64,
    /// The totals of the key in the run the review was of.
    pub total: Total,
    /// The log of that run: from a mid-key log, a later run costs more for being more complete.
    pub log_start: LogStart,
}

impl Priority {
    /// None when `chosen` is not one of `findings`.
    pub fn of(run: &Run, findings: &[Finding], chosen: &Finding) -> Option<Priority> {
        let key = chosen.key();
        Some(Priority {
            at_s: f64::from(chosen.at_ms) / 1000.0,
            total: total(findings, &key)?,
            key,
            log_start: run.log_start,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum UnknownWhy {
    /// The new log opens inside the key: what is missing from it may hold the mistake, so an improvement is not shown.
    LogStartsMidKey,
    /// The earlier log opened inside the key: the new run costs more for being more complete, so a loss is not shown.
    EarlierLogStartedMidKey,
    /// The mistake is a spell of another dungeon, which this key cannot hold.
    OtherDungeon,
    /// The ability or interrupt is not the local player's in this run: another spec, or one the tables lack.
    OtherSpec,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "verdict", rename_all = "snake_case")]
pub enum Verdict {
    Fixed,
    Better,
    Same,
    Worse,
    Unknown { why: UnknownWhy },
}

/// An earlier priority checked against a new run. `now` is None when the key is absent from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Followed {
    #[serde(flatten)]
    pub verdict: Verdict,
    pub now: Option<Total>,
}

/// Checks `earlier` against `run` and its `findings` (`findings(run)`).
pub fn follow(earlier: &Priority, run: &Run, findings: &[Finding]) -> Followed {
    let now = total(findings, &earlier.key);
    let new_log_partial = matches!(run.log_start, LogStart::MidKey { .. });
    let earlier_log_partial = matches!(earlier.log_start, LogStart::MidKey { .. });
    let unknown = |why| Verdict::Unknown { why };
    let verdict = match now {
        None => match could_recur(&earlier.key, run) {
            Err(why) => unknown(why),
            Ok(()) if new_log_partial => unknown(UnknownWhy::LogStartsMidKey),
            Ok(()) => Verdict::Fixed,
        },
        Some(now) => match compare(earlier.total, now) {
            Verdict::Better if new_log_partial => unknown(UnknownWhy::LogStartsMidKey),
            Verdict::Worse if earlier_log_partial => unknown(UnknownWhy::EarlierLogStartedMidKey),
            v => v,
        },
    };
    Followed { verdict, now }
}

fn compare(before: Total, now: Total) -> Verdict {
    let (before_ms, now_ms) = (u64::from(before.cost.as_millis()), u64::from(now.cost.as_millis()));
    if now_ms * BETTER_AT_MOST.1 <= before_ms * BETTER_AT_MOST.0 {
        Verdict::Better
    } else if now_ms * WORSE_AT_LEAST.1 >= before_ms * WORSE_AT_LEAST.0 {
        Verdict::Worse
    } else if now.occurrences < before.occurrences {
        Verdict::Better
    } else {
        Verdict::Same
    }
}

/// Whether a key absent from `run` says anything: whether this key could have held it.
///
/// A death by a spell that no list knows is taken to be able to recur anywhere.
fn could_recur(key: &FindingKey, run: &Run) -> Result<(), UnknownWhy> {
    let slug = run.dungeon.slug;
    let spec = run.players.iter().find(|p| p.local).and_then(|p| p.spec_id).and_then(kit);
    let this_dungeon =
        |spell_id: &u32| avoidable_in(slug).contains(spell_id) || interruptible_in(slug).contains(spell_id);
    let in_another_dungeon = |spell_id: &u32| {
        avoidable_spells()
            .iter()
            .chain(interruptible_spells())
            .any(|(other, ids)| Some(*other) != slug && ids.contains(spell_id))
    };
    match key {
        FindingKey::IdleInCombat | FindingKey::Death { cause: None | Some(Cause::Melee | Cause::Environment) } => {
            Ok(())
        }
        FindingKey::Death { cause: Some(Cause::Spell { spell_id }) } => {
            if in_another_dungeon(spell_id) && !this_dungeon(spell_id) { Err(UnknownWhy::OtherDungeon) } else { Ok(()) }
        }
        FindingKey::AvoidableDamage { spell_id } => {
            if avoidable_in(slug).contains(spell_id) {
                Ok(())
            } else {
                Err(UnknownWhy::OtherDungeon)
            }
        }
        FindingKey::MissedInterrupt { enemy_spell_id } => {
            if !interruptible_in(slug).contains(enemy_spell_id) {
                Err(UnknownWhy::OtherDungeon)
            } else if spec.is_some_and(|k| k.interrupt.is_some()) {
                Ok(())
            } else {
                Err(UnknownWhy::OtherSpec)
            }
        }
        FindingKey::HeldCooldown { spell_id } => {
            if spec.is_some_and(|k| k.majors.iter().any(|a| a.spell_id == *spell_id)) {
                Ok(())
            } else {
                Err(UnknownWhy::OtherSpec)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn total(cost_ms: u32, occurrences: u32) -> Total {
        Total { cost: Cost::from_millis(cost_ms), occurrences }
    }

    #[test]
    fn a_cost_down_by_a_third_is_better_and_just_under_is_not() {
        assert_eq!(compare(total(9000, 5), total(6000, 5)), Verdict::Better);
        assert_eq!(compare(total(9000, 5), total(6001, 5)), Verdict::Same);
    }

    #[test]
    fn a_cost_up_by_a_third_is_worse_and_just_under_is_not() {
        assert_eq!(compare(total(9000, 5), total(12_000, 5)), Verdict::Worse);
        assert_eq!(compare(total(9000, 5), total(11_999, 5)), Verdict::Same);
    }

    #[test]
    fn fewer_occurrences_are_better_unless_the_cost_rose_by_a_third() {
        assert_eq!(compare(total(9000, 5), total(9500, 4)), Verdict::Better);
        assert_eq!(compare(total(9000, 5), total(13_000, 4)), Verdict::Worse);
        assert_eq!(compare(total(9000, 5), total(9500, 5)), Verdict::Same);
    }
}
