use std::collections::BTreeMap;

use serde::Serialize;

use super::wire::BracketRow;

/// The key levels a tier covers. A `b` tier is a band named by its lowest level and runs up to the next band's floor
/// in the same season; a `k` tier is one exact level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Levels {
    pub from: u32,
    /// `None` for the highest band, which has no ceiling.
    pub to: Option<u32>,
}

impl Levels {
    fn distance(&self, level: u32) -> u32 {
        if level < self.from { self.from - level } else { self.to.map_or(0, |to| level.saturating_sub(to)) }
    }
}

/// The tier of one season that a reference build is read from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Bracket {
    /// The tier key parses.gg takes in its paths, `b10` or `k12`.
    pub tier: String,
    /// The season, `12.1`.
    pub partition: String,
    pub levels: Levels,
    /// Whether the key level asked for falls inside `levels`. When it does not, the bracket is the nearest one.
    pub contains_level: bool,
    /// Parses the tier holds for the spec, over every dungeon.
    pub parses: u32,
}

/// Seasons are `major.minor` numbers: `12.1` is later than `12.0`, and `1.60` is not later than `12.0`.
fn season(partition: &str) -> (u32, u32) {
    partition
        .split_once('.')
        .and_then(|(major, minor)| Some((major.parse().ok()?, minor.parse().ok()?)))
        .unwrap_or((0, 0))
}

/// The bracket of the spec to read for `level`: the newest season with Mythic+ parses for the spec, and in it the tier
/// whose levels hold `level`, else the nearest. `rows` are the Mythic+ rows of every spec, since a band ends where the
/// next band of the season starts, whichever spec that band was seen for.
pub fn choose(rows: &[BracketRow], spec_id: u32, level: u32) -> Option<Bracket> {
    let mut floors: BTreeMap<&str, Vec<u32>> = BTreeMap::new();
    for row in rows {
        if let Some(floor) = row.keystone_band {
            floors.entry(row.partition.as_str()).or_default().push(floor);
        }
    }
    let mut tiers: BTreeMap<(&str, &str), (Levels, u32)> = BTreeMap::new();
    for row in rows.iter().filter(|r| r.spec_id == spec_id) {
        let levels = match (row.keystone_level, row.keystone_band) {
            (Some(exact), _) => Levels { from: exact, to: Some(exact) },
            (None, Some(floor)) => {
                let next =
                    floors.get(row.partition.as_str()).and_then(|f| f.iter().copied().filter(|n| *n > floor).min());
                Levels { from: floor, to: next.map(|n| n - 1) }
            }
            (None, None) => continue,
        };
        tiers.entry((row.partition.as_str(), row.tier.as_str())).or_insert((levels, 0)).1 += row.parses;
    }
    let ((partition, tier), (levels, parses)) =
        tiers.into_iter().min_by_key(|((partition, tier), (levels, parses))| {
            (std::cmp::Reverse(season(partition)), levels.distance(level), std::cmp::Reverse(*parses), *tier)
        })?;
    Some(Bracket {
        tier: tier.to_owned(),
        partition: partition.to_owned(),
        levels,
        contains_level: levels.distance(level) == 0,
        parses,
    })
}
