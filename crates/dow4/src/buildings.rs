use crate::analysis::without_variant;

/// A Space Marine production building. The blueprint id is fixed per building type, not by the order the
/// player builds them: `production3` has been seen before `production2`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpaceMarineBuilding {
    /// `bdg_spm_production1`.
    ChapelBarracks,
    /// `bdg_spm_production2`, not a second barracks.
    Armoury,
    /// `bdg_spm_production3`.
    Sanctum,
}

impl SpaceMarineBuilding {
    /// The building a blueprint id names, with or without its variant suffix. `None` for any other blueprint.
    pub fn from_blueprint(id: &str) -> Option<Self> {
        match without_variant(id) {
            "bdg_spm_production1" => Some(Self::ChapelBarracks),
            "bdg_spm_production2" => Some(Self::Armoury),
            "bdg_spm_production3" => Some(Self::Sanctum),
            _ => None,
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            Self::ChapelBarracks => "chapel_barracks",
            Self::Armoury => "armoury",
            Self::Sanctum => "sanctum",
        }
    }
}
