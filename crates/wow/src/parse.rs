use std::collections::{HashMap, VecDeque};
use std::fmt;

use crate::dungeon::{Build, Dungeon};
use crate::fields::Fields;
use crate::loadout::Loadout;
use crate::model::*;
use crate::time::WallClock;

/// What the recap of a death keeps.
const RECAP_MS: i64 = 10_000;
/// Unit flags: the unit is a player; the player is the one whose log it is, or in their group.
const TYPE_PLAYER: u32 = 0x400;
const AFFILIATION_MINE: u32 = 0x1;
const AFFILIATION_GROUP: u32 = 0x1 | 0x2 | 0x4;
const NIL_GUID: &str = "0000000000000000";

/// Advanced combat logging adds 19 fields after the spell (or swing) block of a combat line: unit, owner, hp, max hp,
/// attack power, spell power, armor, absorb, 6 power fields, position x and y, map, facing, level.
const ADVANCED_FIELDS: usize = 19;
/// A combat line starts with the event, then source and destination as guid, name, flags and raid flags.
const BASE_FIELDS: usize = 9;
const SPELL_FIELDS: usize = 3;
/// Offsets inside the advanced block of the unit position, x then y (the block starts with the unit's guid).
const ADVANCED_X: usize = 14;
const ADVANCED_Y: usize = 15;
/// A pause this long in the damage between the group and creatures ends a stretch of `Run::combat`. A pull holds
/// such pauses (a boss that cannot be hit, a caster moving), which the boss windows cover; between two packs there is
/// the walk, longer than this. The game's own out-of-combat delay is not in the log.
const COMBAT_GAP_MS: u32 = 5000;
/// A position older than this when a cast ends does not place the player.
const POSITION_FRESH_MS: u32 = 3000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    /// The log holds keys, none of them written with advanced combat logging (`/combatlog` in the game, Settings >
    /// Network > Advanced Combat Logging). Without it the log has no positions, hit points or specs.
    AdvancedLoggingOff,
    /// A key starts before any `COMBAT_LOG_VERSION` line, so the log's layout is unknown.
    MissingHeader,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::AdvancedLoggingOff => {
                f.write_str("advanced combat logging was off: turn it on in the game's network settings")
            }
            ParseError::MissingHeader => f.write_str("the log has no COMBAT_LOG_VERSION line before its first key"),
        }
    }
}

impl std::error::Error for ParseError {}

#[derive(Debug, Clone, PartialEq)]
pub struct Parsed {
    pub runs: Vec<Run>,
    /// Lines that look like part of a key (or of a header) and could not be read. They are skipped.
    pub malformed_lines: u64,
    pub skipped: Skipped,
}

/// Keys left out of `Parsed::runs`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Skipped {
    /// Keys written with advanced combat logging off, in a log that also holds keys with it on.
    pub without_advanced_logging: u32,
    /// Keys in which no unit carried the "mine" flag, so the player whose log it is cannot be told.
    pub without_local_player: u32,
}

pub fn parse(bytes: &[u8]) -> Result<Vec<Run>, ParseError> {
    parse_report(bytes).map(|p| p.runs)
}

/// Reads the log one line at a time, never holding more than the current key. Events it does not know are skipped.
pub fn parse_report(bytes: &[u8]) -> Result<Parsed, ParseError> {
    let mut p = Parser::default();
    for line in bytes.split(|&b| b == b'\n') {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if !line.is_empty() {
            p.line(line)?;
        }
    }
    p.finish()
}

#[derive(Clone, Copy)]
struct Header {
    advanced: bool,
    build: Build,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Key {
    challenge_mode_id: u32,
    map_id: u32,
    level: u8,
    affixes: Vec<u32>,
}

impl Key {
    /// The key a `CHALLENGE_MODE_START` line names, from its fields.
    pub(crate) fn from_start(f: &[&str]) -> Option<Key> {
        let affixes = f.get(5)?.strip_prefix('[')?.strip_suffix(']')?;
        let affixes =
            if affixes.is_empty() { Vec::new() } else { affixes.split(',').map(num).collect::<Option<Vec<u32>>>()? };
        Some(Key { map_id: num(f.get(2)?)?, challenge_mode_id: num(f.get(3)?)?, level: num(f.get(4)?)?, affixes })
    }

