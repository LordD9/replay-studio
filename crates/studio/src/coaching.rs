use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};
use ts_rs::TS;

const MAX_SVG_BYTES: usize = 200 * 1024;
const MAX_CHAPTERS: usize = 50;
/// A World of Warcraft review names the three findings that cost the most.
pub const MAX_WOW_PRIORITIES: usize = 3;
const MAX_DIAGRAMS: usize = 10;
const MAX_ZONES: usize = 8;
const MAX_GROUPS: usize = 16;
const MAX_ARROWS: usize = 16;
const MAX_NOTES: usize = 6;
const MAX_TITLE_CHARS: usize = 80;
const MAX_LABEL_CHARS: usize = 40;
const MAX_NOTE_CHARS: usize = 200;

/// A coach's review of one match: a verdict, timed chapters with drawings over the video, and diagrams.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(export)]
pub struct Coaching {
    /// One or two sentences: the verdict of the match.
    pub summary: String,
    /// Timed coaching points, in match order.
    #[serde(default)]
    pub chapters: Vec<Chapter>,
    /// Tactical diagrams, for positioning or matchup plans.
    #[serde(default)]
    pub diagrams: Vec<Diagram>,
    /// World of Warcraft: the findings the review put first, as `wow::Priority` values, which the next review of the
    /// same player checks against their next key. Each is also a chapter at its `at_s`. Set by the server's review,
    /// not by a model or an MCP client.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(with = "Vec<serde_json::Value>")]
    #[ts(type = "Array<unknown>", optional)]
    pub wow_priorities: Vec<wow::Priority>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(export)]
pub struct Chapter {
    /// Match time in seconds where the point starts, as in the match timeline and fight markers.
    pub start_s: f64,
    /// Match time in seconds where it ends.
    pub end_s: f64,
    /// Short title.
    pub title: String,
    pub tone: Tone,
    /// The explanation shown while the chapter plays.
    pub note: String,
    /// Drawings over the video frame. Coordinates are percent of the frame, 0 to 100, origin top left.
    #[serde(default)]
    pub annotations: Vec<Annotation>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Tone {
    Good,
    Info,
    Warn,
    Critical,
}

/// Percent of the video frame, 0 to 100.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(export)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(tag = "shape", rename_all = "snake_case")]
#[ts(export)]
pub enum Annotation {
    Arrow {
        from: Point,
        to: Point,
        label: Option<String>,
    },
    Circle {
        center: Point,
        /// Percent of the frame width, so the circle stays round.
        radius: f64,
        label: Option<String>,
    },
    Rect {
        top_left: Point,
        bottom_right: Point,
        label: Option<String>,
    },
    Label {
        at: Point,
        text: String,
    },
}

/// A diagram of a review. Reviews saved before tactical diagrams hold `Svg` ones, which the Studio still shows.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum Diagram {
    /// A sketch of a fight as data, drawn by the Studio in its own colours.
    Tactical(TacticalDiagram),
    /// A self-contained SVG document. Without `kind`, an object with an `svg` field reads as this.
    Svg(SvgDiagram),
}

impl<'de> Deserialize<'de> for Diagram {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        let mut value = serde_json::Value::deserialize(d)?;
        let kind = value.as_object_mut().and_then(|fields| fields.remove("kind"));
        let svg = match kind.as_ref() {
            None => value.get("svg").is_some(),
            Some(serde_json::Value::String(kind)) if kind == "tactical" => false,
            Some(serde_json::Value::String(kind)) if kind == "svg" => true,
            Some(other) => return Err(Error::custom(format!("diagram kind {other} is not \"tactical\" or \"svg\""))),
        };
        if svg {
            serde_json::from_value(value).map(Diagram::Svg).map_err(Error::custom)
        } else {
            serde_json::from_value(value).map(Diagram::Tactical).map_err(Error::custom)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(export)]
pub struct SvgDiagram {
    pub title: String,
    /// A self-contained `<svg viewBox="0 0 800 460">` document. Shown as an image, so scripts never run.
    /// Its background should be transparent: the Studio draws it on a dark surface.
    pub svg: String,
}

/// A top-down sketch of one fight on the map. Every coordinate is a percent of the map from 0 to 100, `x` to
/// the right and `y` downward, origin at the top left, as on the minimap. The Studio draws it and places the
/// labels itself, so give positions and meaning, not layout.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(export)]
pub struct TacticalDiagram {
    /// What the diagram shows, at most 80 characters.
    pub title: String,
    /// The match time in seconds of the moment the diagram depicts, shown with the video frame of that instant.
    /// Absent on reviews saved before it existed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub at_s: Option<f64>,
    /// Areas that matter: a base, a choke point, an enemy matrix. At most 8.
    #[serde(default)]
    pub zones: Vec<Zone>,
    /// The armies and squads, one entry per group of units. At least 1, at most 16.
    #[serde(default)]
    pub groups: Vec<Group>,
    /// Moves, retreats and attacks. At most 16.
    #[serde(default)]
    pub arrows: Vec<Arrow>,
    /// Short remarks shown under the diagram, at most 6 of 200 characters.
    #[serde(default)]
    pub notes: Vec<String>,
}

/// A rectangle of the map, from its top left corner. It must lie inside the map: `x + w` and `y + h` are at most 100.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(export)]
pub struct Zone {
    /// At most 40 characters.
    pub label: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// A group of units, drawn as a disc at its centre.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(export)]
pub struct Group {
    pub side: DiagramSide,
    /// What it is, for example "Dreadnoughts". At most 40 characters.
    pub label: String,
    pub x: f64,
    pub y: f64,
    pub size: GroupSize,
}

/// A movement between two points of the map.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(export)]
pub struct Arrow {
    pub side: DiagramSide,
    pub from: MapPoint,
    /// Different from `from`.
    pub to: MapPoint,
    pub kind: ArrowKind,
}

/// A place on the map, percent from 0 to 100, origin top left.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(export)]
pub struct MapPoint {
    pub x: f64,
    pub y: f64,
}

/// Whose units: `you` is the player, `ally` shares their team, `enemy` does not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum DiagramSide {
    You,
    Ally,
    Enemy,
}

/// How big the group is on the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum GroupSize {
    Small,
    Medium,
    Large,
}

