use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use ts_rs::TS;

use crate::Game;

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

/// An opaque colour, written as lowercase `#rrggbb` in JSON, in the `<input type="color">` of the web UI and
/// in what `get_frames` tells the coach.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("a colour is a `#` and six lowercase hexadecimal digits, like #1a2b3c")]
pub struct InvalidRgb;

impl FromStr for Rgb {
    type Err = InvalidRgb;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let digits = text.strip_prefix('#').ok_or(InvalidRgb)?;
        if digits.len() != 6 || !digits.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c)) {
            return Err(InvalidRgb);
        }
        let channel = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).map_err(|_| InvalidRgb);
        Ok(Self { r: channel(0)?, g: channel(2)?, b: channel(4)? })
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

impl Serialize for Rgb {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Rgb {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d)?.parse().map_err(serde::de::Error::custom)
    }
}

/// The team colours the player fixed in the game's options, as they show on the minimap: the game gives the
/// player their own, then up to two allies and up to three enemies, whatever the match format. The server
/// picks the ones a match uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MinimapColours {
    #[ts(type = "string")]
    pub you: Rgb,
    #[ts(type = "[string, string]")]
    pub allies: [Rgb; 2],
    #[ts(type = "[string, string, string]")]
    pub enemies: [Rgb; 3],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("at least one game must be enabled")]
pub struct NoGames;

/// The games the player uses, sorted and without duplicates. Never empty, so the UI always has a game to
/// show. Written as a JSON array of game ids.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Vec<Game>", into = "Vec<Game>")]
pub struct EnabledGames(Vec<Game>);

impl EnabledGames {
    pub fn new(mut games: Vec<Game>) -> Result<Self, NoGames> {
        games.sort();
        games.dedup();
        if games.is_empty() { Err(NoGames) } else { Ok(Self(games)) }
    }

    pub fn as_slice(&self) -> &[Game] {
        &self.0
    }

    pub fn contains(&self, game: Game) -> bool {
        self.0.contains(&game)
    }

    /// Every game of `self` and of `other`.
    pub fn union(&self, other: &Self) -> Self {
        let mut games = self.0.clone();
        games.extend_from_slice(&other.0);
        games.sort();
        games.dedup();
        Self(games)
    }
}

/// Dawn of War IV, the game the Studio started with, so a server that stored nothing keeps showing it.
impl Default for EnabledGames {
    fn default() -> Self {
        Self(vec![Game::Dow4])
    }
}

impl TryFrom<Vec<Game>> for EnabledGames {
    type Error = NoGames;

    fn try_from(games: Vec<Game>) -> Result<Self, NoGames> {
        Self::new(games)
    }
}

impl From<EnabledGames> for Vec<Game> {
    fn from(games: EnabledGames) -> Self {
        games.0
    }
}

/// A colour the UI wears, chosen from a closed set of palettes. Each is a pair of colours defined once in
/// `ui/src/theme/tokens.css`, with the same name.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum Accent {
    #[default]
    Pink,
    Gold,
    Blue,
    Green,
    Red,
    Violet,
}

/// The look of the whole UI, chosen from a closed set. Each is a `[data-theme]` block of `ui/src/theme/tokens.css`,
/// with the same name, that redefines the surfaces, text and accent palettes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export)]
pub enum Theme {
    #[default]
    Neon,
    /// Frosted glass over the neon palettes. The blur is a stylesheet concern, at desktop widths only.
    Glass,
    Grimdark,
    HighFantasy,
    /// Parchment-light surfaces with cherry-blossom pink, the girly one.
    Sakura,
}

/// The accent the player chose for each game. A game with no entry wears the default, `Pink`, and an entry
/// that says `Pink` is the same as none, so equal choices are equal values.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "BTreeMap<Game, Accent>", into = "BTreeMap<Game, Accent>")]
pub struct Accents(BTreeMap<Game, Accent>);

impl Accents {
    pub fn get(&self, game: Game) -> Accent {
        self.0.get(&game).copied().unwrap_or_default()
    }

    /// These accents with `game` set to `accent`.
    #[must_use]
    pub fn with(mut self, game: Game, accent: Accent) -> Self {
        if accent == Accent::default() {
            self.0.remove(&game);
        } else {
            self.0.insert(game, accent);
        }
        self
    }

    pub fn is_default(&self) -> bool {
        self.0.is_empty()
    }
}

impl From<BTreeMap<Game, Accent>> for Accents {
    fn from(mut chosen: BTreeMap<Game, Accent>) -> Self {
        chosen.retain(|_, accent| *accent != Accent::default());
        Self(chosen)
    }
}

impl From<Accents> for BTreeMap<Game, Accent> {
    fn from(accents: Accents) -> Self {
        accents.0
    }
}

/// Settings of the whole server, shared by the web UI and the MCP agents.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Preferences {
    pub language: Language,
    /// Where `get_frames` crops the minimap. `None` is the built-in default: a square of 0.4 screen heights
    /// at the bottom left, measured at the Medium HUD Scale.
    #[serde(default)]
    pub minimap: Option<MinimapBox>,
    /// The colours of the player, their allies and their enemies on the minimap, told to the coach by
    /// `get_frames`. `None` means the player has not said.
    #[serde(default)]
    pub minimap_colours: Option<MinimapColours>,
    /// The games the UI shows. The Windows app adds the games enabled on its PC, never removes one.
    #[serde(default)]
    #[ts(as = "Vec<Game>")]
    pub games: EnabledGames,
    /// The accent colour of each game. A game with no entry is `Pink`, so a server that stored nothing keeps
    /// the colour the Studio started with.
    #[serde(default)]
    #[ts(as = "BTreeMap<Game, Accent>")]
    pub accents: Accents,
    /// The theme of the whole UI. A server that stored nothing wears `Glass`, the look the Studio started with.
    #[serde(default)]
    pub theme: Theme,
}