    pub(crate) fn map_id(&self) -> u32 {
        self.map_id
    }
}

/// A `CHALLENGE_MODE_END` line.
pub(crate) struct EndLine {
    pub(crate) map_id: u32,
    pub(crate) success: u8,
    level: u8,
    pub(crate) total_ms: u32,
}

impl EndLine {
    pub(crate) fn parse(f: &[&str]) -> Option<Self> {
        Some(EndLine {
            map_id: num(f.get(1)?)?,
            success: num(f.get(2)?)?,
            level: num(f.get(3)?)?,
            total_ms: num(f.get(4)?)?,
        })
    }

    /// The game writes an end with every field zero when a key begins. It ends nothing.
    pub(crate) fn is_reset(&self) -> bool {
        self.success == 0 && self.level == 0
    }
}

struct Member {
    guid: Guid,
    name: Option<String>,
    spec_id: Option<u32>,
    /// From the player's latest `COMBATANT_INFO`.
    loadout: Option<Loadout>,
}

#[derive(Default)]
struct Tally {
    amount: u64,
    absorbed: u64,
    hits: u32,
}

struct Active {
    key: Key,
    start: WallClock,
    build: Build,
    advanced: bool,
    mid_key: bool,
    /// Latest time seen in the key.
    last: WallClock,
    local: Option<Guid>,
    members: Vec<Member>,
    member_index: HashMap<String, usize>,
    bosses: Vec<Boss>,
    open_boss: Option<(u32, u32)>,
    casts: Vec<Cast>,
    damage: HashMap<(Cause, Option<Guid>), Tally>,
    deaths: Vec<Death>,
    interrupts: Vec<Interrupt>,
    auras: Vec<AuraWindow>,
    open_auras: HashMap<(u32, Option<Guid>), usize>,
    recap: VecDeque<(WallClock, RecapEvent)>,
    hits: Vec<Hit>,
    healing: u64,
    combat: Vec<Span>,
    open_casts: HashMap<(String, u32), OpenCast>,
    enemy_casts: Vec<EnemyCast>,
    /// The player's latest position and when it was logged.
    local_pos: Option<(u32, f64, f64)>,
}

struct OpenCast {
    t_ms: u32,
    source: Guid,
}

impl Active {
    fn new(key: Key, start: WallClock, header: Header, mid_key: bool) -> Self {
        Active {
            key,
            start,
            build: header.build,
            advanced: header.advanced,
            mid_key,
            last: start,
            local: None,
            members: Vec::new(),
            member_index: HashMap::new(),
            bosses: Vec::new(),
            open_boss: None,
            casts: Vec::new(),
            damage: HashMap::new(),
            deaths: Vec::new(),
            interrupts: Vec::new(),
            auras: Vec::new(),
            open_auras: HashMap::new(),
            recap: VecDeque::new(),
            hits: Vec::new(),
            healing: 0,
            combat: Vec::new(),
            open_casts: HashMap::new(),
            enemy_casts: Vec::new(),
            local_pos: None,
        }
    }

    /// Damage between a group player and a creature at `t_ms`.
    fn fighting(&mut self, t_ms: u32) {
        match self.combat.last_mut() {
            Some(last) if t_ms.saturating_sub(last.end_ms) <= COMBAT_GAP_MS => last.end_ms = last.end_ms.max(t_ms),
            _ => self.combat.push(Span { start_ms: t_ms, end_ms: t_ms }),
        }
    }

    /// The fights of the key: the stretches of damage and the boss windows, merged.
    fn combat_spans(&self) -> Vec<Span> {
        let mut all: Vec<Span> = self.combat.clone();
        all.extend(self.bosses.iter().map(|b| Span { start_ms: b.start_ms, end_ms: b.end_ms }));
        all.sort_by_key(|s| (s.start_ms, s.end_ms));
        let mut merged: Vec<Span> = Vec::new();
        for s in all {
            match merged.last_mut() {
                Some(last) if s.start_ms <= last.end_ms => last.end_ms = last.end_ms.max(s.end_ms),
                _ => merged.push(s),
            }
        }
        merged
    }

