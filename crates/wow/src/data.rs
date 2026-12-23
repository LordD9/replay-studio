//! Game data the findings read. Every table cites its source in the comment above it.
//!
//! Cooldowns are base values. Talents only shorten them, so an ability that is ready by its base cooldown is ready.
//! One that is not may still be, so a finding never claims an ability was unavailable.

/// SimulationCraft's spell dump at commit 518c6700845b, build 12.1.7.71586 (`Cooldown`, `Charges` and `Range` of each
/// spell). An ability with charges lists the time of one charge.
pub(crate) struct Ability {
    pub spell_id: u32,
    pub cooldown_s: u32,
}

pub(crate) struct InterruptSpell {
    pub ability: Ability,
    /// The spell's `Range` in the dump.
    pub range_yd: u32,
}

/// What a spec can answer a danger with. A spec missing from `KITS` has none of it in this table.
pub(crate) struct Kit {
    pub spec_id: u32,
    /// None for a spec that has no interrupt.
    pub interrupt: Option<InterruptSpell>,
    pub defensives: &'static [Ability],
    /// Cooldowns that raise the damage done, one pull's worth of burst. An ability the player did not talent is in
    /// the list too: the findings only read the ones the player cast.
    pub majors: &'static [Ability],
}

const fn ability(spell_id: u32, cooldown_s: u32) -> Ability {
    Ability { spell_id, cooldown_s }
}

const ANTI_MAGIC_SHELL: Ability = ability(48_707, 60);
const ICEBOUND_FORTITUDE: Ability = ability(48_792, 120);
const BARKSKIN: Ability = ability(22_812, 60);
const MIND_FREEZE: InterruptSpell = InterruptSpell { ability: ability(47_528, 15), range_yd: 15 };

/// Spec ids are the ones of `spec.rs`. Sources: the SimulationCraft dumps of the shaman (`shaman.txt`), the death
/// knight, the druid and the evoker.
///
/// - Evokers: Quell is a spell of Devastation and Augmentation only (its talent entry), so Preservation has no
///   interrupt. Rewind, Dream Flight and Stasis answer damage the group takes, so no healer spec lists majors: a
///   healer holding one says nothing without the group's health.
/// - Restoration druids have no interrupt: Solar Beam is Balance's (talent entry `Balance`), Skull Bash Feral's and
///   Guardian's.
/// - Death Knights: Dark Transformation is `1233448` in the dump (the older `63560` is a passive there).
static KITS: [Kit; 7] = [
    Kit {
        spec_id: 262,
        interrupt: Some(InterruptSpell { ability: ability(57_994, 12), range_yd: 30 }),
        defensives: &[ability(108_271, 120), ability(108_281, 120)],
        majors: &[ability(114_050, 180), ability(198_067, 120), ability(192_249, 120)],
    },
    Kit {
        spec_id: 250,
        interrupt: Some(MIND_FREEZE),
        defensives: &[ability(55_233, 90), ANTI_MAGIC_SHELL, ICEBOUND_FORTITUDE],
        majors: &[ability(49_028, 120)],
    },
    Kit {
        spec_id: 251,
        interrupt: Some(MIND_FREEZE),
        defensives: &[ANTI_MAGIC_SHELL, ICEBOUND_FORTITUDE],
        majors: &[ability(51_271, 45), ability(279_302, 90), ability(152_279, 120)],
    },
    Kit {
        spec_id: 252,
        interrupt: Some(MIND_FREEZE),
        defensives: &[ANTI_MAGIC_SHELL, ICEBOUND_FORTITUDE],
        majors: &[ability(42_650, 90), ability(1_233_448, 45)],
    },
    Kit {
        spec_id: 102,
        interrupt: Some(InterruptSpell { ability: ability(78_675, 60), range_yd: 40 }),
        defensives: &[BARKSKIN],
        majors: &[ability(194_223, 180), ability(102_560, 180), ability(205_636, 60)],
    },
    Kit { spec_id: 105, interrupt: None, defensives: &[BARKSKIN], majors: &[] },
    Kit { spec_id: 1468, interrupt: None, defensives: &[ability(363_916, 90)], majors: &[] },
];

pub(crate) fn kit(spec_id: u32) -> Option<&'static Kit> {
    KITS.iter().find(|k| k.spec_id == spec_id)
}

