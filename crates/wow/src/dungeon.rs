use serde::{Deserialize, Deserializer, Serialize};

/// First build whose Mythic+ timers `KNOWN` holds.
const TIMER_BUILD: Build = Build { major: 12, minor: 1, patch: 7 };

/// Timers moved by up to a minute between 12.1.0 and 12.1.7 (The Blinding Vale 31:00 to 30:00). A run from an older
/// build is judged only when it finished further than this from the 12.1.7 timer.
const TIMER_DRIFT_MS: u32 = 60_000;

struct Known {
    challenge_mode_id: u32,
    map_id: u32,
    /// `MatchSummary::map`: English name in lowercase with `_`, as in `studio`'s `DUNGEONS`.
    slug: &'static str,
    /// The +1 timer in seconds.
    timer_s: u32,
}

/// The 8 dungeons of Season 2. Ids, map ids and timers come from wago.tools' `MapChallengeMode` table, build
/// 12.1.7.71586: `ID`, `MapID` and `CriteriaCount_0` (the +2 and +3 timers are `CriteriaCount_1` and `_2`, 80 % and
/// 60 % of it).
const KNOWN: [Known; 8] = [
    Known { challenge_mode_id: 249, map_id: 1762, slug: "kings_rest", timer_s: 1980 },
    Known { challenge_mode_id: 250, map_id: 1877, slug: "temple_of_sethraliss", timer_s: 1920 },
    Known { challenge_mode_id: 399, map_id: 2521, slug: "ruby_life_pools", timer_s: 1680 },
    Known { challenge_mode_id: 584, map_id: 2859, slug: "the_blinding_vale", timer_s: 1800 },
    Known { challenge_mode_id: 585, map_id: 2923, slug: "voidscar_arena", timer_s: 1800 },
    Known { challenge_mode_id: 586, map_id: 2825, slug: "den_of_nalorakk", timer_s: 1920 },
    Known { challenge_mode_id: 587, map_id: 2813, slug: "murder_row", timer_s: 2040 },
    Known { challenge_mode_id: 588, map_id: 2993, slug: "altar_of_fangs", timer_s: 1800 },
];

/// The game build that wrote the log, `12.1.0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Build {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl Build {
    pub(crate) fn parse(s: &str) -> Option<Self> {
        let mut p = s.split('.').map(|n| n.parse().ok());
        Some(Build { major: p.next()??, minor: p.next()??, patch: p.next()?? })
    }
}

impl serde::Serialize for Build {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(&format_args!("{}.{}.{}", self.major, self.minor, self.patch))
    }
}

impl<'de> Deserialize<'de> for Build {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let text = String::deserialize(d)?;
        Build::parse(&text).ok_or_else(|| serde::de::Error::custom(format!("{text:?} is not a build, `12.1.0`")))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Dungeon {
    pub challenge_mode_id: u32,
    pub map_id: u32,
    /// None for a dungeon outside Season 2.
    pub slug: Option<&'static str>,
}

/// What a stored `Dungeon` is read from: the slug is looked up again, so it stays a `&'static str`.
#[derive(Deserialize)]
struct DungeonIds {
    challenge_mode_id: u32,
    map_id: u32,
}

impl<'de> Deserialize<'de> for Dungeon {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let ids = DungeonIds::deserialize(d)?;
        Ok(Dungeon::new(ids.challenge_mode_id, ids.map_id))
    }
}

impl Dungeon {
    pub(crate) fn new(challenge_mode_id: u32, map_id: u32) -> Self {
        let slug =
            KNOWN.iter().find(|k| k.challenge_mode_id == challenge_mode_id && k.map_id == map_id).map(|k| k.slug);
        Dungeon { challenge_mode_id, map_id, slug }
    }

    /// Whether a key that took `total_ms` (death penalties included) beat the timer. None when the dungeon or the
    /// build's timer is unknown.
    pub(crate) fn in_time(&self, total_ms: u32, build: Build) -> Option<bool> {
        let known = KNOWN.iter().find(|k| k.challenge_mode_id == self.challenge_mode_id && k.map_id == self.map_id)?;
        let timer = known.timer_s * 1000;
        if build >= TIMER_BUILD {
            Some(total_ms <= timer)
        } else if total_ms <= timer.saturating_sub(TIMER_DRIFT_MS) {
            Some(true)
        } else if total_ms > timer + TIMER_DRIFT_MS {
            Some(false)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bv() -> Dungeon {
        Dungeon::new(584, 2859)
    }

    #[test]
    fn names_the_season_dungeons_by_id() {
        assert_eq!(bv().slug, Some("the_blinding_vale"));
        assert_eq!(Dungeon::new(586, 2825).slug, Some("den_of_nalorakk"));
        assert_eq!(Dungeon::new(584, 1).slug, None);
        assert_eq!(Dungeon::new(1, 1).slug, None);
    }

    #[test]
    fn the_timer_is_exact_from_12_1_7_and_a_band_before() {
        let new = Build::parse("12.1.7").unwrap();
        let old = Build::parse("12.1.0").unwrap();
        assert_eq!(bv().in_time(1_800_000, new), Some(true));
        assert_eq!(bv().in_time(1_800_001, new), Some(false));
        assert_eq!(bv().in_time(1_740_000, old), Some(true));
        assert_eq!(bv().in_time(1_790_000, old), None);
        assert_eq!(bv().in_time(1_830_000, old), None);
        assert_eq!(bv().in_time(2_551_340, old), Some(false));
        assert_eq!(Dungeon::new(1, 1).in_time(1, new), None);
    }
}
