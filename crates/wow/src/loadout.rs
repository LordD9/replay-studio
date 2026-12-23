use serde::{Deserialize, Serialize};

use crate::fields::Fields;

/// What a player had on at a boss pull, from the talent list and the equipment list of `COMBATANT_INFO`
/// (warcraft.wiki.gg, `COMBAT_LOG_EVENT`). The line carries the loadout of every player of the group, so each
/// member has one; the run keeps the local player's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Loadout {
    /// Every talent node picked, in the log's order.
    pub talents: Vec<TalentPick>,
    /// The gear worn, one entry per filled slot, in slot order.
    pub items: Vec<EquippedItem>,
}

/// One talent node picked: `(node, entry, rank)` in the log. A choice node has several entries and `entry_id` says
/// which one was taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TalentPick {
    pub node_id: u32,
    pub entry_id: u32,
    pub rank: u32,
}

/// The equipment slots that carry an item level, in the order of the log's equipment list. The shirt and the tabard
/// (indexes 3 and 17) are cosmetic and not read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Slot {
    Head,
    Neck,
    Shoulder,
    Chest,
    Waist,
    Legs,
    Feet,
    Wrist,
    Hands,
    Finger1,
    Finger2,
    Trinket1,
    Trinket2,
    Back,
    MainHand,
    OffHand,
}

impl Slot {
    fn at(index: usize) -> Option<Self> {
        Some(match index {
            0 => Slot::Head,
            1 => Slot::Neck,
            2 => Slot::Shoulder,
            4 => Slot::Chest,
            5 => Slot::Waist,
            6 => Slot::Legs,
            7 => Slot::Feet,
            8 => Slot::Wrist,
            9 => Slot::Hands,
            10 => Slot::Finger1,
            11 => Slot::Finger2,
            12 => Slot::Trinket1,
            13 => Slot::Trinket2,
            14 => Slot::Back,
            15 => Slot::MainHand,
            16 => Slot::OffHand,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EquippedItem {
    pub slot: Slot,
    pub item_id: u32,
    pub item_level: u32,
    /// The enchant that stays on the item (`ItemEnchantment` id). None for an item with none.
    pub enchant: Option<u32>,
    /// A temporary enchant: a weapon oil or a shaman imbue such as Flametongue.
    pub temp_enchant: Option<u32>,
    pub gems: Vec<Gem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gem {
    pub item_id: u32,
    pub item_level: u32,
}

fn num<T: std::str::FromStr>(s: &str) -> Option<T> {
    s.trim().parse().ok()
}

/// The inside of `open` ... `close`, which must wrap the whole text.
fn inside(text: &str, open: char, close: char) -> Option<&str> {
    text.trim().strip_prefix(open)?.strip_suffix(close)
}

/// The numbers of a `(a,b,c)` tuple. `()` is empty.
fn numbers(tuple: &str) -> Option<Vec<u32>> {
    let inner = inside(tuple, '(', ')')?;
    if inner.is_empty() { Some(Vec::new()) } else { inner.split(',').map(num).collect() }
}

/// An enchant id; the log writes 0 for none.
fn id(n: u32) -> Option<u32> {
    (n != 0).then_some(n)
}

impl Loadout {
    /// `talents` is the `[(node,entry,rank),...]` field and `items` the `[(item,ilvl,(enchants),(bonus),(gems)),...]`
    /// field. None when either does not have that shape.
    pub(crate) fn parse(talents: &str, items: &str) -> Option<Self> {
        let talents = Fields::new(inside(talents, '[', ']')?)
            .filter(|t| !t.is_empty())
            .map(|t| match numbers(t)?[..] {
                [node_id, entry_id, rank] => Some(TalentPick { node_id, entry_id, rank }),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?;
        let mut worn = Vec::new();
        for (index, item) in Fields::new(inside(items, '[', ']')?).filter(|i| !i.is_empty()).enumerate() {
            let parts: Vec<&str> = Fields::new(inside(item, '(', ')')?).collect();
            let [item_id, item_level, enchants, _bonus, gems] = parts[..] else { return None };
            let (item_id, item_level): (u32, u32) = (num(item_id)?, num(item_level)?);
            let Some(slot) = Slot::at(index).filter(|_| item_id != 0) else { continue };
            let enchants = numbers(enchants)?;
            let gems = numbers(gems)?;
            if gems.len() % 2 != 0 {
                return None;
            }
            worn.push(EquippedItem {
                slot,
                item_id,
                item_level,
                enchant: enchants.first().copied().and_then(id),
                temp_enchant: enchants.get(1).copied().and_then(id),
                gems: gems
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .filter(|[item_id, _]| *item_id != 0)
                    .map(|&[item_id, item_level]| Gem { item_id, item_level })
                    .collect(),
            });
        }
        Some(Loadout { talents: talents.into_iter().filter(|t| t.rank > 0).collect(), items: worn })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_talents_and_items_of_the_line_layout() {
        let talents = "[(80978,101844,1),(103617,127894,2),(1,2,0)]";
        let empty = "(0,0,(),(),()),";
        let items = format!(
            "[(251220,292,(),(12833,13439),()),(268291,298,(8017,0,0),(6652),(240892,295,240983,290)),{empty}\
             (3427,1,(),(),()),(251123,292,(0,5400,0),(1),()),{}(168100,2,(),(),())]",
            empty.repeat(12)
        );
        let loadout = Loadout::parse(talents, &items).expect("a loadout");
        assert_eq!(
            loadout.talents,
            [
                TalentPick { node_id: 80978, entry_id: 101844, rank: 1 },
                TalentPick { node_id: 103617, entry_id: 127894, rank: 2 }
            ]
        );
        assert_eq!(
            loadout.items,
            [
                EquippedItem {
                    slot: Slot::Head,
                    item_id: 251220,
                    item_level: 292,
                    enchant: None,
                    temp_enchant: None,
                    gems: vec![]
                },
                EquippedItem {
                    slot: Slot::Neck,
                    item_id: 268291,
                    item_level: 298,
                    enchant: Some(8017),
                    temp_enchant: None,
                    gems: vec![Gem { item_id: 240892, item_level: 295 }, Gem { item_id: 240983, item_level: 290 },],
                },
                EquippedItem {
                    slot: Slot::Chest,
                    item_id: 251123,
                    item_level: 292,
                    enchant: None,
                    temp_enchant: Some(5400),
                    gems: vec![],
                },
            ],
            "the empty slot, the shirt (index 3) and the tabard (17) are left out"
        );
    }

    #[test]
    fn a_list_of_another_shape_is_not_a_loadout() {
        assert_eq!(Loadout::parse("(1,2,3)", "[]"), None);
        assert_eq!(Loadout::parse("[(1,2)]", "[]"), None);
        assert_eq!(Loadout::parse("[]", "[(1,2,3)]"), None);
        assert_eq!(Loadout::parse("[]", "[(1,2,(),(),(5))]"), None, "a gem comes with its item level");
        assert_eq!(Loadout::parse("[]", "[]"), Some(Loadout { talents: vec![], items: vec![] }));
    }
}
