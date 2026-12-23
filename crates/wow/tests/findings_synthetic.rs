//! Synthetic logs for the findings, written for #157. Every number is the one the log below it holds, so the expected
//! values are worked out by hand. The real key is `blinding_vale.rs`. The player is a Elemental Shaman (spec 262) in
//! The Blinding Vale (584), whose avoidable and interruptible spells `data.rs` lists; the key starts at second 0.

use wow::*;

type R<T = ()> = Result<T, Box<dyn std::error::Error>>;

const ME: &str = "Player-1-AAAAAAAA";
const MATE: &str = "Player-1-BBBBBBBB";
const MOB: &str = "Creature-0-1-2-3-4-5";
const BELCH_SPORES: u32 = 1_263_636;
const SOLAR_BREATH: u32 = 1_242_138;
const LIGHT_BOLT_VOLLEY: u32 = 1_301_834;
const WIND_SHEAR: u32 = 57_994;
const ASTRAL_SHIFT: u32 = 108_271;
const ASCENDANCE: u32 = 114_050;
const FIRE_ELEMENTAL: u32 = 198_067;
/// A spell the tables know nothing of.
const FILLER: u32 = 1;

fn adv(guid: &str, x: f64, y: f64) -> String {
    format!("{guid},0000000000000000,100,100,0,0,0,0,0,0,0,0,0,0,{x},{y},1,1.0,80")
}

fn header() -> String {
    "1/2/2027 10:00:00.0000  COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,12.1.7,PROJECT_ID,1".into()
}

fn at(sec: u32, rest: &str) -> String {
    format!("1/2/2027 10:{:02}:{:02}.5000  {rest}", sec / 60, sec % 60)
}

fn reset() -> String {
    at(0, "CHALLENGE_MODE_END,2859,0,0,0,0.000000,0.000000")
}

fn start() -> String {
    at(0, "CHALLENGE_MODE_START,\"Dungeon\",2859,584,10,[9,10]")
}

fn end(sec: u32, total_ms: u32) -> String {
    at(sec, &format!("CHALLENGE_MODE_END,2859,1,10,{total_ms},0.000000,0.000000"))
}

fn spec(sec: u32, spec: u32) -> String {
    at(
        sec,
        &format!(
            "COMBATANT_INFO,{ME},0,1,2,3,4,0,0,0,0,5,5,5,0,6,7,7,7,8,9,10,10,10,11,{spec},[(1,2,3)],(0,0,0,0),[],[]"
        ),
    )
}

/// The player casts `spell` at (x, 0).
fn casts(sec: u32, spell: u32, x: f64) -> String {
    at(
        sec,
        &format!(
            "SPELL_CAST_SUCCESS,{ME},\"Me-R-EU\",0x511,0x80000000,0000000000000000,nil,0x80000000,0x80000000,{spell},\"S\",0x1,{}",
            adv(ME, x, 0.0)
        ),
    )
}

/// The creature hits the player. An overkill of -1 is a hit that did not kill.
fn hits(sec: u32, spell: u32, amount: u32, overkill: i32) -> String {
    at(
        sec,
        &format!(
            "SPELL_DAMAGE,{MOB},\"Boss\",0xa48,0x80000000,{ME},\"Me-R-EU\",0x511,0x80000000,{spell},\"X\",0x1,{},{amount},{amount},{overkill},1,0,0,0,nil,nil,nil,ST",
            adv(ME, 0.0, 0.0)
        ),
    )
}

fn heals(sec: u32, amount: u32, overhealing: u32) -> String {
    at(
        sec,
        &format!(
            "SPELL_HEAL,{MATE},\"Mate-R-EU\",0x512,0x80000000,{ME},\"Me-R-EU\",0x511,0x80000000,5,\"H\",0x1,{},{amount},{amount},{overhealing},0,nil",
            adv(ME, 0.0, 0.0)
        ),
    )
}

fn dies(sec: u32) -> String {
    at(sec, &format!("UNIT_DIED,0000000000000000,nil,0x80000000,0x80000000,{ME},\"Me-R-EU\",0x511,0x80000000,0"))
}