    /// A creature's cast ended. A cast that never began in the log, or that another began since, is not kept.
    ///
    /// `at` is where the creature stood, which only the `SPELL_CAST_SUCCESS` line gives: a cast start and a stop
    /// carry no advanced block.
    fn end_cast(&mut self, source: &str, spell_id: u32, outcome: CastOutcome, t_ms: u32, at: Option<(f64, f64)>) {
        let Some(open) = self.open_casts.remove(&(source.to_owned(), spell_id)) else { return };
        let distance_yd = match (at, self.local_pos) {
            (Some((cx, cy)), Some((at, px, py))) if at <= t_ms && t_ms - at <= POSITION_FRESH_MS => {
                Some((cx - px).hypot(cy - py).round() as u32)
            }
            _ => None,
        };
        self.enemy_casts.push(EnemyCast {
            t_ms: open.t_ms,
            end_ms: t_ms,
            source: open.source,
            spell_id,
            outcome,
            distance_yd,
        });
    }

    fn is_local(&self, guid: &str) -> bool {
        self.local.as_ref().is_some_and(|l| l.as_str() == guid)
    }

    fn rel(&self, t: WallClock) -> u32 {
        u32::try_from((t.as_millis() - self.start.as_millis()).max(0)).unwrap_or(u32::MAX)
    }

    fn member(&mut self, guid: &str, name: Option<&str>) -> &mut Member {
        let i = match self.member_index.get(guid) {
            Some(&i) => i,
            None => {
                self.members.push(Member { guid: Guid(guid.to_owned()), name: None, spec_id: None, loadout: None });
                self.member_index.insert(guid.to_owned(), self.members.len() - 1);
                self.members.len() - 1
            }
        };
        let m = &mut self.members[i];
        if m.name.is_none() {
            m.name = name.map(str::to_owned);
        }
        m
    }

    /// The log breaks off (reload, disconnect) and the same key goes on: nothing in flight survives it.
    fn break_segment(&mut self) {
        let at = self.last;
        self.close_boss(at, false);
        self.close_auras(at);
        self.recap.clear();
        self.open_casts.clear();
    }

    fn close_boss(&mut self, at: WallClock, killed: bool) {
        if let Some((encounter_id, start_ms)) = self.open_boss.take() {
            let end_ms = self.rel(at).max(start_ms);
            self.bosses.push(Boss { encounter_id, start_ms, end_ms, killed });
        }
    }

    fn close_auras(&mut self, at: WallClock) {
        let end = self.rel(at);
        for (_, i) in self.open_auras.drain() {
            self.auras[i].end_ms = end.max(self.auras[i].start_ms.unwrap_or(0));
        }
    }

    fn remember(&mut self, t: WallClock, e: RecapEvent) {
        while self.recap.front().is_some_and(|(at, _)| t.as_millis() - at.as_millis() > RECAP_MS) {
            self.recap.pop_front();
        }
        self.recap.push_back((t, e));
    }

