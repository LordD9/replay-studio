#[path = "common/synthetic.rs"]
mod synthetic;

use serde_json::{Value, json};
use server::review::{Dossier, Window};
use store::Store;
use studio::{Game, Language};
use synthetic::match_log;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

fn dossier_of(log: &[u8], id: &str) -> Result<Dossier> {
    let dir = tempfile::tempdir()?;
    let mut store = Store::open(dir.path())?;
    store.ingest_log(Game::Dow4, log)?;
    let found = store.get_match(Game::Dow4, id)?.ok_or("the match was not stored")?;
    Ok(Dossier::of(&found, Language::Fr)?)
}

fn without_notes(dossier: &Dossier) -> Result<Value> {
    let mut json = serde_json::to_value(dossier)?;
    json["knowledge"]["docs"] = json!([]);
    Ok(json)
}

#[test]
fn a_two_minute_match_is_projected_field_by_field() -> Result {
    let dossier = dossier_of(&match_log("M", 120, &[(60, 3)]), "M")?;

    let json = without_notes(&dossier)?;
    assert_eq!(json["language"], "fr");
    assert_eq!(json["game"], "dow4");
    assert_eq!(json["match_id"], "M");
    assert_eq!(json["game_version"], "1.0.8");
    assert_eq!(json["outcome"], "loss");
    assert_eq!(json["mode"], "annihilation");
    assert_eq!(json["duration_s"], 120.0);
    assert_eq!(json["duration"], "2:00");
    assert_eq!(json["recorded"], false);
    assert_eq!(
        json["players"],
        json!([
            { "side": "you", "faction": "necrons", "is_ai": false },
            { "side": "ally", "faction": "space_marines", "is_ai": false },
            { "side": "enemy", "faction": "orks", "is_ai": false },
            { "side": "enemy", "faction": "adeptus_mechanicus", "is_ai": false },
        ])
    );
    assert_eq!(
        json["fights"],
        json!([{
            "index": 1, "start_s": 46.0, "end_s": 72.0, "start": "0:46", "end": "1:12", "severity": "major", "units_lost": 3, "buildings_lost": 0,
            "total_rating": 12.0,
            "lost": [
                { "id": "unit_nec_warrior_gaussflayer_default", "n": 2 },
                { "id": "unit_nec_immortal_default", "n": 1 },
            ],
        }])
    );
    assert_eq!(json["kpis"]["units_produced"], 12);
    assert_eq!(json["kpis"]["units_lost"], 3);
    assert_eq!(json["kpis"]["units_killed"], 31);
    assert_eq!(json["kpis"]["captures"], 1);
    assert_eq!(json["progression"]["kind"], "tiers");
    Ok(())
}

#[test]
fn the_timeline_groups_what_the_player_did_per_half_minute() -> Result {
    let json = without_notes(&dossier_of(&match_log("M", 120, &[(60, 3)]), "M")?)?;

    let timeline = json["timeline"].as_array().ok_or("no timeline")?;
    assert_eq!(timeline.len(), 5);
    assert_eq!(
        timeline[0],
        json!({ "t_s": 0, "t": "0:00", "produced": [
            { "id": "unit_nec_deathmark_default", "n": 1 },
            { "id": "unit_nec_immortal_default", "n": 1 },
        ] })
    );
    assert_eq!(
        timeline[3],
        json!({
            "t_s": 90,
            "t": "1:30",
            "produced": [
                { "id": "unit_nec_immortal_default", "n": 1 },
                { "id": "unit_nec_lord_default", "n": 1 },
                { "id": "unit_nec_warrior_gaussflayer_default", "n": 1 },
            ],
            "finished": [{ "id": "res_nec_gauss", "n": 1 }],
        })
    );
    assert_eq!(
        timeline[4],
        json!({
            "t_s": 120,
            "t": "2:00",
            "produced": [{ "id": "unit_nec_deathmark_default", "n": 1 }],
            "built": [{ "id": "bdg_nec_production1", "n": 1 }],
            "captures": 1,
        })
    );
    assert_eq!(
        json["resources"],
        json!([
            { "t_s": 5, "t": "0:05", "req": 15, "pow": 5, "dom": 0, "waaagh": 0, "cp": 1 },
            { "t_s": 30, "t": "0:30", "req": 90, "pow": 30, "dom": 0, "waaagh": 0, "cp": 1 },
            { "t_s": 60, "t": "1:00", "req": 180, "pow": 60, "dom": 0, "waaagh": 0, "cp": 1 },
            { "t_s": 90, "t": "1:30", "req": 270, "pow": 90, "dom": 0, "waaagh": 0, "cp": 1 },
            { "t_s": 120, "t": "2:00", "req": 360, "pow": 120, "dom": 0, "waaagh": 0, "cp": 1 },
        ])
    );
    Ok(())
}