fn mob_starts(sec: u32, spell: u32) -> String {
    at(
        sec,
        &format!(
            "SPELL_CAST_START,{MOB},\"Boss\",0xa48,0x80000000,0000000000000000,nil,0x80000000,0x80000000,{spell},\"X\",0x1"
        ),
    )
}

/// The creature's cast completes while it stands at (x, 0).
fn mob_completes(sec: u32, spell: u32, x: f64) -> String {
    at(
        sec,
        &format!(
            "SPELL_CAST_SUCCESS,{MOB},\"Boss\",0xa48,0x80000000,0000000000000000,nil,0x80000000,0x80000000,{spell},\"X\",0x1,{}",
            adv(MOB, x, 0.0)
        ),
    )
}

fn mob_is_stopped(sec: u32, spell: u32) -> String {
    at(
        sec,
        &format!(
            "SPELL_INTERRUPT,{ME},\"Me-R-EU\",0x511,0x80000000,{MOB},\"Boss\",0xa48,0x80000000,{WIND_SHEAR},\"Wind Shear\",0x8,{spell},\"X\",0x1"
        ),
    )
}

fn run_of(lines: &[String]) -> R<Run> {
    let mut s = lines.join("\r\n");
    s.push_str("\r\n");
    let mut runs = parse(s.as_bytes())?;
    assert_eq!(runs.len(), 1);
    Ok(runs.remove(0))
}

/// A key from its start: reset, start, the spec of the player, then `body` in time order, then the end.
fn key(body: Vec<String>, end_sec: u32) -> Vec<String> {
    log(vec![header(), reset(), start(), spec(0, 262)], body, end(end_sec, end_sec * 1000))
}

/// `opening`, the lines of `body` sorted by their timestamp (all `at` lines share one width, and a sort that keeps
/// the order of equal ones), then `closing`.
fn log(opening: Vec<String>, mut body: Vec<String>, closing: String) -> Vec<String> {
    body.sort_by(|a, b| a[..23].cmp(&b[..23]));
    let mut lines = opening;
    lines.extend(body);
    lines.push(closing);
    lines
}

fn of_kind(r: &Run, kind: FindingKind) -> Vec<Finding> {
    findings(r).into_iter().filter(|f| f.kind() == kind).collect()
}

/// A fight from second `from` to `to`, a filler hit every 4 s, which `COMBAT_GAP_MS` keeps as one stretch.
fn fight(from: u32, to: u32) -> Vec<String> {
    (from..=to).step_by(4).map(|s| hits(s, FILLER, 1000, -1)).collect()
}

#[test]
fn a_death_costs_the_time_dead_and_the_timer_and_lists_the_defensives_that_were_ready() -> R {
    let mut body = vec![casts(5, ASTRAL_SHIFT, 0.0)];
    body.extend([heals(100, 3000, 1000), hits(145, SOLAR_BREATH, 100_000, -1)]);
    body.extend([hits(149, FILLER, 40_000, -1), hits(150, SOLAR_BREATH, 500_000, 100_000), dies(150)]);
    // The next cast, at 170, is the first sign of life: a resurrection.
    body.push(casts(170, FILLER, 0.0));
    let r = run_of(&key(body, 200))?;
    let deaths = of_kind(&r, FindingKind::Death);
    assert_eq!(deaths.len(), 1);
    assert_eq!((deaths[0].cost, deaths[0].at_ms), (Cost::from_millis(25_000), 150_000));
    assert_eq!(
        deaths[0].evidence,
        Evidence::Death {
            dead_ms: 20_000,
            penalty_ms: 5000,
            cause: DeathCause::KillingBlow {
                cause: Cause::Spell { spell_id: SOLAR_BREATH },
                source: Some(r.local.hits[0].source.clone().ok_or("source")?),
                amount: 500_000,
                overkill: 100_000,
                avoidable: true,
            },
            last_seconds: vec![
                SpellDamage { cause: Cause::Spell { spell_id: SOLAR_BREATH }, damage: 600_000, hits: 2 },
                SpellDamage { cause: Cause::Spell { spell_id: FILLER }, damage: 40_000, hits: 1 },
            ],
            // Cast at 5 s, so the 120 s cooldown ended at 125 s, before the death.
            defensives_ready: vec![ReadyAbility { spell_id: ASTRAL_SHIFT, ready_by_base_cooldown_at_ms: 125_000 }],
        }
    );
    // The killing blow is the death's cost, not avoidable damage; the hit at 145 s does not kill and counts. The
    // 2 000 healed (3 000 less 1 000 overhealing) over the 5 s of fight alive, 145 s to 150 s, is 400 a second.
    let avoidable = of_kind(&r, FindingKind::AvoidableDamage);
    assert_eq!(avoidable.len(), 1);
    assert_eq!(
        avoidable[0].evidence,
        Evidence::AvoidableDamage { spell_id: SOLAR_BREATH, damage: 100_000, hits: 1, healing_per_s: 400 }
    );
    Ok(())
}