    fn finish(mut self, end: RunEnd) -> Result<Run, Skip> {
        if !self.advanced {
            return Err(Skip::NoAdvancedLogging);
        }
        let local = self.local.take().ok_or(Skip::NoLocalPlayer)?;
        let loadout = self.members.iter_mut().find(|m| m.guid == local).and_then(|m| m.loadout.take());
        let at = self.last;
        self.close_boss(at, false);
        self.close_auras(at);
        let combat = self.combat_spans();
        let log_end_ms = self.rel(self.last);
        let mut damage_taken: Vec<DamageTaken> = self
            .damage
            .into_iter()
            .map(|((cause, source), t)| DamageTaken {
                cause,
                source,
                amount: t.amount,
                absorbed: t.absorbed,
                hits: t.hits,
            })
            .collect();
        damage_taken.sort_by(|a, b| {
            b.amount.cmp(&a.amount).then_with(|| a.cause.cmp(&b.cause)).then_with(|| a.source.cmp(&b.source))
        });
        let log_start = if self.mid_key {
            let unlogged_ms = match end {
                RunEnd::Completed { duration_ms, .. } => {
                    let logged =
                        u32::try_from((self.last.as_millis() - self.start.as_millis()).max(0)).unwrap_or(u32::MAX);
                    Some(duration_ms.saturating_sub(logged))
                }
                RunEnd::Abandoned { .. } => None,
            };
            LogStart::MidKey { unlogged_ms }
        } else {
            LogStart::KeyStart
        };
        Ok(Run {
            dungeon: Dungeon::new(self.key.challenge_mode_id, self.key.map_id),
            level: self.key.level,
            affixes: self.key.affixes,
            build: self.build,
            started_at: self.start,
            log_start,
            ended: end,
            players: self
                .members
                .into_iter()
                .map(|m| Player { local: m.guid == local, guid: m.guid, name: m.name, spec_id: m.spec_id })
                .collect(),
            bosses: self.bosses,
            local: LocalPlayer {
                guid: local,
                loadout,
                casts: self.casts,
                damage_taken,
                deaths: self.deaths,
                interrupts: self.interrupts,
                auras: self.auras,
                hits: self.hits,
                healing_taken: self.healing,
            },
            log_end_ms,
            combat,
            enemy_casts: self.enemy_casts,
        })
    }
}

enum Skip {
    NoAdvancedLogging,
    NoLocalPlayer,
}

#[derive(Default)]
struct Parser<'a> {
    header: Option<Header>,
    active: Option<Active>,
    /// A `CHALLENGE_MODE_END` with success 0 and level 0 came since the last start: the game writes it when a key
    /// begins, so the start that follows is the key's own.
    reset_seen: bool,
    runs: Vec<Run>,
    malformed: u64,
    keys: u32,
    skipped: Skipped,
    fields: Vec<&'a str>,
}

fn num<T: std::str::FromStr>(s: &str) -> Option<T> {
    s.parse().ok()
}

fn flags(s: &str) -> Option<u32> {
    u32::from_str_radix(s.strip_prefix("0x")?, 16).ok()
}

fn guid_or_none(s: &str) -> Option<Guid> {
    (s != NIL_GUID && s != "nil").then(|| Guid(s.to_owned()))
}

fn name_of(s: &str) -> Option<&str> {
    let n = s.strip_prefix('"')?.strip_suffix('"')?;
    (!n.is_empty()).then_some(n)
}

/// The log's -1 and its missing values (`nil`) read as 0.
fn amount(s: &str) -> Option<u32> {
    match s {
        "nil" => Some(0),
        _ => num::<i64>(s).map(|n| u32::try_from(n.max(0)).unwrap_or(u32::MAX)),
    }
}

impl<'a> Parser<'a> {
    fn line(&mut self, line: &'a [u8]) -> Result<(), ParseError> {
        let Ok(line) = std::str::from_utf8(line) else {
            if self.active.is_some() {
                self.malformed += 1;
            }
            return Ok(());
        };
        let Some((ts, rest)) = line.split_once("  ") else {
            self.malformed += 1;
            return Ok(());
        };
        let event = rest.split(',').next().unwrap_or(rest);
        let relevant = self.active.is_some()
            || matches!(event, "COMBAT_LOG_VERSION" | "CHALLENGE_MODE_START" | "CHALLENGE_MODE_END");
        if !relevant {
            return Ok(());
        }
        let Some(t) = WallClock::parse(ts) else {
            self.malformed += 1;
            return Ok(());
        };
        let mut fields = std::mem::take(&mut self.fields);
        fields.clear();
        fields.extend(Fields::new(rest));
        let result = self.event(t, event, &fields);
        self.fields = fields;
        result
    }

