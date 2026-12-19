use studio::{InvalidMinimapBox, InvalidRgb, Language, MinimapBox, MinimapColours, Preferences, Rgb};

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
            minimap_colours: None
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
fn minimap_colours_roundtrip_as_hex_strings_and_json_cannot_build_a_bad_one() {
    let text = r##"{"language":"en","minimap_colours":{"you":"#00ff00","allies":"#0000ff","enemies":"#ff0000"}}"##;
    let prefs: Preferences = serde_json::from_str(text).unwrap();
    let colours = MinimapColours {
        you: Rgb { r: 0, g: 255, b: 0 },
        allies: Rgb { r: 0, g: 0, b: 255 },
        enemies: Rgb { r: 255, g: 0, b: 0 },
    };
    assert_eq!(prefs.minimap_colours, Some(colours));
    assert_eq!(serde_json::to_value(prefs).unwrap()["minimap_colours"]["enemies"], "#ff0000");
    assert_eq!(serde_json::from_str::<Preferences>(r#"{"language":"en"}"#).unwrap().minimap_colours, None);

    let err = serde_json::from_str::<Preferences>(
        r##"{"language":"en","minimap_colours":{"you":"red","allies":"#0000ff","enemies":"#ff0000"}}"##,
    )
    .unwrap_err();
    assert!(err.to_string().contains("six lowercase hexadecimal digits"), "{err}");
}