#[test]
fn avoidable_damage_is_priced_in_seconds_of_the_healing_the_player_got() -> R {
    let body = vec![
        hits(20, BELCH_SPORES, 1_000_000, -1),
        // 5 000 000 healed, 1 000 000 of it overhealing: 4 000 000 received.
        heals(20, 5_000_000, 1_000_000),
        hits(21, BELCH_SPORES, 1_500_000, -1),
        hits(22, BELCH_SPORES, 500_000, -1),
        hits(22, FILLER, 99_999_999, -1),
    ];
    let r = run_of(&key(body, 100))?;
    assert_eq!(r.combat, [Span { start_ms: 20_000, end_ms: 22_000 }]);
    let found = of_kind(&r, FindingKind::AvoidableDamage);
    assert_eq!(found.len(), 1);
    // 3 000 000 damage over 4 000 000 healing in 2 s of fighting, 2 000 000 a second: 1.5 s. The biggest hit was at 21 s.
    assert_eq!((found[0].cost, found[0].at_ms), (Cost::from_millis(1500), 21_000));
    assert_eq!(
        found[0].evidence,
        Evidence::AvoidableDamage { spell_id: BELCH_SPORES, damage: 3_000_000, hits: 3, healing_per_s: 2_000_000 }
    );
    Ok(())
}