    fn event(&mut self, t: WallClock, event: &str, f: &[&'a str]) -> Result<(), ParseError> {
        // Header and start lines can follow a break in the log: they are not events of the key.
        if let Some(a) =
            self.active.as_mut().filter(|_| !matches!(event, "COMBAT_LOG_VERSION" | "CHALLENGE_MODE_START"))
        {
            a.last = a.last.max(t);
        }
        let ok = match event {
            "COMBAT_LOG_VERSION" => self.header(f),
            "CHALLENGE_MODE_START" => return self.start(t, f),
            "CHALLENGE_MODE_END" => self.end(t, f),
            "ENCOUNTER_START" => self.encounter_start(t, f),
            "ENCOUNTER_END" => self.encounter_end(t, f),
            "COMBATANT_INFO" => self.combatant_info(f),
            _ => self.combat(t, event, f),
        };
        if ok.is_none() {
            self.malformed += 1;
        }
        Ok(())
    }

    fn header(&mut self, f: &[&str]) -> Option<()> {
        let value = |key: &str| f.iter().skip(2).step_by(2).position(|k| *k == key).and_then(|i| f.get(3 + 2 * i));
        let advanced = value("ADVANCED_LOG_ENABLED")? == &"1";
        let build = Build::parse(value("BUILD_VERSION")?)?;
        self.header = Some(Header { advanced, build });
        if let Some(a) = self.active.as_mut() {
            a.advanced &= advanced;
        }
        Some(())
    }

    fn start(&mut self, t: WallClock, f: &[&str]) -> Result<(), ParseError> {
        let Some(key) = Key::from_start(f) else {
            self.malformed += 1;
            return Ok(());
        };
        let mid_key = !std::mem::take(&mut self.reset_seen);
        match self.active.as_mut() {
            Some(a) if a.key == key => {
                a.break_segment();
                if let Some(h) = self.header {
                    a.advanced &= h.advanced;
                }
            }
            _ => {
                let header = self.header.ok_or(ParseError::MissingHeader)?;
                self.close_active_abandoned();
                self.active = Some(Active::new(key, t, header, mid_key));
            }
        }
        Ok(())
    }

    fn end(&mut self, t: WallClock, f: &[&str]) -> Option<()> {
        let end = EndLine::parse(f)?;
        if end.is_reset() {
            self.reset_seen = true;
            return Some(());
        }
        let a = self.active.as_ref()?;
        if a.key.map_id != end.map_id {
            return None;
        }
        let EndLine { success, total_ms, .. } = end;
        let end = if success == 1 {
            let in_time = Dungeon::new(a.key.challenge_mode_id, a.key.map_id).in_time(total_ms, a.build);
            RunEnd::Completed { duration_ms: total_ms, in_time }
        } else {
            RunEnd::Abandoned { at_ms: a.rel(t) }
        };
        self.close_active(end);
        Some(())
    }

    fn close_active_abandoned(&mut self) {
        if let Some(a) = &self.active {
            let end = RunEnd::Abandoned { at_ms: a.rel(a.last) };
            self.close_active(end);
        }
    }

    fn close_active(&mut self, end: RunEnd) {
        let Some(a) = self.active.take() else { return };
        self.keys += 1;
        match a.finish(end) {
            Ok(run) => self.runs.push(run),
            Err(Skip::NoAdvancedLogging) => self.skipped.without_advanced_logging += 1,
            Err(Skip::NoLocalPlayer) => self.skipped.without_local_player += 1,
        }
    }

    fn encounter_start(&mut self, t: WallClock, f: &[&str]) -> Option<()> {
        let id = num(f.get(1)?)?;
        let a = self.active.as_mut()?;
        a.close_boss(t, false);
        a.open_boss = Some((id, a.rel(t)));
        Some(())
    }

    fn encounter_end(&mut self, t: WallClock, f: &[&str]) -> Option<()> {
        let (id, success): (u32, u8) = (num(f.get(1)?)?, num(f.get(5)?)?);
        let a = self.active.as_mut()?;
        (a.open_boss?.0 == id).then_some(())?;
        a.close_boss(t, success == 1);
        Some(())
    }

    fn combatant_info(&mut self, f: &[&str]) -> Option<()> {
        let a = self.active.as_mut()?;
        let guid = *f.get(1)?;
        // From 12.0 a field after intellect shifts the ratings by one: the spec id is field 25, not 24. It is the last
        // number before the talent list.
        let at = if a.build.major >= 12 { 25 } else { 24 };
        let spec_id = num(f.get(at)?)?;
        f.get(at + 1)?.starts_with('[').then_some(())?;
        let member = a.member(guid, None);
        member.spec_id = Some(spec_id);
        // The talent list and the gear list follow the spec, with the PvP talents between them.
        member.loadout = Some(Loadout::parse(f.get(at + 1)?, f.get(at + 3)?)?);
        Some(())
    }

    fn combat(&mut self, t: WallClock, event: &str, f: &[&str]) -> Option<()> {
        let a = self.active.as_mut()?;
        let combat = ["SPELL_", "SWING_", "RANGE_", "ENVIRONMENTAL_", "DAMAGE_"].iter().any(|p| event.starts_with(p));
        if !combat && !matches!(event, "UNIT_DIED" | "PARTY_KILL") {
            return Some(());
        }
        if f.len() < BASE_FIELDS {
            return None;
        }
        let mut group = [false; 2];
        for (side, (guid, name, unit_flags)) in [(f[1], f[2], f[3]), (f[5], f[6], f[7])].into_iter().enumerate() {
            if !guid.starts_with("Player-") {
                continue;
            }
            let unit_flags = flags(unit_flags)?;
            if unit_flags & TYPE_PLAYER == 0 {
                continue;
            }
            if unit_flags & AFFILIATION_MINE != 0 && a.local.is_none() {
                a.local = Some(Guid(guid.to_owned()));
            }
            if unit_flags & AFFILIATION_GROUP != 0 {
                a.member(guid, name_of(name));
                group[side] = true;
            }
        }
        let (from_local, to_local) = (a.is_local(f[1]), a.is_local(f[5]));
        let rel = a.rel(t);
        let creature = |guid: &str| guid.starts_with("Creature-") || guid.starts_with("Vehicle-");
        if matches!(event, "SPELL_DAMAGE" | "SPELL_PERIODIC_DAMAGE" | "RANGE_DAMAGE" | "SWING_DAMAGE")
            && ((group[0] && creature(f[5])) || (group[1] && creature(f[1])))
        {
            a.fighting(rel);
        }
        let prefix = match event {
            "SPELL_CAST_START"
            | "SPELL_CAST_SUCCESS"
            | "SPELL_DAMAGE"
            | "SPELL_PERIODIC_DAMAGE"
            | "RANGE_DAMAGE"
            | "SPELL_HEAL"
            | "SPELL_PERIODIC_HEAL"
            | "SPELL_ENERGIZE"
            | "SPELL_PERIODIC_ENERGIZE" => Some(SPELL_FIELDS),
            "SWING_DAMAGE" => Some(0),
            _ => None,
        };
        let position = prefix.and_then(|p| {
            let at = BASE_FIELDS + p;
            Some((*f.get(at)?, num::<f64>(f.get(at + ADVANCED_X)?)?, num::<f64>(f.get(at + ADVANCED_Y)?)?))
        });
        if let Some((info, x, y)) = position
            && a.is_local(info)
        {
            a.local_pos = Some((rel, x, y));
        }
        if event == "SPELL_INTERRUPT" {
            a.end_cast(f[5], num(f.get(12)?)?, CastOutcome::Interrupted, rel, None);
        }
        match event {
            "SPELL_CAST_SUCCESS" if from_local => {
                a.casts.push(Cast { t_ms: rel, spell_id: num(f.get(9)?)?, target: guid_or_none(f[5]) });
            }
            "SPELL_CAST_START" if creature(f[1]) => {
                let spell_id = num(f.get(9)?)?;
                let open = OpenCast { t_ms: rel, source: Guid(f[1].to_owned()) };
                a.open_casts.insert((f[1].to_owned(), spell_id), open);
            }
            "SPELL_CAST_SUCCESS" if creature(f[1]) => {
                let at = position.filter(|(info, ..)| *info == f[1]).map(|(_, x, y)| (x, y));
                a.end_cast(f[1], num(f.get(9)?)?, CastOutcome::Completed, rel, at);
            }
            "SPELL_DAMAGE" | "SPELL_PERIODIC_DAMAGE" | "RANGE_DAMAGE" if to_local => {
                let cause = Cause::Spell { spell_id: num(f.get(9)?)? };
                Self::damage(a, t, rel, f, cause, BASE_FIELDS + SPELL_FIELDS)?;
            }
            "SWING_DAMAGE" if to_local => Self::damage(a, t, rel, f, Cause::Melee, BASE_FIELDS)?,
            // The first field after the base is the kind of hazard (`Falling`, `Lava`).
            "ENVIRONMENTAL_DAMAGE" if to_local => Self::damage(a, t, rel, f, Cause::Environment, BASE_FIELDS + 1)?,
            "SPELL_HEAL" | "SPELL_PERIODIC_HEAL" if to_local => {
                let at = BASE_FIELDS + SPELL_FIELDS + ADVANCED_FIELDS;
                let (healed, overhealing, absorbed) =
                    (amount(f.get(at)?)?, amount(f.get(at + 2)?)?, amount(f.get(at + 3)?)?);
                a.healing += u64::from(healed.saturating_sub(overhealing).saturating_sub(absorbed));
                let e = RecapEvent::Heal {
                    t_ms: rel,
                    spell_id: num(f.get(9)?)?,
                    source: guid_or_none(f[1]),
                    amount: healed,
                    overhealing,
                    absorbed,
                };
                a.remember(t, e);
            }
            "SPELL_INTERRUPT" if from_local => {
                a.interrupts.push(Interrupt {
                    t_ms: rel,
                    spell_id: num(f.get(9)?)?,
                    interrupted_spell_id: num(f.get(12)?)?,
                    target: Guid(f[5].to_owned()),
                });
            }
            "SPELL_AURA_APPLIED" | "SPELL_AURA_REMOVED" if to_local => {
                let kind = match *f.get(12)? {
                    "BUFF" => AuraKind::Buff,
                    "DEBUFF" => AuraKind::Debuff,
                    _ => return None,
                };
                let spell_id = num(f.get(9)?)?;
                let source = guid_or_none(f[1]);
                let open = a.open_auras.get(&(spell_id, source.clone())).copied();
                match (event, open) {
                    ("SPELL_AURA_APPLIED", None) => {
                        a.open_auras.insert((spell_id, source.clone()), a.auras.len());
                        a.auras.push(AuraWindow { spell_id, source, kind, start_ms: Some(rel), end_ms: rel });
                    }
                    ("SPELL_AURA_REMOVED", Some(i)) => {
                        a.auras[i].end_ms = rel.max(a.auras[i].start_ms.unwrap_or(0));
                        a.open_auras.remove(&(spell_id, source));
                    }
                    ("SPELL_AURA_REMOVED", None) => {
                        a.auras.push(AuraWindow { spell_id, source, kind, start_ms: None, end_ms: rel })
                    }
                    _ => {}
                }
            }
            "UNIT_DIED" if to_local => {
                // The last field is 1 when the unit feigned death.
                if *f.get(9)? == "0" {
                    let recap = a
                        .recap
                        .iter()
                        .filter(|(at, _)| t.as_millis() - at.as_millis() <= RECAP_MS)
                        .map(|(_, e)| e.clone())
                        .collect();
                    a.deaths.push(Death { t_ms: rel, recap });
                }
            }
            _ => {}
        }
        Some(())
    }

    /// `at` is the index of the first advanced field.
    fn damage(a: &mut Active, t: WallClock, rel: u32, f: &[&str], cause: Cause, at: usize) -> Option<()> {
        let at = at + ADVANCED_FIELDS;
        let (amount, overkill, absorbed) = (amount(f.get(at)?)?, amount(f.get(at + 2)?)?, amount(f.get(at + 6)?)?);
        let source = guid_or_none(f[1]);
        let tally = a.damage.entry((cause.clone(), source.clone())).or_default();
        tally.amount += u64::from(amount);
        tally.absorbed += u64::from(absorbed);
        tally.hits += 1;
        a.hits.push(Hit { t_ms: rel, cause: cause.clone(), source: source.clone(), amount, overkill, absorbed });
        a.remember(t, RecapEvent::Damage { t_ms: rel, cause, source, amount, overkill, absorbed });
        Some(())
    }

    fn finish(mut self) -> Result<Parsed, ParseError> {
        self.close_active_abandoned();
        if self.keys > 0 && self.runs.is_empty() && self.skipped.without_advanced_logging > 0 {
            return Err(ParseError::AdvancedLoggingOff);
        }
        Ok(Parsed { runs: self.runs, malformed_lines: self.malformed, skipped: self.skipped })
    }
}