/// What the movement is: `move` repositions, `retreat` falls back, `attack` engages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ArrowKind {
    Move,
    Retreat,
    Attack,
}

/// A tactical diagram as the server's model writes it: [`TacticalDiagram`] with `at_s` required, so the model
/// cannot leave it out.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = require_at_s)]
pub struct ReviewDiagram {
    /// The match time in seconds of the moment the diagram depicts: the frame time it is drawn from.
    pub at_s: f64,
    #[serde(flatten)]
    pub diagram: TacticalDiagram,
}

/// The flattened [`TacticalDiagram`] brings its own optional `at_s` into the schema, over this one.
fn require_at_s(schema: &mut schemars::Schema) {
    if let Some(at_s) = schema.get_mut("properties").and_then(|p| p.get_mut("at_s")).and_then(|a| a.as_object_mut()) {
        at_s.insert("type".to_owned(), "number".into());
        at_s.remove("default");
    }
}

impl From<ReviewDiagram> for TacticalDiagram {
    fn from(d: ReviewDiagram) -> Self {
        TacticalDiagram { at_s: Some(d.at_s), ..d.diagram }
    }
}

/// A review as the server's model writes it: the same as [`Coaching`], with tactical diagrams only.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct TacticalCoaching {
    /// One or two sentences: the verdict of the match.
    pub summary: String,
    /// Timed coaching points, in match order.
    #[serde(default)]
    pub chapters: Vec<Chapter>,
    /// Tactical diagrams, for positioning or matchup plans.
    #[serde(default)]
    pub diagrams: Vec<ReviewDiagram>,
}