#[test]
fn a_cast_that_went_through_with_the_interrupt_ready_and_in_range_is_missed() -> R {
    // The fight's hits place the player at (0, 0) every 4 s, at the seconds 1, 5, 9...; a cast of theirs moves them.
    let mut body = fight(1, 120);
    body.extend([
        // 1. Completes 10 yards from the player: missed.
        mob_starts(30, LIGHT_BOLT_VOLLEY),
        casts(31, FILLER, 20.0),
        mob_completes(32, LIGHT_BOLT_VOLLEY, 10.0),
        // 2. Wind Shear lands inside the cast: not missed.
        mob_starts(50, LIGHT_BOLT_VOLLEY),
        casts(51, WIND_SHEAR, 0.0),
        mob_completes(52, LIGHT_BOLT_VOLLEY, 10.0),
        // 3. 50 yards away, out of Wind Shear's 30.
        mob_starts(60, LIGHT_BOLT_VOLLEY),
        mob_completes(62, LIGHT_BOLT_VOLLEY, 50.0),
        // 4. A cast the notes do not ask to interrupt.
        mob_starts(65, 4444),
        mob_completes(66, 4444, 10.0),
        // 5. Wind Shear was cast at 51: on its 12 s cooldown until 63.
        mob_starts(55, LIGHT_BOLT_VOLLEY),
        mob_completes(57, LIGHT_BOLT_VOLLEY, 10.0),
        // 6. Stopped by someone: it did not go through.
        mob_starts(90, LIGHT_BOLT_VOLLEY),
        mob_is_stopped(91, LIGHT_BOLT_VOLLEY),
        // 7. Ready again at 63 s, in range, goes through.
        mob_starts(100, LIGHT_BOLT_VOLLEY),
        casts(101, FILLER, 5.0),
        mob_completes(102, LIGHT_BOLT_VOLLEY, 5.0),
    ]);
    let r = run_of(&key(body, 130))?;
    let outcomes: Vec<_> = r.enemy_casts.iter().map(|c| (c.t_ms, c.end_ms, c.outcome, c.distance_yd)).collect();
    assert_eq!(
        outcomes,
        [
            (30_000, 32_000, CastOutcome::Completed, Some(10)),
            (50_000, 52_000, CastOutcome::Completed, Some(10)),
            (55_000, 57_000, CastOutcome::Completed, Some(10)),
            (60_000, 62_000, CastOutcome::Completed, Some(50)),
            (65_000, 66_000, CastOutcome::Completed, Some(10)),
            (90_000, 91_000, CastOutcome::Interrupted, None),
            (100_000, 102_000, CastOutcome::Completed, Some(0)),
        ]
    );
    let missed = of_kind(&r, FindingKind::MissedInterrupt);
    let seen: Vec<_> = missed.iter().map(|f| (f.at_ms, f.cost)).collect();
    assert_eq!(seen, [(30_000, Cost::from_millis(1500)), (100_000, Cost::from_millis(1500))]);
    let Evidence::MissedInterrupt {
        enemy_spell_id,
        distance_yd,
        interrupt_spell_id,
        ready_by_base_cooldown_since_ms,
        ..
    } = &missed[0].evidence
    else {
        return Err("a missed interrupt".into());
    };
    // Never cast before 30 s: ready one cooldown (12 s) after the log opens.
    assert_eq!(
        (*enemy_spell_id, *distance_yd, *interrupt_spell_id, *ready_by_base_cooldown_since_ms),
        (LIGHT_BOLT_VOLLEY, 10, WIND_SHEAR, 12_000)
    );
    Ok(())
}

#[test]
fn a_cooldown_held_ready_through_a_fight_or_cast_out_of_one_costs_cooldown_seconds() -> R {
    let mut body = fight(5, 500);
    // Cast at 10 s, ready at 190 s, cast again at 450 s: 260 s of fight in between.
    body.extend([casts(10, ASCENDANCE, 0.0), casts(450, ASCENDANCE, 0.0)]);
    // The fight stopped at 500 s: this cast, at 900 s, has none within 10 s.
    body.push(casts(900, FIRE_ELEMENTAL, 0.0));
    let r = run_of(&key(body, 900))?;
    let held = of_kind(&r, FindingKind::HeldCooldown);
    let seen: Vec<_> = held.iter().map(|f| (f.at_ms, f.cost)).collect();
    assert_eq!(seen, [(190_000, Cost::from_millis(260_000)), (900_000, Cost::from_millis(120_000))]);
    assert_eq!(
        held[0].evidence,
        Evidence::HeldCooldown {
            spell_id: ASCENDANCE,
            cooldown_s: 180,
            misuse: CooldownMisuse::HeldWhileReady {
                ready_at_ms: 190_000,
                held_in_combat_ms: 260_000,
                used_at_ms: Some(450_000)
            }
        }
    );
    assert_eq!(
        held[1].evidence,
        Evidence::HeldCooldown {
            spell_id: FIRE_ELEMENTAL,
            cooldown_s: 120,
            misuse: CooldownMisuse::UsedOutOfCombat { used_at_ms: 900_000 }
        }
    );
    Ok(())
}

#[test]
fn a_cooldown_cast_a_few_seconds_before_the_pull_is_not_out_of_combat() -> R {
    let mut body = vec![casts(20, ASCENDANCE, 0.0)];
    body.extend(fight(30, 60));
    let r = run_of(&key(body, 100))?;
    assert_eq!(of_kind(&r, FindingKind::HeldCooldown), []);
    Ok(())
}