/// Spells the knowledge base calls avoidable in each dungeon, by the dungeon's slug: the notes tell the player to
/// avoid, dodge or step out of them. Hits that need a defensive, a soak or a dispel are not here. The test of the
/// `studio` crate reads every id back from `knowledge/wow/dungeon-<slug>.md`.
///
/// An id is the spell the log writes for the damage, which is not always the one of the cast the notes name; a
/// damage spell missing here is simply not counted.
const AVOIDABLE: [(&str, &[u32]); 8] = [
    // Belch Spores circles, Bullet Seeds lines, Lightsower Dash line, Solar Breath frontal, Lightfall circles.
    (
        "the_blinding_vale",
        &[1_263_636, 1_263_637, 1_263_639, 1_263_642, 1_238_638, 1_238_642, 1_234_850, 1_242_138, 1_240_098],
    ),
    // Earthshatter Slam and Bonespike Slam cone, Poison Spear Volley circles.
    ("den_of_nalorakk", &[1_234_021, 1_235_129, 1_247_030]),
    // Regurgitate waves, Virulent Whirl, Burrowing Charge line.
    ("altar_of_fangs", &[1_296_058, 1_296_069, 1_295_073, 1_295_055, 1_295_076, 1_295_072, 1_300_083]),
    // Fel Infused explosion, Fel Nova, Same-Day Delivery barrels, Felfire Bombardment circles.
    ("murder_row", &[1_214_966, 1_223_906, 474_765, 1_297_693, 1_297_695]),
    // Shadow Volley puddles, Violent Lunge, Embalming Fluid circles, Overload.
    ("kings_rest", &[1_305_982, 270_482, 271_563, 270_889]),
    // Roaring Firebreath, Steel Barrage circles, Blazing Rush line, Blaze of Glory circles.
    ("ruby_life_pools", &[381_525, 372_047, 372_087, 373_972]),
    // Call Lightning circles, Sandburst Arrow circle.
    ("temple_of_sethraliss", &[1_293_650, 1_292_585]),
    // Venomous Spit, Fire Spit, Blisterburst circles, Ravenous Swarms.
    ("voidscar_arena", &[1_250_640, 1_249_238, 1_233_264, 1_250_079]),
];

/// Casts the knowledge base says to interrupt in each dungeon (every cast, a rotation, top priority, or the interrupt
/// table of Wowhead's guide), by slug. Spare-kick casts are not here: nobody is wrong to let one through. The test of
/// the `studio` crate reads every id back from the dungeon's notes.
const INTERRUPTIBLE: [(&str, &[u32]); 8] = [
    ("the_blinding_vale", &[1_301_834, 1_238_294, 1_235_616, 1_239_821]),
    ("den_of_nalorakk", &[1_297_696, 1_239_352, 1_309_919, 1_297_778, 1_235_829]),
    ("altar_of_fangs", &[1_294_557, 1_310_358, 1_307_567]),
    ("murder_row", &[474_375, 1_201_554]),
    ("kings_rest", &[269_972, 270_920, 270_901, 267_763, 270_492, 267_273, 269_369]),
    ("ruby_life_pools", &[372_743, 372_808, 1_305_955, 373_017]),
    ("temple_of_sethraliss", &[1_308_100, 1_314_082, 267_027, 1_303_535, 268_013]),
    ("voidscar_arena", &[1_298_899, 1_299_938, 1_249_621, 1_233_398, 1_310_324]),
];

/// Dungeon slug and the avoidable spell ids the findings count there.
pub fn avoidable_spells() -> &'static [(&'static str, &'static [u32])] {
    &AVOIDABLE
}

/// Dungeon slug and the cast ids the findings expect an interrupt on there.
pub fn interruptible_spells() -> &'static [(&'static str, &'static [u32])] {
    &INTERRUPTIBLE
}

pub(crate) fn avoidable_in(slug: Option<&str>) -> &'static [u32] {
    lookup(&AVOIDABLE, slug)
}

pub(crate) fn interruptible_in(slug: Option<&str>) -> &'static [u32] {
    lookup(&INTERRUPTIBLE, slug)
}

fn lookup(table: &'static [(&'static str, &'static [u32])], slug: Option<&str>) -> &'static [u32] {
    slug.and_then(|s| table.iter().find(|(k, _)| *k == s)).map_or(&[], |(_, ids)| *ids)
}
