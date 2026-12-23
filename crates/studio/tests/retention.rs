use serde_json::json;
use studio::{Game, Importance, InvalidSpan, Keep, Level, Marker, MarkerKind, Pins, RetentionPolicy, Span, Spans};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const DAY: i64 = 86_400;

fn span(start_s: f64, end_s: f64) -> std::result::Result<Span, InvalidSpan> {
    Span::new(start_s, end_s)
}

fn fight(start_s: f64, end_s: f64, importance: Importance) -> Marker {
    Marker { start_s, end_s, kind: MarkerKind::Fight, importance, label: String::new() }
}

#[test]
fn spans_merge_overlaps_and_intersect() -> Result {
    let a = Spans::union([span(50.0, 60.0)?, span(0.0, 10.0)?, span(5.0, 20.0)?, span(20.0, 30.0)?]);
    assert_eq!(a.as_slice(), [span(0.0, 30.0)?, span(50.0, 60.0)?]);
    let b = Spans::union([span(25.0, 55.0)?]);
    assert_eq!(a.intersect(&b).as_slice(), [span(25.0, 30.0)?, span(50.0, 55.0)?]);
    assert_eq!(a.len_s(), 40.0);
    assert!(a.contains(0.0) && !a.contains(30.0) && a.contains(59.0));
    Ok(())
}

#[test]
fn a_span_is_finite_positive_and_ordered() -> Result {
    assert!(span(-1.0, 2.0).is_err());
    assert!(span(3.0, 3.0).is_err());
    assert!(span(0.0, f64::INFINITY).is_err());
    assert!(serde_json::from_value::<Span>(json!({ "start_s": 9, "end_s": 1 })).is_err());
    assert_eq!(serde_json::from_value::<Span>(json!({ "start_s": 1, "end_s": 9 }))?, span(1.0, 9.0)?);
    Ok(())
}

#[test]
fn the_age_picks_the_level() {
    let policy = RetentionPolicy {
        full_days: 7,
        spans_days: 90,
        spans_importance: Importance::Medium,
        late_importance: Some(Importance::High),
        quota_bytes: None,
    };
    let levels: Vec<Level> = [0, 7 * DAY - 1, 7 * DAY, 90 * DAY - 1, 90 * DAY].map(|age| policy.level_at(age)).into();
    assert_eq!(
        levels,
        [
            Level::Whole,
            Level::Whole,
            Level::Important(Importance::Medium),
            Level::Important(Importance::Medium),
            Level::Important(Importance::High),
        ]
    );
    assert_eq!(RetentionPolicy { late_importance: None, ..policy }.level_at(90 * DAY), Level::PinsOnly);
}

#[test]
fn a_wow_key_is_kept_whole_for_less_time_than_its_boss_fights() {
    let policy = Game::Wow.retention_defaults();
    assert_eq!((policy.full_days, policy.spans_days, policy.spans_importance), (7, 90, Importance::Medium));
    // A boss the group wiped on is a `Medium` marker, a kill is `High`: both outlive the whole run.
    assert_eq!(policy.level_at(8 * DAY), Level::Important(Importance::Medium));
}

#[test]
fn a_level_keeps_important_markers_and_pins() -> Result {
    let markers = [
        fight(10.0, 20.0, Importance::Low),
        fight(30.0, 40.0, Importance::Medium),
        fight(50.0, 60.0, Importance::High),
    ];
    let pins = Pins { whole_match: false, spans: Spans::union([span(15.0, 18.0)?]) };
    let kept = |level: Level| match level.keep(&markers, &pins) {
        Keep::Spans(spans) => spans.as_slice().to_vec(),
        Keep::Whole => vec![],
    };
    assert_eq!(kept(Level::Important(Importance::Medium)), [span(15.0, 18.0)?, span(30.0, 40.0)?, span(50.0, 60.0)?]);
    assert_eq!(kept(Level::Important(Importance::High)), [span(15.0, 18.0)?, span(50.0, 60.0)?]);
    assert_eq!(kept(Level::PinsOnly), [span(15.0, 18.0)?]);
    assert_eq!(Level::Whole.keep(&markers, &pins), Keep::Whole);
    let whole = Pins { whole_match: true, spans: Spans::default() };
    assert_eq!(Level::PinsOnly.keep(&markers, &whole), Keep::Whole);
    Ok(())
}

#[test]
fn a_policy_that_keeps_more_later_is_refused() {
    let base = json!({
        "full_days": 7, "spans_days": 90, "spans_importance": "medium", "late_importance": null, "quota_bytes": null
    });
    assert!(serde_json::from_value::<RetentionPolicy>(base.clone()).is_ok());
    let mut early = base.clone();
    early["spans_days"] = json!(6);
    let err = serde_json::from_value::<RetentionPolicy>(early).map(|_| ()).map_err(|e| e.to_string());
    assert_eq!(err, Err("spans_days (6) must not be shorter than full_days (7)".to_owned()));
    let mut late = base;
    late["late_importance"] = json!("low");
    let err = serde_json::from_value::<RetentionPolicy>(late).map(|_| ()).map_err(|e| e.to_string());
    assert_eq!(err, Err("late_importance must not keep more than spans_importance".to_owned()));
}