#[test]
fn idle_time_is_the_gaps_between_casts_over_four_seconds_inside_a_fight() -> R {
    let mut body = fight(5, 45);
    // Casts every 2 s up to 20 s, a 10 s gap, every 2 s from 30 s, and a 4 s gap that is no gap.
    body.extend((10..=20).step_by(2).map(|s| casts(s, FILLER, 0.0)));
    body.extend((30..=38).step_by(2).map(|s| casts(s, FILLER, 0.0)));
    body.push(casts(42, FILLER, 0.0));
    let r = run_of(&key(body, 60))?;
    let idle = of_kind(&r, FindingKind::IdleInCombat);
    assert_eq!(idle.len(), 1);
    // The 10 s gap holds 6 s beyond the 4 s a cast takes.
    assert_eq!((idle[0].cost, idle[0].at_ms), (Cost::from_millis(6000), 20_000));
    assert_eq!(
        idle[0].evidence,
        Evidence::IdleInCombat {
            fight: Span { start_ms: 5000, end_ms: 45_000 },
            gaps: 1,
            idle_ms: 6000,
            longest: Span { start_ms: 20_000, end_ms: 30_000 }
        }
    );
    Ok(())
}

#[test]
fn a_run_that_starts_mid_key_claims_nothing_about_what_came_before_its_log() -> R {
    // No reset line before the start: the log joins a key already running.
    let mut body = fight(5, 400);
    // Astral Shift is known (cast at 300 s) but its cooldown could still run from before the log at 50 s.
    body.extend([dies(50), casts(60, FILLER, 0.0), casts(300, ASTRAL_SHIFT, 0.0), casts(310, ASCENDANCE, 0.0)]);
    let r = run_of(&log(vec![header(), start(), spec(0, 262)], body, end(400, 2_000_000)))?;
    assert_eq!(r.log_start, LogStart::MidKey { unlogged_ms: Some(1_600_000) });
    let deaths = of_kind(&r, FindingKind::Death);
    let Evidence::Death { defensives_ready, .. } = &deaths[0].evidence else { return Err("a death".into()) };
    assert_eq!(defensives_ready, &[]);
    // Ascendance, cast at 310 s, is judged from 490 s on, which the log does not reach. Fire Elemental, never cast,
    // is not judged at all.
    assert_eq!(of_kind(&r, FindingKind::HeldCooldown), []);
    Ok(())
}

#[test]
fn a_spec_without_tables_still_gets_deaths_and_idle_time() -> R {
    let mut body = fight(5, 45);
    body.extend([casts(10, WIND_SHEAR, 0.0), casts(30, ASCENDANCE, 0.0), dies(40)]);
    body.extend([mob_starts(20, LIGHT_BOLT_VOLLEY), mob_completes(21, LIGHT_BOLT_VOLLEY, 1.0)]);
    let r = run_of(&log(vec![header(), reset(), start(), spec(0, 9999)], body, end(60, 60_000)))?;
    // Dead from 40 s to the end of the log, 20 s, and 5 s of penalty; 16 s of idle time in the 20 s between the casts of 10 s and 30 s. The
    // missed interrupt and the held cooldown need a spec's table.
    let seen: Vec<_> = findings(&r).iter().map(|f| (f.kind(), f.cost)).collect();
    assert_eq!(
        seen,
        [(FindingKind::Death, Cost::from_millis(25_000)), (FindingKind::IdleInCombat, Cost::from_millis(16_000))]
    );
    Ok(())
}

#[test]
fn findings_come_costliest_first_and_the_same_log_gives_the_same_list() -> R {
    let mut body = fight(5, 500);
    body.extend([casts(10, ASCENDANCE, 0.0), casts(450, ASCENDANCE, 0.0), dies(100), casts(130, FILLER, 0.0)]);
    body.extend([hits(200, BELCH_SPORES, 1000, -1), heals(201, 10_000, 0)]);
    let r = run_of(&key(body, 500))?;
    let list = findings(&r);
    assert!(list.windows(2).all(|w| w[0].cost >= w[1].cost), "{list:?}");
    assert!(list.len() >= 3);
    assert_eq!(list, findings(&r));
    Ok(())
}
