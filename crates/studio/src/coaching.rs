use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

const MAX_SVG_BYTES: usize = 200 * 1024;
const MAX_CHAPTERS: usize = 50;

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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(export)]
pub struct Diagram {
    pub title: String,
    /// A self-contained `<svg viewBox="0 0 800 460">` document. Shown as an image, so scripts never run.
    /// Its background should be transparent: the Studio draws it on a dark surface.
    pub svg: String,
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
        for (i, d) in self.diagrams.iter().enumerate() {
            if d.svg.len() > MAX_SVG_BYTES || !d.svg.trim_start().starts_with("<svg") {
                return fail(format!("diagram {i}: needs an <svg> document under {MAX_SVG_BYTES} bytes"));
            }
        }
        Ok(())
    }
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
