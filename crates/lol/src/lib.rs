//! Parser and analyzer for League of Legends Live Client Data API snapshots (JSONL).

mod analysis;
mod lcu;
mod match_v5;
mod model;
mod parse;

pub use model::{
    ItemTiming, LolEvent, LolHighlight, LolItem, LolKpis, LolMatch, LolPlayer, LolTimelinePoint, Outcome, PhaseDeaths,
    Position, Severity, Team, champion_slug,
};
pub use parse::{ParseError, parse};

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_JSONL: &str = concat!(
        r#"{"matchId":"EUW1_1001","startedAt":"2026-12-24T17:00:00","activePlayer":{"riotId":"Saussette#UWU","riotIdGameName":"Saussette","level":6,"currentGold":450.0},"allPlayers":[{"riotId":"Saussette#UWU","championName":"Kayn","team":"ORDER","position":"JUNGLE","isBot":false,"level":6,"scores":{"kills":2,"deaths":1,"assists":1,"creepScore":72,"wardScore":6.0},"items":[]},{"riotId":"EnemyJgl#EUW","championName":"Lee Sin","team":"CHAOS","position":"JUNGLE","isBot":false,"level":6,"scores":{"kills":1,"deaths":2,"assists":0,"creepScore":64,"wardScore":4.0},"items":[]}],"events":{"Events":[{"EventID":0,"EventName":"GameStart","EventTime":0.0},{"EventID":1,"EventName":"ChampionKill","EventTime":420.0,"KillerName":"EnemyJgl","VictimName":"Saussette","Assisters":[]},{"EventID":2,"EventName":"DragonKill","EventTime":510.0,"KillerName":"Saussette","DragonType":"Fire","Stolen":"False"}]},"gameData":{"gameMode":"CLASSIC","gameTime":600.0,"mapName":"Map11"}}"#,
        "\n",
        r#"{"matchId":"EUW1_1001","startedAt":"2026-12-24T17:00:00","activePlayer":{"riotId":"Saussette#UWU","riotIdGameName":"Saussette","level":15,"currentGold":1200.0},"allPlayers":[{"riotId":"Saussette#UWU","championName":"Kayn","team":"ORDER","position":"JUNGLE","isBot":false,"level":15,"scores":{"kills":8,"deaths":3,"assists":7,"creepScore":180,"wardScore":22.5},"items":[{"itemID":6692,"displayName":"Eclipse","count":1,"price":2900,"slot":0}]},{"riotId":"EnemyJgl#EUW","championName":"Lee Sin","team":"CHAOS","position":"JUNGLE","isBot":false,"level":14,"scores":{"kills":3,"deaths":8,"assists":2,"creepScore":150,"wardScore":15.0},"items":[]}],"events":{"Events":[{"EventID":0,"EventName":"GameStart","EventTime":0.0},{"EventID":1,"EventName":"ChampionKill","EventTime":420.0,"KillerName":"EnemyJgl","VictimName":"Saussette","Assisters":[]},{"EventID":2,"EventName":"DragonKill","EventTime":510.0,"KillerName":"Saussette","DragonType":"Fire","Stolen":"False"},{"EventID":3,"EventName":"BaronKill","EventTime":1440.0,"KillerName":"Saussette","Stolen":"False"},{"EventID":4,"EventName":"ChampionKill","EventTime":1520.0,"KillerName":"EnemyJgl","VictimName":"Saussette","Assisters":[]},{"EventID":5,"EventName":"GameEnd","EventTime":1800.0,"Result":"Win"}]},"gameData":{"gameMode":"CLASSIC","gameTime":1800.0,"mapName":"Map11"}}"#,
        "\n"
    );

    #[test]
    fn parses_complete_match_and_kpis() -> Result<(), ParseError> {
        let m = parse(SAMPLE_JSONL)?;
        assert_eq!(m.match_id, "EUW1_1001");
        assert_eq!(m.outcome, Outcome::Win);
        assert_eq!(m.duration_s, 1800.0);
        assert_eq!(m.game_mode.as_deref(), Some("CLASSIC"));
        assert_eq!(m.map_name.as_deref(), Some("Map11"));
        assert_eq!(m.players.len(), 2);

        assert_eq!(m.kpis.kills, 8);
        assert_eq!(m.kpis.deaths, 3);
        assert_eq!(m.kpis.assists, 7);
        assert_eq!(m.kpis.creep_score, 180);
        assert_eq!(m.kpis.cs_per_min, 6.0);
        assert_eq!(m.kpis.cs_at_10, Some(72));
        assert_eq!(m.kpis.dragons_killed, 1);
        assert_eq!(m.kpis.barons_killed, 1);
        assert_eq!(m.kpis.phase_deaths, PhaseDeaths { early: 1, mid: 0, late: 1 });
        assert_eq!(m.kpis.item_timings.len(), 1);
        assert_eq!(m.kpis.item_timings[0].display_name, "Eclipse");

        assert_eq!(m.highlights.len(), 4);
        assert!(m.highlights[0].is_finding);
        assert_eq!(m.highlights[0].severity, Severity::High);
        Ok(())
    }

    #[test]
    fn incomplete_match_without_game_end() -> Result<(), ParseError> {
        let first_line = SAMPLE_JSONL.lines().next().unwrap_or_default();
        let m = parse(first_line)?;
        assert_eq!(m.outcome, Outcome::Incomplete);
        assert_eq!(m.duration_s, 600.0);
        Ok(())
    }

    #[test]
    fn champion_slug_normalizes_names() {
        assert_eq!(champion_slug("Kayn"), "kayn");
        assert_eq!(champion_slug("Lee Sin"), "lee_sin");
        assert_eq!(champion_slug("Kai'Sa"), "kaisa");
        assert_eq!(champion_slug("Kha'Zix"), "khazix");
    }

    #[test]
    fn rejects_empty_input() {
        assert!(matches!(parse("   \n  "), Err(ParseError::Empty)));
    }

    #[test]
    fn parses_lcu_game_and_timeline() -> Result<(), ParseError> {
        let json = r#"{
            "format": "lol_lcu",
            "puuid": "local-puuid",
            "champions": { "141": "Kayn", "64": "Lee Sin" },
            "game": {
                "gameId": 987654321,
                "gameCreation": 1766595600000,
                "gameDuration": 1800,
                "gameMode": "CLASSIC",
                "mapId": 11,
                "participantIdentities": [
                    { "participantId": 1, "player": { "puuid": "local-puuid", "gameName": "Saussette", "tagLine": "UWU" } },
                    { "participantId": 2, "player": { "puuid": "enemy-puuid", "gameName": "Rival", "tagLine": "EUW" } }
                ],
                "participants": [
                    {
                        "participantId": 1,
                        "teamId": 100,
                        "championId": 141,
                        "timeline": { "lane": "JUNGLE", "role": "NONE" },
                        "stats": {
                            "win": true, "kills": 7, "deaths": 3, "assists": 9,
                            "totalMinionsKilled": 20, "neutralMinionsKilled": 160,
                            "visionScore": 28, "champLevel": 16, "item0": 6692
                        }
                    },
                    {
                        "participantId": 2,
                        "teamId": 200,
                        "championId": 64,
                        "timeline": { "lane": "JUNGLE", "role": "NONE" },
                        "stats": {
                            "win": false, "kills": 3, "deaths": 7, "assists": 4,
                            "totalMinionsKilled": 15, "neutralMinionsKilled": 135,
                            "visionScore": 18, "champLevel": 14
                        }
                    }
                ]
            },
            "timeline": {
                "frames": [
                    {
                        "timestamp": 600000,
                        "participantFrames": { "1": { "level": 6, "currentGold": 900, "minionsKilled": 8, "jungleMinionsKilled": 56 } },
                        "events": [
                            { "type": "CHAMPION_KILL", "timestamp": 420000, "killerId": 2, "victimId": 1, "assistingParticipantIds": [] },
                            { "type": "ELITE_MONSTER_KILL", "timestamp": 510000, "killerId": 1, "monsterType": "DRAGON", "monsterSubType": "FIRE_DRAGON" }
                        ]
                    },
                    {
                        "timestamp": 1500000,
                        "participantFrames": { "1": { "level": 14, "currentGold": 1500, "minionsKilled": 18, "jungleMinionsKilled": 130 } },
                        "events": [
                            { "type": "ELITE_MONSTER_KILL", "timestamp": 1440000, "killerId": 1, "monsterType": "BARON_NASHOR" }
                        ]
                    }
                ]
            }
        }"#;
        let m = parse(json)?;
        assert_eq!(m.match_id, "LCU_987654321");
        assert_eq!(m.outcome, Outcome::Win);
        assert_eq!(m.map_name.as_deref(), Some("Map11"));
        assert_eq!(m.players[0].champion_slug, "kayn");
        assert_eq!(m.players[0].position, Position::Jungle);
        assert_eq!(m.kpis.cs_at_10, Some(64));
        assert_eq!(m.kpis.cs_per_min, 6.0);
        assert_eq!(m.kpis.dragons_killed, 1);
        assert_eq!(m.kpis.barons_killed, 1);
        assert_eq!(m.kpis.phase_deaths, PhaseDeaths { early: 1, mid: 0, late: 0 });
        assert_eq!(m.highlights.len(), 3);
        Ok(())
    }

    #[test]
    fn parses_riot_match_v5_and_timeline() -> Result<(), ParseError> {
        let sample = r#"{
            "format": "riot_match_v5",
            "puuid": "puuid-local",
            "match": {
                "metadata": { "matchId": "EUW1_9999" },
                "info": {
                    "gameCreation": 1735059600000,
                    "gameDuration": 1800,
                    "gameMode": "CLASSIC",
                    "mapId": 11,
                    "participants": [
                        {
                            "participantId": 1,
                            "puuid": "puuid-local",
                            "riotIdGameName": "Saussette",
                            "riotIdTagline": "UWU",
                            "championName": "Kayn",
                            "teamId": 100,
                            "teamPosition": "JUNGLE",
                            "champLevel": 15,
                            "kills": 8,
                            "deaths": 2,
                            "assists": 6,
                            "totalMinionsKilled": 40,
                            "neutralMinionsKilled": 140,
                            "visionScore": 24,
                            "item0": 6692,
                            "item1": 0,
                            "win": true
                        },
                        {
                            "participantId": 6,
                            "puuid": "puuid-enemy",
                            "riotIdGameName": "EnemyJgl",
                            "riotIdTagline": "EUW",
                            "championName": "Lee Sin",
                            "teamId": 200,
                            "teamPosition": "JUNGLE",
                            "champLevel": 14,
                            "kills": 2,
                            "deaths": 8,
                            "assists": 1,
                            "totalMinionsKilled": 30,
                            "neutralMinionsKilled": 120,
                            "visionScore": 16,
                            "item0": 6691,
                            "win": false
                        }
                    ]
                }
            },
            "timeline": {
                "info": {
                    "frames": [
                        {
                            "timestamp": 420000,
                            "participantFrames": {
                                "1": { "level": 6, "currentGold": 500, "minionsKilled": 10, "jungleMinionsKilled": 40 }
                            },
                            "events": [
                                { "type": "CHAMPION_KILL", "timestamp": 420000, "killerId": 6, "victimId": 1, "assistingParticipantIds": [] }
                            ]
                        },
                        {
                            "timestamp": 600000,
                            "participantFrames": {
                                "1": { "level": 8, "currentGold": 800, "minionsKilled": 12, "jungleMinionsKilled": 60 }
                            },
                            "events": [
                                { "type": "ELITE_MONSTER_KILL", "timestamp": 510000, "killerId": 1, "monsterType": "DRAGON", "monsterSubType": "FIRE_DRAGON" }
                            ]
                        },
                        {
                            "timestamp": 1440000,
                            "participantFrames": {
                                "1": { "level": 14, "currentGold": 1500, "minionsKilled": 30, "jungleMinionsKilled": 115 }
                            },
                            "events": [
                                { "type": "ELITE_MONSTER_KILL", "timestamp": 1440000, "killerId": 1, "monsterType": "BARON_NASHOR" }
                            ]
                        }
                    ]
                }
            }
        }"#;

        let m = parse(sample)?;
        assert_eq!(m.match_id, "EUW1_9999");
        assert_eq!(m.started_at.as_deref(), Some("2024-12-24T17:00:00"));
        assert_eq!(m.game_mode.as_deref(), Some("CLASSIC"));
        assert_eq!(m.map_name.as_deref(), Some("Map11"));
        assert_eq!(m.outcome, Outcome::Win);
        assert_eq!(m.players.len(), 2);
        assert_eq!(m.players[0].riot_id, "Saussette#UWU");
        assert_eq!(m.players[0].items.len(), 1);
        assert_eq!(m.players[0].items[0].item_id, 6692);
        assert_eq!(m.kpis.cs_at_10, Some(72));
        assert_eq!(m.kpis.cs_per_min, 6.0);
        assert_eq!(m.kpis.dragons_killed, 1);
        assert_eq!(m.kpis.barons_killed, 1);
        assert_eq!(m.kpis.phase_deaths, PhaseDeaths { early: 1, mid: 0, late: 0 });
        assert!(m.events.iter().any(|e| e.event_name == "ChampionKill"));
        assert!(
            m.events.iter().any(|e| e.event_name == "DragonKill" && e.dragon_type.as_deref() == Some("FIRE_DRAGON"))
        );
        assert!(m.events.iter().any(|e| e.event_name == "BaronKill"));
        assert_eq!(m.highlights.len(), 3);
        assert!(m.highlights[0].is_finding);
        assert_eq!(m.highlights[0].severity, Severity::High);
        Ok(())
    }
}
