use studio::{
    Accent, Accents, EnabledGames, Game, InvalidMinimapBox, InvalidRgb, Language, MinimapBox, MinimapColours, NoGames,
    Preferences, Rgb, Theme,
};

#[test]
fn a_box_inside_the_frame_keeps_its_numbers() {
    let b = MinimapBox::new(0.0, 60.0, 21.5, 40.0).unwrap();
    assert_eq!((b.left(), b.top(), b.width(), b.height()), (0.0, 60.0, 21.5, 40.0));
    assert!(MinimapBox::new(0.0, 0.0, 100.0, 100.0).is_ok());
}

#[test]
fn a_box_outside_the_frame_or_empty_is_refused() {
    let cases = [
        (MinimapBox::new(-0.1, 0.0, 10.0, 10.0), InvalidMinimapBox::StartsOutside),
        (MinimapBox::new(0.0, -0.1, 10.0, 10.0), InvalidMinimapBox::StartsOutside),
        (MinimapBox::new(0.0, 0.0, 0.0, 10.0), InvalidMinimapBox::Empty),
        (MinimapBox::new(0.0, 0.0, 10.0, 0.0), InvalidMinimapBox::Empty),
        (MinimapBox::new(90.5, 0.0, 10.0, 10.0), InvalidMinimapBox::EndsOutside),
        (MinimapBox::new(0.0, 90.5, 10.0, 10.0), InvalidMinimapBox::EndsOutside),
        (MinimapBox::new(f64::NAN, 0.0, 10.0, 10.0), InvalidMinimapBox::NotFinite),
        (MinimapBox::new(0.0, 0.0, f64::INFINITY, 10.0), InvalidMinimapBox::NotFinite),
    ];
    for (made, error) in cases {
        assert_eq!(made, Err(error));
    }
}

