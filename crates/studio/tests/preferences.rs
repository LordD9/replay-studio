use studio::{InvalidMinimapBox, Language, MinimapBox, Preferences};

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
    assert_eq!(ok, Preferences { language: Language::Fr, minimap: Some(MinimapBox::new(1.0, 2.0, 3.0, 4.0).unwrap()) });
    assert_eq!(serde_json::from_str::<Preferences>(r#"{"language":"en"}"#).unwrap().minimap, None);

    let err =
        serde_json::from_str::<Preferences>(r#"{"language":"en","minimap":{"left":0,"top":0,"width":101,"height":4}}"#)
            .unwrap_err();
    assert!(err.to_string().contains("100 or less"), "{err}");
}
