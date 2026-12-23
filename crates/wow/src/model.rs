use serde::{Deserialize, Serialize};

use crate::dungeon::{Build, Dungeon};
use crate::loadout::Loadout;
use crate::spec::role_of_spec;
use crate::time::WallClock;

/// A unit id as the log writes it, `Player-1390-0D72A411`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Guid(pub(crate) String);

impl Guid {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// One Mythic+ key as the log shows it.
///
/// Every `*_ms` is milliseconds since `started_at`, the first `CHALLENGE_MODE_START` of the key in the log. A key
/// the player left and came back to (reload, disconnect) is one run: its second `CHALLENGE_MODE_START` continues the
/// first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Run {
    pub dungeon: Dungeon,
    pub level: u8,
    pub affixes: Vec<u32>,
    pub build: Build,
    pub started_at: WallClock,
    pub log_start: LogStart,
    pub ended: RunEnd,
    pub players: Vec<Player>,
    /// Only the pulls the log holds. A run that is `LogStart::MidKey` lacks the bosses killed before it.
    pub bosses: Vec<Boss>,
    pub local: LocalPlayer,
    /// The time of the last line of the key in the log. A completed key's own duration is longer: it holds the death
    /// penalties, and for a run that is `LogStart::MidKey` the time before the log.
    pub log_end_ms: u32,
    /// When the group fought, in order and apart: the stretches where a group player and a creature hurt each other
    /// (`COMBAT_GAP_MS` of quiet ends one), with the boss fights. The game writes no line for entering or leaving
    /// combat, so this is read from the damage.
    pub combat: Vec<Span>,
    /// The casts of creatures that ended in the log, a stop or a completion, with where they stood from the player.
    pub enemy_casts: Vec<EnemyCast>,
}

/// A stretch of the run, in milliseconds since `Run::started_at`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Span {
    pub start_ms: u32,
    pub end_ms: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CastOutcome {
    /// The creature's `SPELL_CAST_SUCCESS` followed its `SPELL_CAST_START`.
    Completed,
    /// A `SPELL_INTERRUPT` stopped it, by anyone.
    Interrupted,
}

/// A cast a creature began (`SPELL_CAST_START`) and that ended in the log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnemyCast {
    /// When the cast began.
    pub t_ms: u32,
    /// When it ended, by completing or by a stop.
    pub end_ms: u32,
    pub source: Guid,
    pub spell_id: u32,
    pub outcome: CastOutcome,
    /// From the creature where its cast completed to the player where the log last placed them, at most 3 s before,
    /// in the log's own yards. None for a stopped cast (the log gives no position then) and when no position of the
    /// player was that fresh.
    pub distance_yd: Option<u32>,
}

/// Where the log begins in the key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LogStart {
    /// The key's first `CHALLENGE_MODE_START` follows the reset line the game writes when a key begins.
    KeyStart,
    /// The log opens inside a key already running (logging started late, or the client reloaded). Nothing before it
    /// is known.
    MidKey {
        /// Key time spent before the log, `total time - logged time`. It includes the death penalties, so a few
        /// seconds do not prove a gap. None for a key that was not completed, which has no total.
        unlogged_ms: Option<u32>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RunEnd {
    /// `duration_ms` is the game's own key time, death penalties included and time before the log too.
    Completed {
        duration_ms: u32,
        /// None when the dungeon or the build's timer is unknown.
        in_time: Option<bool>,
    },
    /// The key was left, or the log ends inside it.
    Abandoned { at_ms: u32 },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Player {
    pub guid: Guid,
    /// `Name-Realm-EU`, as the log writes it.
    pub name: Option<String>,
    /// From `COMBATANT_INFO`, which the game writes at each boss pull. None for a player who left the group before
    /// the first one.
    pub spec_id: Option<u32>,
    pub local: bool,
}

impl Player {
    /// `class_spec`, lowercase with `_` between words. None when the spec is missing or this parser does not know it.
    pub fn role(&self) -> Option<&'static str> {
        role_of_spec(self.spec_id?)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Boss {
    pub encounter_id: u32,
    pub start_ms: u32,
    pub end_ms: u32,
    /// False for a wipe, and for a pull the log breaks off.
    pub killed: bool,
}

/// What the player whose log it is did and took. Keyed on ids, never on names.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LocalPlayer {
    pub guid: Guid,
    /// What the player had on at their latest boss pull. None when the log holds no `COMBATANT_INFO` of the player,
    /// which the game writes at each boss pull.
    pub loadout: Option<Loadout>,
    /// Every `SPELL_CAST_SUCCESS`, in log order.
    pub casts: Vec<Cast>,
    /// Damage taken, one entry per spell (or melee, or environment) and source, biggest first.
    pub damage_taken: Vec<DamageTaken>,
    pub deaths: Vec<Death>,
    pub interrupts: Vec<Interrupt>,
    /// Every aura the player had, buff or debuff, in the order it started.
    pub auras: Vec<AuraWindow>,
    /// Every hit the player took, in log order. `damage_taken` is the same hits summed.
    pub hits: Vec<Hit>,
    /// What heals did for the player, overhealing and healing absorbed left out, over the whole key.
    pub healing_taken: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hit {
    pub t_ms: u32,
    pub cause: Cause,
    pub source: Option<Guid>,
    /// The log's `amount`: overkill included, absorbed damage not.
    pub amount: u32,
    /// 0 when the hit did not kill (the log writes -1).
    pub overkill: u32,
    pub absorbed: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cast {
    pub t_ms: u32,
    pub spell_id: u32,
    pub target: Option<Guid>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Cause {
    Spell { spell_id: u32 },
    Melee,
    Environment,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DamageTaken {
    pub cause: Cause,
    /// None for damage the log gives no source (a periodic effect whose caster left).
    pub source: Option<Guid>,
    /// The log's `amount`, overkill included, absorbed damage not.
    pub amount: u64,
    pub absorbed: u64,
    pub hits: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Death {
    pub t_ms: u32,
    /// What hit and healed the player in the 10 s up to the death, oldest first.
    pub recap: Vec<RecapEvent>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RecapEvent {
    Damage {
        t_ms: u32,
        cause: Cause,
        source: Option<Guid>,
        amount: u32,
        /// 0 when the hit did not kill (the log writes -1).
        overkill: u32,
        absorbed: u32,
    },
    Heal {
        t_ms: u32,
        spell_id: u32,
        source: Option<Guid>,
        amount: u32,
        overhealing: u32,
        absorbed: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Interrupt {
    pub t_ms: u32,
    /// The player's interrupt.
    pub spell_id: u32,
    /// The cast it stopped.
    pub interrupted_spell_id: u32,
    pub target: Guid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuraKind {
    Buff,
    Debuff,
}

/// One aura on the player from applied to removed. Refreshes and stacks inside the window are not events of their own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuraWindow {
    pub spell_id: u32,
    pub source: Option<Guid>,
    pub kind: AuraKind,
    /// None for an aura already on when the key began, whose removal the log shows.
    pub start_ms: Option<u32>,
    /// The removal, or the end of the run (or of the log segment) for an aura never shown removed.
    pub end_ms: u32,
}
