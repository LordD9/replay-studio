use serde::Serialize;

use super::bracket::{Bracket, choose};
use super::client::{COHORT, Client, Error};
use super::spec::Spec;
use super::wire::{GearResponse, NamedRow, PickRow, SlotRow, TalentsResponse};

/// Below this many parses, a build is what a few players ran, not the meta, and the answer says `thin`.
pub const THIN_SAMPLE: u32 = 20;

/// How many of the most played builds an answer carries.
const MAX_BUILDS: usize = 3;
/// How many of the most worn items, enchants and gems an answer carries per slot.
const MAX_ITEMS: usize = 3;
const MAX_ENCHANTS: usize = 2;
const MAX_GEMS: usize = 3;

/// Highest key level the Studio accepts. A keystone goes up by one a level, and no season reaches this.
const MAX_KEYSTONE_LEVEL: u32 = 99;

/// A Mythic+ key level, from 2 up: a level 1 key does not exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct KeystoneLevel(u32);

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("keystone_level must be between 2 and {MAX_KEYSTONE_LEVEL}, got {0}")]
pub struct KeystoneLevelError(u32);

impl KeystoneLevel {
    pub fn new(level: u32) -> Result<Self, KeystoneLevelError> {
        if (2..=MAX_KEYSTONE_LEVEL).contains(&level) { Ok(Self(level)) } else { Err(KeystoneLevelError(level)) }
    }

    pub fn get(self) -> u32 {
        self.0
    }
}

/// What parses.gg holds for one spec at a key level. The coach reads it as JSON. A later comparison with the player's
/// loadout reads `talents[..].picks`, which JSON leaves out: talent nodes have no names here.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Reference {
    Found(Box<ReferenceBuild>),
    NoData(NoData),
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ReferenceBuild {
    #[serde(flatten)]
    pub summary: ReferenceSummary,
    /// The most played builds, the most played first.
    pub talents: Vec<TalentBuild>,
    /// `None` when parses.gg holds talents for this tier but no gear.
    pub gear: Option<Gear>,
}

