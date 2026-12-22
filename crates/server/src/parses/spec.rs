use serde::Serialize;

/// A World of Warcraft specialisation under the id Blizzard gives it, which parses.gg takes as is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Spec {
    pub id: u32,
    pub name: &'static str,
    pub class: &'static str,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum SpecError {
    #[error("no specialisation matches `{0}`: give a spec id or a name such as `Unholy Death Knight`")]
    Unknown(String),
    #[error("`{query}` fits several specialisations, say which: {}", .candidates.join(", "))]
    Ambiguous { query: String, candidates: Vec<String> },
}

const fn spec(id: u32, name: &'static str, class: &'static str) -> Spec {
    Spec { id, name, class }
}

/// The forty specs parses.gg lists in `list_specs` (Midnight, with Devourer).
pub const SPECS: [Spec; 40] = [
    spec(250, "Blood", "Death Knight"),
    spec(251, "Frost", "Death Knight"),
    spec(252, "Unholy", "Death Knight"),
    spec(577, "Havoc", "Demon Hunter"),
    spec(581, "Vengeance", "Demon Hunter"),
    spec(1480, "Devourer", "Demon Hunter"),
    spec(102, "Balance", "Druid"),
    spec(103, "Feral", "Druid"),
    spec(104, "Guardian", "Druid"),
    spec(105, "Restoration", "Druid"),
    spec(1467, "Devastation", "Evoker"),
    spec(1468, "Preservation", "Evoker"),
    spec(1473, "Augmentation", "Evoker"),
    spec(253, "Beast Mastery", "Hunter"),
    spec(254, "Marksmanship", "Hunter"),
    spec(255, "Survival", "Hunter"),
    spec(62, "Arcane", "Mage"),
    spec(63, "Fire", "Mage"),
    spec(64, "Frost", "Mage"),
    spec(268, "Brewmaster", "Monk"),
    spec(269, "Windwalker", "Monk"),
    spec(270, "Mistweaver", "Monk"),
    spec(65, "Holy", "Paladin"),
    spec(66, "Protection", "Paladin"),
    spec(70, "Retribution", "Paladin"),
    spec(256, "Discipline", "Priest"),
    spec(257, "Holy", "Priest"),
    spec(258, "Shadow", "Priest"),
    spec(259, "Assassination", "Rogue"),
    spec(260, "Outlaw", "Rogue"),
    spec(261, "Subtlety", "Rogue"),
    spec(262, "Elemental", "Shaman"),
    spec(263, "Enhancement", "Shaman"),
    spec(264, "Restoration", "Shaman"),
    spec(265, "Affliction", "Warlock"),
    spec(266, "Demonology", "Warlock"),
    spec(267, "Destruction", "Warlock"),
    spec(71, "Arms", "Warrior"),
    spec(72, "Fury", "Warrior"),
    spec(73, "Protection", "Warrior"),
];

impl Spec {
    /// `Unholy Death Knight`, the name parses.gg gives it.
    pub fn full_name(&self) -> String {
        format!("{} {}", self.name, self.class)
    }

    /// Finds a spec by its id (`252`), its full name (`Unholy Death Knight`, or the class first) or its spec name
    /// alone (`Unholy`) when that name is unique among the forty. Case and spacing do not matter.
    pub fn find(query: &str) -> Result<&'static Spec, SpecError> {
        let words = |s: &str| s.split_whitespace().map(str::to_lowercase).collect::<Vec<_>>().join(" ");
        let wanted = words(query);
        if let Ok(id) = wanted.parse::<u32>() {
            return SPECS.iter().find(|s| s.id == id).ok_or_else(|| SpecError::Unknown(query.to_owned()));
        }
        let matching: Vec<&'static Spec> = SPECS
            .iter()
            .filter(|s| {
                let (name, class) = (words(s.name), words(s.class));
                wanted == name || wanted == format!("{name} {class}") || wanted == format!("{class} {name}")
            })
            .collect();
        match matching.as_slice() {
            [] => Err(SpecError::Unknown(query.to_owned())),
            [one] => Ok(one),
            many => Err(SpecError::Ambiguous {
                query: query.to_owned(),
                candidates: many.iter().map(|s| s.full_name()).collect(),
            }),
        }
    }
}
