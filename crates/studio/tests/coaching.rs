use serde_json::{Value, json};
use studio::{ArrowKind, Coaching, Diagram, DiagramSide, GroupSize, SvgDiagram, TacticalCoaching};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

fn coaching(diagrams: Value) -> serde_json::Result<Coaching> {
    serde_json::from_value(json!({ "summary": "Lost the fight.", "diagrams": diagrams }))
}

fn tactical() -> Value {
    json!({
        "kind": "tactical",
        "title": "Retreat from the matrix",
        "zones": [{ "label": "Enemy matrix", "x": 60, "y": 10, "w": 30, "h": 30 }],
        "groups": [
            { "side": "you", "label": "Your army", "x": 30, "y": 60, "size": "large" },
            { "side": "enemy", "label": "Dreadnoughts", "x": 70, "y": 30, "size": "medium" }
        ],
        "arrows": [{ "side": "you", "from": { "x": 30, "y": 60 }, "to": { "x": 10, "y": 80 }, "kind": "retreat" }],
        "notes": ["Fall back before the matrix fires."]
    })
}

/// The refusal of a coaching holding `diagram` after `edit`, or an empty string when it is accepted.
fn refused(mut diagram: Value, edit: impl FnOnce(&mut Value)) -> serde_json::Result<String> {
    edit(&mut diagram);
    Ok(coaching(json!([diagram]))?.validate(600.0).err().map(|e| e.0).unwrap_or_default())
}

#[test]
fn a_tactical_diagram_reads_and_validates() -> Result {
    let c = coaching(json!([tactical()]))?;
    let [Diagram::Tactical(d)] = c.diagrams.as_slice() else {
        return Err(format!("not one tactical diagram: {:?}", c.diagrams).into());
    };
    assert_eq!(d.groups[0].side, DiagramSide::You);
    assert_eq!(d.groups[0].size, GroupSize::Large);
    assert_eq!(d.arrows[0].kind, ArrowKind::Retreat);
    assert_eq!(c.validate(600.0), Ok(()));
    Ok(())
}

#[test]
fn a_diagram_saved_before_tactical_ones_still_reads_as_svg() -> Result {
    let svg = "<svg viewBox=\"0 0 800 460\"></svg>";
    let c = coaching(json!([{ "title": "Matrix", "svg": svg }]))?;
    assert_eq!(c.diagrams, [Diagram::Svg(SvgDiagram { title: "Matrix".into(), svg: svg.into() })]);
    assert_eq!(c.validate(600.0), Ok(()));
    assert_eq!(serde_json::to_value(&c.diagrams)?[0]["kind"], "svg");
    Ok(())
}

#[test]
fn a_diagram_round_trips_through_json() -> Result {
    let c = coaching(json!([tactical(), { "kind": "svg", "title": "t", "svg": "<svg/>" }]))?;
    let again: Coaching = serde_json::from_str(&serde_json::to_string(&c)?)?;
    assert_eq!(again, c);
    Ok(())
}

#[test]
fn an_unknown_kind_is_refused_when_reading() {
    let read = coaching(json!([{ "kind": "mural", "title": "t" }]));
    assert!(read.is_err_and(|e| e.to_string().contains("\"mural\" is not \"tactical\" or \"svg\"")));
}

#[test]
fn a_bad_side_is_refused_when_reading() {
    let mut d = tactical();
    d["groups"][0]["side"] = json!("foe");
    assert!(coaching(json!([d])).is_err_and(|e| e.to_string().contains("unknown variant `foe`")));
}

#[test]
fn the_server_model_cannot_write_svg() -> Result {
    let read: TacticalCoaching =
        serde_json::from_value(json!({ "summary": "x", "diagrams": [{ "title": "t", "svg": "<svg/>" }] }))?;
    let err = Coaching::from(read).validate(600.0).err().map(|e| e.0);
    assert_eq!(err, Some("diagram 0: 0 groups, needs 1 to 16".to_owned()));
    Ok(())
}

#[test]
fn out_of_range_coordinates_are_refused() -> Result {
    assert_eq!(
        refused(tactical(), |d| d["groups"][1]["x"] = json!(100.5))?,
        "diagram 0: group 1 x is 100.5, outside the map 0..=100"
    );
    assert_eq!(
        refused(tactical(), |d| d["arrows"][0]["to"]["y"] = json!(-1))?,
        "diagram 0: arrow 0 to.y is -1, outside the map 0..=100"
    );
    Ok(())
}

#[test]
fn zones_must_lie_inside_the_map() -> Result {
    let message = "diagram 0: zone 0 must have w and h above 0 and lie inside the map: x + w and y + h at most 100";
    assert_eq!(refused(tactical(), |d| d["zones"][0]["w"] = json!(45))?, message);
    assert_eq!(refused(tactical(), |d| d["zones"][0]["h"] = json!(0))?, message);
    Ok(())
}

#[test]
fn an_arrow_needs_two_different_points() -> Result {
    assert_eq!(
        refused(tactical(), |d| d["arrows"][0]["to"] = json!({ "x": 30, "y": 60 }))?,
        "diagram 0: arrow 0 starts and ends at the same point"
    );
    Ok(())
}

#[test]
fn titles_and_labels_are_bounded() -> Result {
    assert_eq!(refused(tactical(), |d| d["title"] = json!("  "))?, "diagram 0: title is empty");
    assert_eq!(
        refused(tactical(), |d| d["title"] = json!("x".repeat(81)))?,
        "diagram 0: title has 81 characters, at most 80"
    );
    assert_eq!(
        refused(tactical(), |d| d["groups"][0]["label"] = json!("é".repeat(41)))?,
        "diagram 0: group 0 label has 41 characters, at most 40"
    );
    assert_eq!(refused(tactical(), |d| d["zones"][0]["label"] = json!(""))?, "diagram 0: zone 0 label is empty");
    assert_eq!(
        refused(tactical(), |d| d["notes"][0] = json!("n".repeat(201)))?,
        "diagram 0: note 0 has 201 characters, at most 200"
    );
    Ok(())
}

#[test]
fn counts_are_bounded() -> Result {
    let many = |n: usize, item: &Value| Value::Array(vec![item.clone(); n]);
    let t = tactical();
    assert_eq!(refused(tactical(), |d| d["groups"] = json!([]))?, "diagram 0: 0 groups, needs 1 to 16");
    assert_eq!(
        refused(tactical(), |d| d["groups"] = many(17, &t["groups"][0]))?,
        "diagram 0: 17 groups, needs 1 to 16"
    );
    assert_eq!(
        refused(tactical(), |d| d["arrows"] = many(17, &t["arrows"][0]))?,
        "diagram 0: 17 arrows, needs 0 to 16"
    );
    assert_eq!(refused(tactical(), |d| d["zones"] = many(9, &t["zones"][0]))?, "diagram 0: 9 zones, needs 0 to 8");
    assert_eq!(refused(tactical(), |d| d["notes"] = many(7, &json!("n")))?, "diagram 0: 7 notes, needs 0 to 6");
    let err = coaching(many(11, &t))?.validate(600.0).err().map(|e| e.0);
    assert_eq!(err, Some("11 diagrams, at most 10".to_owned()));
    Ok(())
}

#[test]
fn an_svg_diagram_still_needs_an_svg_document() -> Result {
    let err = coaching(json!([{ "title": "t", "svg": "<script>" }]))?.validate(600.0).err().map(|e| e.0);
    assert_eq!(err, Some("diagram 0: needs an <svg> document under 204800 bytes".to_owned()));
    Ok(())
}