/// Where a reference comes from and how much stands behind it. A comparison with a player carries it whole.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ReferenceSummary {
    pub source: &'static str,
    pub spec: Spec,
    /// The key level asked for.
    pub keystone_level: KeystoneLevel,
    pub bracket: Bracket,
    /// Which parses of the bracket the shares are drawn from, parses.gg's `cohort` parameter: `all` is everyone.
    pub cohort: &'static str,
    /// Player parses the shares below are drawn from: one player in one run counts once.
    pub sample: u32,
    /// `sample` is under `THIN_SAMPLE`. A thin build is what a few players ran and is not the meta.
    pub thin: bool,
    /// Different talent builds in the sample.
    pub distinct_builds: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TalentBuild {
    /// The in-game import string.
    pub export_code: String,
    /// Parses that ran exactly this build.
    pub count: u32,
    /// `count` over the sample, 0 to 1.
    pub share: f64,
    /// Median damage or healing per second of the parses that ran it.
    pub median_throughput: Option<f64>,
    #[serde(skip)]
    pub picks: Vec<PickRow>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Gear {
    /// Parses the gear shares are drawn from.
    pub sample: u32,
    pub avg_item_level: Option<f64>,
    pub slots: Vec<GearSlot>,
    pub gems: Vec<Named>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GearSlot {
    pub slot: String,
    /// Most worn first.
    pub items: Vec<WornItem>,
    pub enchants: Vec<Named>,
    /// Share of the parses wearing something here whose piece carries an enchant, a temporary one included.
    pub enchanted: f64,
    /// Weapon oils and imbues. Like `picks`, the loadout comparison reads these and the JSON leaves them out.
    #[serde(skip)]
    pub temp_enchants: Vec<Named>,
    /// The gems worn in this slot, most used first.
    #[serde(skip)]
    pub gems: Vec<Named>,
    /// Gems per piece worn here.
    #[serde(skip)]
    pub avg_gems: f64,
    /// Share of the parses with something in this slot: a spec with a two-handed weapon leaves the off hand empty.
    #[serde(skip)]
    pub worn_share: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WornItem {
    pub item_id: u32,
    pub name: String,
    pub count: u32,
    pub share: f64,
    pub avg_item_level: Option<f64>,
}

/// An enchant or a gem with how many parses used it and their share.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Named {
    pub id: u32,
    pub name: String,
    pub count: u32,
    pub share: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NoData {
    pub source: &'static str,
    pub spec: Spec,
    pub keystone_level: KeystoneLevel,
    pub reason: NoDataReason,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NoDataReason {
    /// parses.gg lists no Mythic+ parse of this spec in any season.
    NoMythicPlusParses,
    /// A tier exists for the spec, but parses.gg publishes no talent build for it.
    NoBuildPublished,
}

fn round(value: f64, decimals: i32) -> f64 {
    let scale = 10f64.powi(decimals);
    (value * scale).round() / scale
}

fn share(value: f64) -> f64 {
    round(value, 3)
}

impl TalentBuild {
    fn of(talents: &TalentsResponse) -> Vec<Self> {
        talents
            .builds
            .iter()
            .take(MAX_BUILDS)
            .map(|b| Self {
                export_code: b.export_code.clone(),
                count: b.count,
                share: share(b.prevalence),
                median_throughput: b.median_value.map(|m| round(m, 0)),
                picks: b.picks.clone(),
            })
            .collect()
    }
}

impl Named {
    fn of(row: &NamedRow) -> Self {
        Self { id: row.id, name: row.name.clone(), count: row.count, share: share(row.prevalence) }
    }
}

impl Gear {
    fn of(gear: &GearResponse) -> Self {
        let slot = |s: &SlotRow| GearSlot {
            slot: s.slot.clone(),
            items: s
                .items
                .iter()
                .take(MAX_ITEMS)
                .map(|i| WornItem {
                    item_id: i.item_id,
                    name: i.name.clone(),
                    count: i.count,
                    share: share(i.prevalence),
                    avg_item_level: i.avg_item_level.map(|l| round(l, 1)),
                })
                .collect(),
            enchants: s.enchants.iter().take(MAX_ENCHANTS).map(Named::of).collect(),
            enchanted: share(s.enchanted),
            temp_enchants: s.temp_enchants.iter().take(MAX_ENCHANTS).map(Named::of).collect(),
            gems: s.gems.iter().take(MAX_GEMS).map(Named::of).collect(),
            avg_gems: s.avg_gems,
            worn_share: if gear.sample == 0 { 0.0 } else { share(f64::from(s.worn) / f64::from(gear.sample)) },
        };
        Self {
            sample: gear.sample,
            avg_item_level: gear.avg_item_level.map(|l| round(l, 1)),
            slots: gear.slots.iter().map(slot).collect(),
            gems: gear
                .gems
                .iter()
                .take(MAX_GEMS)
                .map(|g| Named { id: g.id, name: g.name.clone(), count: g.count, share: share(g.share) })
                .collect(),
        }
    }
}

/// The most played talent builds and the gear of `spec` at the Mythic+ bracket nearest `level`, with the sample behind
/// them. A spec parses.gg knows nothing about is `NoData`, not an error.
pub async fn reference_build(client: &Client, spec: &Spec, level: KeystoneLevel) -> Result<Reference, Error> {
    let no_data =
        |reason| Reference::NoData(NoData { source: "parses.gg", spec: *spec, keystone_level: level, reason });
    let rows = client.mythic_plus_rows().await?;
    let Some(bracket) = choose(&rows.0, spec.id, level.get()) else {
        return Ok(no_data(NoDataReason::NoMythicPlusParses));
    };
    let Some(talents) = client.talents(spec.id, &bracket.tier, &bracket.partition).await? else {
        return Ok(no_data(NoDataReason::NoBuildPublished));
    };
    if talents.builds.is_empty() {
        return Ok(no_data(NoDataReason::NoBuildPublished));
    }
    let gear = client.gear(spec.id, &bracket.tier, &bracket.partition).await?.map(|g| Gear::of(&g));
    let sample = gear.as_ref().map_or(talents.sample, |g| g.sample.min(talents.sample));
    Ok(Reference::Found(Box::new(ReferenceBuild {
        summary: ReferenceSummary {
            source: "parses.gg",
            spec: *spec,
            keystone_level: level,
            bracket,
            cohort: COHORT,
            sample,
            thin: sample < THIN_SAMPLE,
            distinct_builds: talents.distinct_builds,
        },
        talents: TalentBuild::of(&talents),
        gear,
    })))
}