#[test]
fn the_notes_are_those_of_the_matchup() -> Result {
    let dossier = dossier_of(&match_log("M", 120, &[]), "M")?;

    let files: Vec<&str> = dossier.knowledge.docs.iter().map(|d| d.file).collect();
    assert!(files.contains(&"replay-rubric.md"), "{files:?}");
    assert!(files.contains(&"matchup-necrons-orks.md") || files.contains(&"matchup-orks-necrons.md"), "{files:?}");
    assert!(files.contains(&"team-games.md"), "{files:?}");
    assert_eq!(dossier.knowledge.game_version, "1.0.8");
    Ok(())
}

#[test]
fn the_notes_keep_the_local_players_opponents_only() -> Result {
    let dossier = dossier_of(&match_log("M", 120, &[]), "M")?;

    let files: Vec<&str> = dossier.knowledge.docs.iter().map(|d| d.file).collect();
    assert_eq!(
        files,
        [
            "patches.md",
            "core-mechanics.md",
            "maps.md",
            "replay-rubric.md",
            "necrons.md",
            "necrons-units.md",
            "build-orders-necrons.md",
            "orks.md",
            "orks-units.md",
            "build-orders-orks.md",
            "space-marines.md",
            "space-marines-units.md",
            "build-orders-space-marines.md",
            "adeptus-mechanicus.md",
            "adeptus-mechanicus-units.md",
            "build-orders-adeptus-mechanicus.md",
            "matchup-orks-necrons.md",
            "matchup-necrons-adeptus-mechanicus.md",
            "team-games.md"
        ]
    );
    let builds = dossier.knowledge.docs.iter().find(|d| d.file == "build-orders-space-marines.md");
    let against: Vec<&str> = builds.iter().flat_map(|d| d.text.lines()).filter(|l| l.starts_with("## ")).collect();
    assert_eq!(against, ["## Against Orks", "## Against Adeptus Mechanicus"]);
    Ok(())
}

#[test]
fn a_fifteen_minute_two_v_two_stays_under_60_kb_and_is_deterministic() -> Result {
    let log = match_log("L", 900, &[(300, 3), (600, 6), (840, 2)]);
    let first = dossier_of(&log, "L")?;
    let second = dossier_of(&log, "L")?;

    let bytes = serde_json::to_vec(&without_notes(&first)?)?;
    println!("dossier of a 15 minute 2v2 without the notes: {} bytes", bytes.len());
    assert!(bytes.len() < 60_000, "{} bytes", bytes.len());
    assert_eq!(bytes, serde_json::to_vec(&without_notes(&second)?)?);
    let severities: Vec<Value> =
        without_notes(&first)?["fights"].as_array().ok_or("no fights")?.iter().map(|f| f["severity"].clone()).collect();
    assert_eq!(severities, [json!("major"), json!("critical"), json!("major")]);
    Ok(())
}

#[test]
fn a_banking_window_carries_its_times_as_m_ss_next_to_its_seconds() -> Result {
    let window = Window { start_s: 816.1875, end_s: 852.6875 };

    assert_eq!(
        serde_json::to_value(&window)?,
        json!({ "start_s": 816.1875, "end_s": 852.6875, "start": "13:36", "end": "14:12" })
    );
    Ok(())
}
