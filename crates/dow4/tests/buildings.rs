use dow4::SpaceMarineBuilding;

#[test]
fn space_marine_production_ids_name_their_building() {
    assert_eq!(SpaceMarineBuilding::from_blueprint("bdg_spm_production1"), Some(SpaceMarineBuilding::ChapelBarracks));
    assert_eq!(SpaceMarineBuilding::from_blueprint("bdg_spm_production2"), Some(SpaceMarineBuilding::Armoury));
    assert_eq!(SpaceMarineBuilding::from_blueprint("bdg_spm_production3"), Some(SpaceMarineBuilding::Sanctum));
}

#[test]
fn a_variant_suffix_names_the_same_building() {
    assert_eq!(SpaceMarineBuilding::from_blueprint("bdg_spm_production2_s2"), Some(SpaceMarineBuilding::Armoury));
}

#[test]
fn other_blueprints_are_not_named() {
    for id in ["bdg_spm_researchcenter", "bdg_spm_production4", "bdg_ork_production2", "bdg_nec_production1_s1", ""] {
        assert_eq!(SpaceMarineBuilding::from_blueprint(id), None, "{id}");
    }
}

#[test]
fn slugs_are_stable() {
    assert_eq!(SpaceMarineBuilding::ChapelBarracks.slug(), "chapel_barracks");
    assert_eq!(SpaceMarineBuilding::Armoury.slug(), "armoury");
    assert_eq!(SpaceMarineBuilding::Sanctum.slug(), "sanctum");
}
