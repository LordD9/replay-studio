//! Two real keys of one evening, the same local player: a +10 The Blinding Vale (the log opens mid-key), then a +9 Den
//! of Nalorakk logged from its start. The first run's priorities are checked against the second. Issue: #161.

mod common;

use std::sync::OnceLock;

use wow::*;

type R<T = ()> = Result<T, Box<dyn std::error::Error>>;

const MID_KEY: LogStart = LogStart::MidKey { unlogged_ms: Some(1_313_849) };

fn load(gz: &[u8]) -> R<Run> {
    let mut runs = parse(&common::gunzip(gz)?)?;
    assert_eq!(runs.len(), 1);
    Ok(runs.remove(0))
}

fn runs() -> R<&'static (Run, Run)> {
    static RUNS: OnceLock<Result<(Run, Run), String>> = OnceLock::new();
    RUNS.get_or_init(|| {
        let both = || -> R<(Run, Run)> {
            Ok((
                load(include_bytes!("fixtures/the-blinding-vale-10.txt.gz"))?,
                load(include_bytes!("fixtures/den-of-nalorakk-9.txt.gz"))?,
            ))
        };
        both().map_err(|e| e.to_string())
    })
    .as_ref()
    .map_err(|e| e.clone().into())
}

fn idle() -> FindingKey {
    FindingKey::IdleInCombat
}

fn earlier(key: FindingKey, cost_ms: u32, occurrences: u32, log_start: LogStart) -> Priority {
    Priority { key, at_s: 0.0, total: Total { cost: Cost::from_millis(cost_ms), occurrences }, log_start }
}

#[test]
fn a_stored_run_reads_back_with_the_same_findings() -> R {
    let (vale, nalorakk) = runs()?;
    for run in [vale, nalorakk] {
        let back: Run = serde_json::from_value(serde_json::to_value(run)?)?;
        assert_eq!(back.dungeon, run.dungeon);
        assert_eq!((back.level, &back.log_start, &back.ended), (run.level, &run.log_start, &run.ended));
        assert_eq!(findings(&back), findings(run));
    }
    Ok(())
}

#[test]
fn the_first_runs_findings_group_by_key() -> R {
    let (vale, _) = runs()?;
    let found = findings(vale);
    let death = FindingKey::Death { cause: Some(Cause::Spell { spell_id: 1_242_138 }) };
    assert_eq!(
        found.iter().map(Finding::key).collect::<Vec<_>>(),
        [
            death.clone(),
            idle(),
            idle(),
            idle(),
            idle(),
            FindingKey::MissedInterrupt { enemy_spell_id: 1_239_821 },
            FindingKey::MissedInterrupt { enemy_spell_id: 1_301_834 },
        ]
    );
    assert_eq!(total(&found, &death), Some(Total { cost: Cost::from_millis(24_229), occurrences: 1 }));
    assert_eq!(total(&found, &idle()), Some(Total { cost: Cost::from_millis(22_378), occurrences: 18 }));
    assert_eq!(total(&found, &FindingKey::HeldCooldown { spell_id: 1 }), None);
    let first = Priority::of(vale, &found, &found[1]).ok_or("not a finding of the run")?;
    assert_eq!(
        first,
        Priority {
            key: idle(),
            at_s: 916.304,
            total: Total { cost: Cost::from_millis(22_378), occurrences: 18 },
            log_start: MID_KEY,
        }
    );
    Ok(())
}

#[test]
fn the_second_run_answers_the_first_runs_priorities() -> R {
    let (vale, nalorakk) = runs()?;
    let (before, now) = (findings(vale), findings(nalorakk));
    let verdicts: Vec<Followed> = [0, 1, 5]
        .iter()
        .map(|i| Priority::of(vale, &before, &before[*i]).map(|p| follow(&p, nalorakk, &now)).ok_or("no priority"))
        .collect::<Result<_, _>>()?;
    assert_eq!(
        verdicts,
        [
            // Died of Lightfall (The Blinding Vale's) there: this dungeon cannot hold it, so nothing is shown.
            Followed { verdict: Verdict::Unknown { why: UnknownWhy::OtherDungeon }, now: None },
            // 22.4 s over 18 gaps against 19.5 s over 19: down 13 %, not by a third.
            Followed { verdict: Verdict::Same, now: Some(Total { cost: Cost::from_millis(19_513), occurrences: 19 }) },
            Followed { verdict: Verdict::Unknown { why: UnknownWhy::OtherDungeon }, now: None },
        ]
    );
    Ok(())
}

#[test]
fn a_key_that_could_recur_and_is_absent_is_fixed_on_a_log_from_the_start() -> R {
    let (vale, nalorakk) = runs()?;
    let slam = FindingKey::AvoidableDamage { spell_id: 1_234_021 };
    let p = earlier(slam, 8000, 4, MID_KEY);
    assert_eq!(follow(&p, nalorakk, &findings(nalorakk)), Followed { verdict: Verdict::Fixed, now: None });
    let elsewhere = Verdict::Unknown { why: UnknownWhy::OtherDungeon };
    assert_eq!(follow(&p, vale, &findings(vale)).verdict, elsewhere);
    Ok(())
}

#[test]
fn an_absent_key_in_a_mid_key_log_is_not_fixed() -> R {
    let (vale, _) = runs()?;
    let p = earlier(FindingKey::AvoidableDamage { spell_id: 1_263_636 }, 8000, 4, LogStart::KeyStart);
    assert_eq!(follow(&p, vale, &findings(vale)).verdict, Verdict::Unknown { why: UnknownWhy::LogStartsMidKey });
    Ok(())
}

#[test]
fn better_and_worse_follow_the_cost_of_the_key() -> R {
    let (vale, nalorakk) = runs()?;
    let (now, in_vale) = (findings(nalorakk), findings(vale));
    // 19 513 ms now.
    assert_eq!(follow(&earlier(idle(), 29_270, 19, LogStart::KeyStart), nalorakk, &now).verdict, Verdict::Better);
    assert_eq!(follow(&earlier(idle(), 29_269, 19, LogStart::KeyStart), nalorakk, &now).verdict, Verdict::Same);
    assert_eq!(follow(&earlier(idle(), 14_634, 19, LogStart::KeyStart), nalorakk, &now).verdict, Verdict::Worse);
    assert_eq!(follow(&earlier(idle(), 14_635, 19, LogStart::KeyStart), nalorakk, &now).verdict, Verdict::Same);
    assert_eq!(follow(&earlier(idle(), 19_000, 20, LogStart::KeyStart), nalorakk, &now).verdict, Verdict::Better);

    let mid_key = |why| Verdict::Unknown { why };
    // An improvement seen in a log that opens mid-key, and a loss against one that did, are not shown.
    assert_eq!(
        follow(&earlier(idle(), 90_000, 40, LogStart::KeyStart), vale, &in_vale).verdict,
        mid_key(UnknownWhy::LogStartsMidKey)
    );
    assert_eq!(
        follow(&earlier(idle(), 5000, 3, MID_KEY), nalorakk, &now).verdict,
        mid_key(UnknownWhy::EarlierLogStartedMidKey)
    );
    Ok(())
}

#[test]
fn a_cooldown_of_another_spec_is_not_fixed() -> R {
    let (_, nalorakk) = runs()?;
    let p = earlier(FindingKey::HeldCooldown { spell_id: 1 }, 8000, 1, LogStart::KeyStart);
    assert_eq!(follow(&p, nalorakk, &findings(nalorakk)).verdict, Verdict::Unknown { why: UnknownWhy::OtherSpec });
    Ok(())
}