impl From<TacticalCoaching> for Coaching {
    fn from(c: TacticalCoaching) -> Self {
        Coaching {
            summary: c.summary,
            chapters: c.chapters,
            diagrams: c.diagrams.into_iter().map(|d| Diagram::Tactical(d.into())).collect(),
            wow_priorities: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid coaching: {0}")]
pub struct InvalidCoaching(pub String);

impl Coaching {
    /// Checks what the types cannot: ranges, ordering and sizes.
    pub fn validate(&self, duration_s: f64) -> Result<(), InvalidCoaching> {
        let fail = |m: String| Err(InvalidCoaching(m));
        if self.summary.trim().is_empty() {
            return fail("summary is empty".into());
        }
        if self.chapters.len() > MAX_CHAPTERS {
            return fail(format!("{} chapters, at most {MAX_CHAPTERS}", self.chapters.len()));
        }
        for (i, c) in self.chapters.iter().enumerate() {
            if !(0.0 <= c.start_s && c.start_s <= c.end_s && c.end_s <= duration_s + 1.0) {
                return fail(format!("chapter {i}: needs 0 <= start_s <= end_s <= match duration ({duration_s} s)"));
            }
            for a in &c.annotations {
                if !a.in_frame() {
                    return fail(format!("chapter {i}: annotation outside the 0..100 frame"));
                }
            }
        }
        if self.wow_priorities.len() > MAX_WOW_PRIORITIES {
            return fail(format!("{} priorities, at most {MAX_WOW_PRIORITIES}", self.wow_priorities.len()));
        }
        for (i, p) in self.wow_priorities.iter().enumerate() {
            if !(p.at_s.is_finite() && (0.0..=duration_s).contains(&p.at_s)) {
                return fail(format!("priority {i}: at_s {} is outside the match 0..={duration_s} s", p.at_s));
            }
        }
        if self.diagrams.len() > MAX_DIAGRAMS {
            return fail(format!("{} diagrams, at most {MAX_DIAGRAMS}", self.diagrams.len()));
        }
        for (i, d) in self.diagrams.iter().enumerate() {
            let checked = match d {
                Diagram::Tactical(d) => d.validate(Some(duration_s)),
                Diagram::Svg(d) => d.validate(),
            };
            if let Err(m) = checked {
                return fail(format!("diagram {i}: {m}"));
            }
        }
        Ok(())
    }
}

impl SvgDiagram {
    fn validate(&self) -> Result<(), String> {
        if self.svg.len() > MAX_SVG_BYTES || !self.svg.trim_start().starts_with("<svg") {
            return Err(format!("needs an <svg> document under {MAX_SVG_BYTES} bytes"));
        }
        Ok(())
    }
}

impl TacticalDiagram {
    /// Checks what the types cannot: ranges, sizes and counts. `duration_s` is the match's length when known.
    pub fn validate(&self, duration_s: Option<f64>) -> Result<(), String> {
        label("title", &self.title, MAX_TITLE_CHARS)?;
        if let Some(at_s) = self.at_s {
            let latest = duration_s.unwrap_or(f64::INFINITY);
            if !at_s.is_finite() || !(0.0..=latest).contains(&at_s) {
                return Err(match duration_s {
                    Some(d) => format!("at_s is {at_s}, outside the match 0..={d} s"),
                    None => format!("at_s is {at_s}, needs a finite time of at least 0 s"),
                });
            }
        }
        count("zones", self.zones.len(), 0, MAX_ZONES)?;
        count("groups", self.groups.len(), 1, MAX_GROUPS)?;
        count("arrows", self.arrows.len(), 0, MAX_ARROWS)?;
        count("notes", self.notes.len(), 0, MAX_NOTES)?;
        for (i, z) in self.zones.iter().enumerate() {
            let at = format!("zone {i}");
            label(&format!("{at} label"), &z.label, MAX_LABEL_CHARS)?;
            on_map(&format!("{at} x"), z.x)?;
            on_map(&format!("{at} y"), z.y)?;
            if !(z.w > 0.0 && z.h > 0.0 && z.x + z.w <= MAP_SIDE && z.y + z.h <= MAP_SIDE) {
                return Err(format!(
                    "{at} must have w and h above 0 and lie inside the map: x + w and y + h at most 100"
                ));
            }
        }
        for (i, g) in self.groups.iter().enumerate() {
            label(&format!("group {i} label"), &g.label, MAX_LABEL_CHARS)?;
            on_map(&format!("group {i} x"), g.x)?;
            on_map(&format!("group {i} y"), g.y)?;
        }
        for (i, a) in self.arrows.iter().enumerate() {
            on_map(&format!("arrow {i} from.x"), a.from.x)?;
            on_map(&format!("arrow {i} from.y"), a.from.y)?;
            on_map(&format!("arrow {i} to.x"), a.to.x)?;
            on_map(&format!("arrow {i} to.y"), a.to.y)?;
            if a.from == a.to {
                return Err(format!("arrow {i} starts and ends at the same point"));
            }
        }
        for (i, n) in self.notes.iter().enumerate() {
            label(&format!("note {i}"), n, MAX_NOTE_CHARS)?;
        }
        Ok(())
    }
}

const MAP_SIDE: f64 = 100.0;

fn on_map(what: &str, value: f64) -> Result<(), String> {
    if (0.0..=MAP_SIDE).contains(&value) { Ok(()) } else { Err(format!("{what} is {value}, outside the map 0..=100")) }
}

fn label(what: &str, text: &str, max: usize) -> Result<(), String> {
    match text.trim().chars().count() {
        0 => Err(format!("{what} is empty")),
        n if n > max => Err(format!("{what} has {n} characters, at most {max}")),
        _ => Ok(()),
    }
}

fn count(what: &str, n: usize, min: usize, max: usize) -> Result<(), String> {
    if (min..=max).contains(&n) { Ok(()) } else { Err(format!("{n} {what}, needs {min} to {max}")) }
}

impl Annotation {
    fn in_frame(&self) -> bool {
        let p = |p: &Point| (0.0..=100.0).contains(&p.x) && (0.0..=100.0).contains(&p.y);
        match self {
            Annotation::Arrow { from, to, .. } => p(from) && p(to),
            Annotation::Circle { center, radius, .. } => p(center) && (0.0..=100.0).contains(radius),
            Annotation::Rect { top_left, bottom_right, .. } => {
                p(top_left) && p(bottom_right) && top_left.x <= bottom_right.x && top_left.y <= bottom_right.y
            }
            Annotation::Label { at, .. } => p(at),
        }
    }
}
