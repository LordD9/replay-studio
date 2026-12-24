use serde::{Deserialize, Deserializer, Serialize, Serializer};
use ts_rs::TS;

use crate::{Importance, Marker};

const SECONDS_PER_DAY: f64 = 86_400.0;

/// A stretch of a match, in match seconds. Always finite with `start_s < end_s`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Span {
    pub start_s: f64,
    pub end_s: f64,
}

#[derive(Deserialize)]
struct RawSpan {
    start_s: f64,
    end_s: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
#[error("a span needs 0 <= start_s < end_s, got {start_s} to {end_s}")]
pub struct InvalidSpan {
    pub start_s: f64,
    pub end_s: f64,
}

impl<'de> Deserialize<'de> for Span {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let raw = RawSpan::deserialize(d)?;
        Span::new(raw.start_s, raw.end_s).map_err(serde::de::Error::custom)
    }
}

impl Span {
    pub fn new(start_s: f64, end_s: f64) -> Result<Self, InvalidSpan> {
        if start_s.is_finite() && end_s.is_finite() && 0.0 <= start_s && start_s < end_s {
            Ok(Self { start_s, end_s })
        } else {
            Err(InvalidSpan { start_s, end_s })
        }
    }

    pub fn len_s(self) -> f64 {
        self.end_s - self.start_s
    }

    fn intersect(self, other: Span) -> Option<Span> {
        Span::new(self.start_s.max(other.start_s), self.end_s.min(other.end_s)).ok()
    }
}

/// Sorted, without overlaps or touching neighbours.
#[derive(Debug, Clone, Default, PartialEq, TS)]
#[ts(as = "Vec<Span>")]
pub struct Spans(Vec<Span>);

impl Serialize for Spans {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(s)
    }
}

impl<'de> Deserialize<'de> for Spans {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(Spans::union(Vec::<Span>::deserialize(d)?))
    }
}

impl From<Vec<Span>> for Spans {
    fn from(spans: Vec<Span>) -> Self {
        Spans::union(spans)
    }
}

impl From<Spans> for Vec<Span> {
    fn from(spans: Spans) -> Self {
        spans.0
    }
}

impl Spans {
    pub fn union(spans: impl IntoIterator<Item = Span>) -> Self {
        let mut spans: Vec<Span> = spans.into_iter().collect();
        spans.sort_by(|a, b| a.start_s.total_cmp(&b.start_s));
        let mut merged: Vec<Span> = Vec::with_capacity(spans.len());
        for span in spans {
            match merged.last_mut() {
                Some(last) if span.start_s <= last.end_s => last.end_s = last.end_s.max(span.end_s),
                _ => merged.push(span),
            }
        }
        Spans(merged)
    }

    pub fn intersect(&self, other: &Spans) -> Spans {
        Spans(self.0.iter().flat_map(|a| other.0.iter().filter_map(move |b| a.intersect(*b))).collect())
    }

    pub fn as_slice(&self) -> &[Span] {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn len_s(&self) -> f64 {
        self.0.iter().map(|s| s.len_s()).sum()
    }

    pub fn contains(&self, match_s: f64) -> bool {
        self.0.iter().any(|s| s.start_s <= match_s && match_s < s.end_s)
    }
}

/// What a recording keeps of its match.
#[derive(Debug, Clone, PartialEq)]
pub enum Keep {
    Whole,
    /// Only these spans. Empty means the recording goes.
    Spans(Spans),
}

/// What the user wants kept of a match whatever its age.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pins {
    pub whole_match: bool,
    pub spans: Spans,
}

/// How much of a recording a retention rule keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Whole,
    /// Markers of this importance and above, plus the pins.
    Important(Importance),
    PinsOnly,
}

impl Level {
    pub fn keep(self, markers: &[Marker], pins: &Pins) -> Keep {
        let min = match self {
            _ if pins.whole_match => return Keep::Whole,
            Level::Whole => return Keep::Whole,
            Level::Important(min) => Some(min),
            Level::PinsOnly => None,
        };
        let important = markers
            .iter()
            .filter(|m| min.is_some_and(|min| m.importance >= min))
            .filter_map(|m| Span::new(m.start_s.max(0.0), m.end_s).ok());
        Keep::Spans(Spans::union(important.chain(pins.spans.as_slice().iter().copied())))
    }
}

/// What a game keeps of its recordings as they age, and how much disk they may take. User settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct RetentionPolicy {
    /// Until this age, in days since the upload, the whole recording is kept.
    pub full_days: u32,
    /// Until this age, only the spans of `spans_importance` and above are kept, with the pins.
    pub spans_days: u32,
    pub spans_importance: Importance,
    /// Kept after `spans_days`, with the pins. `None` keeps only the pins.
    pub late_importance: Option<Importance>,
    /// Most bytes the game's folder may hold. `None` is no quota.
    pub quota_bytes: Option<u64>,
}

#[derive(Deserialize)]
struct RawPolicy {
    full_days: u32,
    spans_days: u32,
    spans_importance: Importance,
    late_importance: Option<Importance>,
    quota_bytes: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum InvalidPolicy {
    #[error("spans_days ({spans_days}) must not be shorter than full_days ({full_days})")]
    DaysOutOfOrder { full_days: u32, spans_days: u32 },
    #[error("late_importance must not keep more than spans_importance")]
    LateKeepsMore,
}

impl<'de> Deserialize<'de> for RetentionPolicy {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        RetentionPolicy::try_from(RawPolicy::deserialize(d)?).map_err(serde::de::Error::custom)
    }
}

impl TryFrom<RawPolicy> for RetentionPolicy {
    type Error = InvalidPolicy;

    fn try_from(raw: RawPolicy) -> Result<Self, Self::Error> {
        if raw.spans_days < raw.full_days {
            return Err(InvalidPolicy::DaysOutOfOrder { full_days: raw.full_days, spans_days: raw.spans_days });
        }
        if raw.late_importance.is_some_and(|late| late < raw.spans_importance) {
            return Err(InvalidPolicy::LateKeepsMore);
        }
        Ok(Self {
            full_days: raw.full_days,
            spans_days: raw.spans_days,
            spans_importance: raw.spans_importance,
            late_importance: raw.late_importance,
            quota_bytes: raw.quota_bytes,
        })
    }
}

impl RetentionPolicy {
    /// What the age rule keeps of a recording uploaded `age_s` seconds ago.
    pub fn level_at(&self, age_s: i64) -> Level {
        let days = age_s as f64 / SECONDS_PER_DAY;
        if days < f64::from(self.full_days) {
            Level::Whole
        } else if days < f64::from(self.spans_days) {
            Level::Important(self.spans_importance)
        } else {
            self.late_importance.map_or(Level::PinsOnly, Level::Important)
        }
    }

    /// Over the quota, recordings go down these levels in turn, oldest first within each.
    pub fn quota_levels(&self) -> [Level; 2] {
        [Level::Important(self.spans_importance), Level::PinsOnly]
    }
}

/// The disk quota that spans every game. User setting.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GlobalStoragePolicy {
    /// Most bytes all the games' folders may hold together, `studio.db` not counted. `None` is no quota.
    pub quota_bytes: Option<u64>,
}

pub(crate) const DOW4_RETENTION: RetentionPolicy = RetentionPolicy {
    full_days: 7,
    spans_days: 90,
    spans_importance: Importance::Medium,
    late_importance: None,
    quota_bytes: None,
};

pub(crate) const WOW_RETENTION: RetentionPolicy = DOW4_RETENTION;

pub(crate) const LOL_RETENTION: RetentionPolicy = DOW4_RETENTION;