#[test]
fn json_cannot_build_an_invalid_box() {
    let ok: Preferences =
        serde_json::from_str(r#"{"language":"fr","minimap":{"left":1,"top":2,"width":3,"height":4}}"#).unwrap();
    assert_eq!(
        ok,
        Preferences {
            language: Language::Fr,
            minimap: Some(MinimapBox::new(1.0, 2.0, 3.0, 4.0).unwrap()),
            minimap_colours: None,
            games: EnabledGames::default(),
            accents: Accents::default(),
            theme: Theme::Neon
        }
    );
    assert_eq!(serde_json::from_str::<Preferences>(r#"{"language":"en"}"#).unwrap().minimap, None);

    let err =
        serde_json::from_str::<Preferences>(r#"{"language":"en","minimap":{"left":0,"top":0,"width":101,"height":4}}"#)
            .unwrap_err();
    assert!(err.to_string().contains("100 or less"), "{err}");
}

#[test]
fn a_colour_is_six_lowercase_hex_digits_after_a_hash() {
    assert_eq!("#ff2fd6".parse::<Rgb>(), Ok(Rgb { r: 255, g: 47, b: 214 }));
    assert_eq!(Rgb { r: 0, g: 10, b: 255 }.to_string(), "#000aff");
    for text in ["red", "#12345", "#1234567", "#GGGGGG", "ff2fd6", "#FF2FD6", "# 12345", "#ff2fd", "#ff2fd\u{e9}", ""] {
        assert_eq!(text.parse::<Rgb>(), Err(InvalidRgb), "{text}");
    }
}

#[test]
fn minimap_colours_roundtrip_as_hex_strings_in_six_fixed_slots() {
    let text = r##"{"language":"en","minimap_colours":{"you":"#00ff00","allies":["#0000ff","#00ffff"],"enemies":["#ff0000","#ffff00","#ff00ff"]}}"##;
    let prefs: Preferences = serde_json::from_str(text).unwrap();
    let colours = MinimapColours {
        you: Rgb { r: 0, g: 255, b: 0 },
        allies: [Rgb { r: 0, g: 0, b: 255 }, Rgb { r: 0, g: 255, b: 255 }],
        enemies: [Rgb { r: 255, g: 0, b: 0 }, Rgb { r: 255, g: 255, b: 0 }, Rgb { r: 255, g: 0, b: 255 }],
    };
    assert_eq!(prefs.minimap_colours, Some(colours));
    let json = serde_json::to_value(prefs).unwrap();
    assert_eq!(json["minimap_colours"]["allies"], serde_json::json!(["#0000ff", "#00ffff"]));
    assert_eq!(json["minimap_colours"]["enemies"], serde_json::json!(["#ff0000", "#ffff00", "#ff00ff"]));
    assert_eq!(serde_json::from_str::<Preferences>(r#"{"language":"en"}"#).unwrap().minimap_colours, None);
}

#[test]
fn minimap_colours_without_all_six_slots_or_with_a_bad_code_cannot_be_built() {
    let parse = |colours: &str| {
        serde_json::from_str::<Preferences>(&format!(r#"{{"language":"en","minimap_colours":{colours}}}"#))
            .unwrap_err()
            .to_string()
    };
    let (a, b, c) = (r##""#010203""##, r##""#040506""##, r##""#070809""##);
    assert!(parse(&format!(r#"{{"allies":[{a},{b}],"enemies":[{a},{b},{c}]}}"#)).contains("missing field `you`"));
    assert!(parse(&format!(r#"{{"you":{a},"enemies":[{a},{b},{c}]}}"#)).contains("missing field `allies`"));
    assert!(parse(&format!(r#"{{"you":{a},"allies":[{a},{b}]}}"#)).contains("missing field `enemies`"));
    assert!(parse(&format!(r#"{{"you":{a},"allies":[{a}],"enemies":[{a},{b},{c}]}}"#)).contains("invalid length 1"));
    assert!(parse(&format!(r#"{{"you":{a},"allies":[{a},{b}],"enemies":[{a},{b}]}}"#)).contains("invalid length 2"));
    assert!(
        parse(&format!(r#"{{"you":{a},"allies":[{a},{b},{c}],"enemies":[{a},{b},{c}]}}"#))
            .contains("trailing characters")
    );
    assert!(
        parse(&format!(r#"{{"you":{a},"allies":[{a},{b}],"enemies":[{a},{b},{c},{c}]}}"#))
            .contains("trailing characters")
    );
    assert!(
        parse(&format!(r#"{{"you":{a},"allies":[{a},"red"],"enemies":[{a},{b},{c}]}}"#))
            .contains("six lowercase hexadecimal digits")
    );
    assert!(
        parse(&format!(r#"{{"you":"red","allies":[{a},{b}],"enemies":[{a},{b},{c}]}}"#))
            .contains("six lowercase hexadecimal digits")
    );
}

#[test]
fn enabled_games_are_sorted_deduplicated_and_never_empty() {
    let games = |json: &str| serde_json::from_str::<Preferences>(&format!(r#"{{"language":"en","games":{json}}}"#));
    assert_eq!(games(r#"["wow","dow4","wow"]"#).unwrap().games.as_slice(), [Game::Dow4, Game::Wow]);
    assert_eq!(games(r#"["wow"]"#).unwrap().games.as_slice(), [Game::Wow]);
    let err = games("[]").unwrap_err().to_string();
    assert!(err.contains("at least one game must be enabled"), "{err}");
    assert!(games(r#"["chess"]"#).is_err());
    assert_eq!(EnabledGames::new(Vec::new()), Err(NoGames));
}

#[test]
fn preferences_without_games_show_dow4_only() {
    let prefs: Preferences = serde_json::from_str(r#"{"language":"fr"}"#).unwrap();
    assert_eq!(prefs.games.as_slice(), [Game::Dow4]);
    assert_eq!(serde_json::to_value(&prefs).unwrap()["games"], serde_json::json!(["dow4"]));
    assert_eq!(Preferences::default().games, prefs.games);
}

#[test]
fn the_union_of_enabled_games_keeps_both_sides() {
    let wow = EnabledGames::new(vec![Game::Wow]).unwrap();
    let dow4 = EnabledGames::default();
    assert_eq!(wow.union(&dow4).as_slice(), [Game::Dow4, Game::Wow]);
    assert_eq!(wow.union(&wow).as_slice(), [Game::Wow]);
    assert!(wow.contains(Game::Wow) && !wow.contains(Game::Dow4));
}

#[test]
fn preferences_without_accents_are_pink_for_every_game() {
    let prefs: Preferences = serde_json::from_str(r#"{"language":"fr","games":["dow4","wow"]}"#).unwrap();
    assert_eq!((prefs.accents.get(Game::Dow4), prefs.accents.get(Game::Wow)), (Accent::Pink, Accent::Pink));
    assert_eq!(serde_json::to_value(&prefs).unwrap()["accents"], serde_json::json!({}));
    assert_eq!(Preferences::default().accents, prefs.accents);
}

#[test]
fn an_accent_belongs_to_one_game_and_roundtrips_as_a_name() {
    let text = r#"{"language":"en","games":["dow4","wow"],"accents":{"wow":"gold","dow4":"blue"}}"#;
    let prefs: Preferences = serde_json::from_str(text).unwrap();
    assert_eq!((prefs.accents.get(Game::Dow4), prefs.accents.get(Game::Wow)), (Accent::Blue, Accent::Gold));
    assert_eq!(serde_json::to_value(&prefs).unwrap()["accents"], serde_json::json!({"dow4":"blue","wow":"gold"}));
    let again: Preferences = serde_json::from_str(&serde_json::to_string(&prefs).unwrap()).unwrap();
    assert_eq!(again, prefs);
}

#[test]
fn choosing_pink_is_the_same_as_choosing_nothing() {
    let pink: Preferences = serde_json::from_str(r#"{"language":"en","accents":{"wow":"pink"}}"#).unwrap();
    assert_eq!(pink.accents, Accents::default());
    assert!(pink.accents.is_default());
    let gold = Accents::default().with(Game::Wow, Accent::Gold);
    assert_eq!(gold.with(Game::Wow, Accent::Pink), Accents::default());
}

#[test]
fn an_unknown_accent_or_game_is_refused() {
    let accents = |json: &str| serde_json::from_str::<Preferences>(&format!(r#"{{"language":"en","accents":{json}}}"#));
    assert!(accents(r#"{"wow":"chartreuse"}"#).is_err());
    assert!(accents(r#"{"chess":"gold"}"#).is_err());
}

#[test]
fn glass_is_the_default_theme() {
    assert_eq!(Theme::default(), Theme::Glass);
    assert_eq!(Preferences::default().theme, Theme::Glass);
}

#[test]
fn themes_serialize_as_kebab_case_names() {
    assert_eq!(serde_json::to_value(Theme::Neon).unwrap(), serde_json::json!("neon"));
    assert_eq!(serde_json::to_value(Theme::Glass).unwrap(), serde_json::json!("glass"));
    assert_eq!(serde_json::to_value(Theme::Grimdark).unwrap(), serde_json::json!("grimdark"));
    assert_eq!(serde_json::to_value(Theme::HighFantasy).unwrap(), serde_json::json!("high-fantasy"));
}

#[test]
fn grimdark_and_high_fantasy_deserialize_from_their_wire_names() {
    assert_eq!(serde_json::from_str::<Theme>(r#""grimdark""#).unwrap(), Theme::Grimdark);
    assert_eq!(serde_json::from_str::<Theme>(r#""high-fantasy""#).unwrap(), Theme::HighFantasy);
}

#[test]
fn high_fantasy_names_without_kebab_case_are_refused() {
    assert!(serde_json::from_str::<Theme>(r#""highfantasy""#).is_err());
    assert!(serde_json::from_str::<Theme>(r#""high_fantasy""#).is_err());
fn the_theme_defaults_to_neon() {
    assert_eq!(Theme::default(), Theme::Neon);
    let prefs: Preferences = serde_json::from_str(r#"{"language":"en"}"#).unwrap();
    assert_eq!(prefs.theme, Theme::Neon);
    assert_eq!(serde_json::to_value(prefs.theme).unwrap(), serde_json::json!("neon"));
}

#[test]
fn a_theme_roundtrips_as_its_lowercase_name() {
    let roundtrip = |theme: Theme, expected: &str| {
        let encoded = serde_json::to_string(&theme).unwrap();
        assert_eq!(encoded, expected);
        assert_eq!(serde_json::from_str::<Theme>(&encoded).unwrap(), theme);
    };

    roundtrip(Theme::Neon, r#""neon""#);
    roundtrip(Theme::Glass, r#""glass""#);
    roundtrip(Theme::Sakura, r#""sakura""#);
}
