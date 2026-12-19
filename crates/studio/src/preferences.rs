use serde::{Deserialize, Deserializer, Serialize};
use ts_rs::TS;

/// The language of the player's UI, and so of the coaching written for them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum Language {
    #[default]
    En,
    Fr,
}

/// Where the game's minimap sits in the player's recordings, in percent of the video frame (0 to 100,
/// origin top left, like the coaching annotations). It moves with the HUD Scale and the aspect ratio.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct MinimapBox {
    left: f64,
    top: f64,
    width: f64,
    height: f64,
}

#[derive(Deserialize)]
struct RawMinimapBox {
    left: f64,
    top: f64,
    width: f64,
    height: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum InvalidMinimapBox {
    #[error("the minimap box needs finite numbers")]
    NotFinite,
    #[error("the minimap box must start inside the frame: left and top are 0 or more")]
    StartsOutside,
    #[error("the minimap box needs a width and a height above 0")]
    Empty,
    #[error("the minimap box must stay inside the frame: left + width and top + height are 100 or less")]
    EndsOutside,
}

impl MinimapBox {
    pub fn new(left: f64, top: f64, width: f64, height: f64) -> Result<Self, InvalidMinimapBox> {
        if ![left, top, width, height].iter().all(|v| v.is_finite()) {
            return Err(InvalidMinimapBox::NotFinite);
        }
        if left < 0.0 || top < 0.0 {
            return Err(InvalidMinimapBox::StartsOutside);
        }
        if width <= 0.0 || height <= 0.0 {
            return Err(InvalidMinimapBox::Empty);
        }
        if left + width > 100.0 || top + height > 100.0 {
            return Err(InvalidMinimapBox::EndsOutside);
        }
        Ok(Self { left, top, width, height })
    }

    pub fn left(&self) -> f64 {
        self.left
    }

    pub fn top(&self) -> f64 {
        self.top
    }

    pub fn width(&self) -> f64 {
        self.width
    }

    pub fn height(&self) -> f64 {
        self.height
    }
}

impl<'de> Deserialize<'de> for MinimapBox {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        MinimapBox::try_from(RawMinimapBox::deserialize(d)?).map_err(serde::de::Error::custom)
    }
}

impl TryFrom<RawMinimapBox> for MinimapBox {
    type Error = InvalidMinimapBox;

    fn try_from(raw: RawMinimapBox) -> Result<Self, Self::Error> {
        Self::new(raw.left, raw.top, raw.width, raw.height)
    }
}

/// Settings of the whole server, shared by the web UI and the MCP agents.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Preferences {
    pub language: Language,
    /// Where `get_frames` crops the minimap. `None` is the built-in default: a square of 0.4 screen heights
    /// at the bottom left, measured at the Medium HUD Scale.
    #[serde(default)]
    pub minimap: Option<MinimapBox>,
}
