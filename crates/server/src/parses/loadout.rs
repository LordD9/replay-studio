//! A player's talents and gear against what players of the same spec ran at the same key level: the loadout
//! `COMBATANT_INFO` gives, held against the most played build and the most worn gear of the parses.gg reference.
use serde::{Deserialize, Serialize};
use wow::{EquippedItem, Loadout, Slot, TalentPick};

use super::client::{Client, Error};
use super::reference::{
    GearSlot, KeystoneLevel, Named, NoData, Reference, ReferenceBuild, ReferenceSummary, TalentBuild, WornItem,
    reference_build,
};
use super::spec::Spec;

/// A slot is one parses.gg players enchant when at least this share of the pieces worn there carry an enchant.
const ENCHANTED_MOST: f64 = 0.5;

/// The player's loadout against a reference. `reference` says where the reference comes from and how thin it is, and
/// every comparison below is only as good as its `sample`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LoadoutDiff {
    pub reference: ReferenceSummary,
    /// `None` when parses.gg publishes no picks for its most played build.
    pub talents: Option<TalentDiff>,
    /// `None` when parses.gg holds talents for this tier but no gear.
    pub gear: Option<GearDiff>,
}

/// The player's talent picks against the most played build, by talent node and entry.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TalentDiff {
    /// The build the player is held against: the most played one, with how many parses ran it. Its share is often
    /// low, since the pool is small and builds vary: it is the most common build, not a recommendation.
    pub reference: TalentBuild,
    /// Picks of the reference build the player does not have, in the reference's order.
    pub missing: Vec<TalentPick>,
    /// Picks the player has that the reference build lacks, in the log's order. A choice node the player filled
    /// with the other entry shows here and in `missing`.
    pub extra: Vec<TalentPick>,
    /// Nodes both picked with the same entry and a different number of points.
    pub rank_differs: Vec<RankDiff>,
    /// Picks the player and the reference build share, with the same points.
    pub shared: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct RankDiff {
    pub node_id: u32,
    pub entry_id: u32,
    pub player_rank: u32,
    pub reference_rank: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GearDiff {
    /// Parses the gear shares are drawn from, which can be fewer than the build's.
    pub sample: u32,
    /// One entry per slot parses.gg lists, in its order.
    pub slots: Vec<SlotDiff>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SlotDiff {
    pub slot: Slot,
    /// The most worn item of the slot, with its share among the pieces worn there.
    pub reference_item: Option<WornItem>,
    /// Share of the parses with something in this slot. Under 1 for a slot some builds leave empty, such as the off
    /// hand of a two-handed weapon.
    pub reference_worn_share: f64,
    /// What the player wears here, None for an empty slot.
    pub player: Option<EquippedItem>,
    /// The share of the player's item among the pieces worn here, when it is one of the most worn the answer
    /// carries. None for another item.
    pub player_item_share: Option<f64>,
    /// The most used enchant of the slot, when the slot is one most parses enchant and the piece carries none.
    pub missing_enchant: Option<Named>,
    pub missing_gems: Option<MissingGems>,
}

/// Gems the slot's pieces carry on average and this one does not. The average rounds to a whole count since a piece
/// has a whole number of sockets.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MissingGems {
    pub count: u32,
    /// The most used gem of the slot.
    pub reference_gem: Option<Named>,
}

/// The player's loadout against the reference's most played build and most worn gear.
pub fn compare(loadout: &Loadout, reference: &ReferenceBuild) -> LoadoutDiff {
    LoadoutDiff {
        reference: reference.summary.clone(),
        talents: reference.talents.first().filter(|b| !b.picks.is_empty()).map(|b| talent_diff(&loadout.talents, b)),
        gear: reference.gear.as_ref().map(|g| GearDiff {
            sample: g.sample,
            slots: g.slots.iter().filter_map(|s| slot_diff(&loadout.items, s)).collect(),
        }),
    }
}

fn talent_diff(player: &[TalentPick], reference: &TalentBuild) -> TalentDiff {
    let same_node = |a: &TalentPick, b: &TalentPick| (a.node_id, a.entry_id) == (b.node_id, b.entry_id);
    let reference_picks: Vec<TalentPick> =
        reference.picks.iter().map(|p| TalentPick { node_id: p.node_id, entry_id: p.entry_id, rank: p.rank }).collect();
    let counterpart = |pick: &TalentPick, others: &[TalentPick]| others.iter().find(|o| same_node(pick, o)).copied();

    let mut rank_differs = Vec::new();
    let mut shared = 0;
    for pick in player {
        match counterpart(pick, &reference_picks) {
            Some(r) if r.rank == pick.rank => shared += 1,
            Some(r) => rank_differs.push(RankDiff {
                node_id: pick.node_id,
                entry_id: pick.entry_id,
                player_rank: pick.rank,
                reference_rank: r.rank,
            }),
            None => {}
        }
    }
    TalentDiff {
        reference: reference.clone(),
        missing: reference_picks.iter().filter(|p| counterpart(p, player).is_none()).copied().collect(),
        extra: player.iter().filter(|p| counterpart(p, &reference_picks).is_none()).copied().collect(),
        rank_differs,
        shared,
    }
}

/// parses.gg's name for each slot. A slot it names otherwise is not compared.
fn slot_named(label: &str) -> Option<Slot> {
    Some(match label {
        "Head" => Slot::Head,
        "Neck" => Slot::Neck,
        "Shoulder" => Slot::Shoulder,
        "Chest" => Slot::Chest,
        "Waist" => Slot::Waist,
        "Legs" => Slot::Legs,
        "Feet" => Slot::Feet,
        "Wrist" => Slot::Wrist,
        "Hands" => Slot::Hands,
        "Finger 1" => Slot::Finger1,
        "Finger 2" => Slot::Finger2,
        "Trinket 1" => Slot::Trinket1,
        "Trinket 2" => Slot::Trinket2,
        "Back" => Slot::Back,
        "Main Hand" => Slot::MainHand,
        "Off Hand" => Slot::OffHand,
        _ => return None,
    })
}

fn slot_diff(items: &[EquippedItem], reference: &GearSlot) -> Option<SlotDiff> {
    let slot = slot_named(&reference.slot)?;
    let player = items.iter().find(|i| i.slot == slot).cloned();
    let player_item_share =
        player.as_ref().and_then(|p| reference.items.iter().find(|i| i.item_id == p.item_id)).map(|i| i.share);
    let enchanted = |p: &EquippedItem| p.enchant.is_some() || p.temp_enchant.is_some();
    let missing_enchant = player
        .as_ref()
        .filter(|p| reference.enchanted >= ENCHANTED_MOST && !enchanted(p))
        .and_then(|_| reference.enchants.iter().chain(&reference.temp_enchants).max_by_key(|e| e.count).cloned());
    let expected_gems = reference.avg_gems.round() as u32;
    let missing_gems = player
        .as_ref()
        .map(|p| expected_gems.saturating_sub(u32::try_from(p.gems.len()).unwrap_or(u32::MAX)))
        .filter(|missing| *missing > 0)
        .map(|count| MissingGems { count, reference_gem: reference.gems.first().cloned() });
    Some(SlotDiff {
        slot,
        reference_item: reference.items.first().cloned(),
        reference_worn_share: reference.worn_share,
        player,
        player_item_share,
        missing_enchant,
        missing_gems,
    })
}

/// Why a stored key has nothing to compare.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NoLoadout {
    /// The log holds no `COMBATANT_INFO` of the player: the game writes one at each boss pull, and a key stored by an
    /// older version of the Studio did not keep it.
    NoCombatantInfo,
    /// The player's spec is missing from the log or is not one parses.gg lists.
    UnknownSpec,
    /// The stored key does not have the shape of a Mythic+ run.
    UnreadableKey,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum LoadoutComparison {
    Compared(Box<LoadoutDiff>),
    /// parses.gg has no reference for the spec at this key level.
    NoData(NoData),
    NoLoadout {
        reason: NoLoadout,
    },
}

/// The part of a stored run (`wow::Run` as JSON) the comparison reads.
#[derive(Deserialize)]
struct StoredRun {
    level: u32,
    players: Vec<StoredPlayer>,
    local: StoredLocal,
}

#[derive(Deserialize)]
struct StoredPlayer {
    local: bool,
    spec_id: Option<u32>,
}

#[derive(Deserialize)]
struct StoredLocal {
    /// Absent from a run stored before the loadout was read.
    #[serde(default)]
    loadout: Option<Loadout>,
}

/// The local player of a stored run (`detail` of a WoW match) against the reference for their spec at the key's
/// level. A reference parses.gg cannot give is an error, since the player has done nothing wrong.
pub async fn compare_loadout(client: &Client, detail: &serde_json::Value) -> Result<LoadoutComparison, Error> {
    let no_loadout = |reason| Ok(LoadoutComparison::NoLoadout { reason });
    let Ok(run) = StoredRun::deserialize(detail) else { return no_loadout(NoLoadout::UnreadableKey) };
    let Some(loadout) = run.local.loadout else { return no_loadout(NoLoadout::NoCombatantInfo) };
    let spec =
        run.players.iter().find(|p| p.local).and_then(|p| p.spec_id).and_then(|id| Spec::find(&id.to_string()).ok());
    let Some(spec) = spec else { return no_loadout(NoLoadout::UnknownSpec) };
    let Ok(level) = KeystoneLevel::new(run.level) else { return no_loadout(NoLoadout::UnreadableKey) };
    Ok(match reference_build(client, spec, level).await? {
        Reference::Found(reference) => LoadoutComparison::Compared(Box::new(compare(&loadout, &reference))),
        Reference::NoData(no_data) => LoadoutComparison::NoData(no_data),
    })
}
