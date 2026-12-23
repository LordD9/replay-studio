use crate::fields::Fields;
use crate::parse::{EndLine, Key};
use crate::time::WallClock;

/// The most a single line may hold. A longer one is not a log line, and is dropped.
const MAX_LINE_BYTES: usize = 1 << 20;
/// Zone and map lines kept for the next key. A player crossing many maps before a key keeps the latest.
const MAX_PLACE_LINES: usize = 16;
/// A timestamp, `M/D/YYYY HH:MM:SS.ffff`, is far shorter than this, so the two spaces after it are within it.
const TIMESTAMP_SEARCH_BYTES: usize = 40;

/// What a log holds, as the agent sees it grow.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cut {
    /// A key begins. Not sent again for a reconnect into the same key.
    Started { at: WallClock },
    /// A key is over. `log` is a log of its own: the header, the lines of the key, and everything the parser reads a
    /// run from, so `parse` returns exactly one run for it.
    Ended { log: Vec<u8>, how: KeyEnd, truncated: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyEnd {
    /// The game wrote its `CHALLENGE_MODE_END`.
    Ended,
    /// Another key started first, or the log ended. The parser reads the key as abandoned.
    Abandoned,
}

#[derive(Debug)]
struct Open {
    key: Key,
    log: Vec<u8>,
    truncated: bool,
}

/// What precedes a key and decides how it reads: the `COMBAT_LOG_VERSION` line with the zone and map lines after it,
/// and the all-zero `CHALLENGE_MODE_END` the game writes when a key begins. Without that end the parser calls the key
/// mid-key (`LogStart::MidKey`).
#[derive(Debug, Default)]
struct Prelude {
    header: Vec<u8>,
    places: Vec<Vec<u8>>,
    reset: Vec<u8>,
}

impl Prelude {
    fn header(&mut self, line: &[u8]) {
        *self = Prelude { header: line.to_vec(), ..Prelude::default() };
    }

    fn place(&mut self, line: &[u8]) {
        if self.places.len() == MAX_PLACE_LINES {
            self.places.remove(0);
        }
        self.places.push(line.to_vec());
    }

    /// The lines that open a key, and forgets the reset: it belongs to the one start that follows it.
    fn take(&mut self) -> Vec<u8> {
        let mut lines = self.header.clone();
        for place in &self.places {
            lines.extend_from_slice(place);
        }
        lines.append(&mut self.reset);
        lines
    }
}

/// Cuts a `WoWCombatLog` into Mythic+ keys as the game appends to it, holding no more than the key in progress. Raid,
/// open world and everything else between keys is never kept.
///
/// A key runs from the `COMBAT_LOG_VERSION` header before its `CHALLENGE_MODE_START` to its `CHALLENGE_MODE_END`. A
/// reconnect inside it (headers and a repeated start of the same key) belongs to it, as it does for the parser.
#[derive(Debug)]
pub struct KeyCutter {
    max_key_bytes: usize,
    /// The start of a line whose end has not been written yet.
    partial: Vec<u8>,
    /// Inside a line longer than `MAX_LINE_BYTES`: drop up to its end.
    skipping: bool,
    prelude: Prelude,
    open: Option<Open>,
}

impl KeyCutter {
    /// A key longer than `max_key_bytes` keeps its structural lines (headers, starts, ends) and drops the combat
    /// lines past that size, and its `Cut::Ended` says `truncated`.
    pub fn new(max_key_bytes: usize) -> Self {
        Self { max_key_bytes, partial: Vec::new(), skipping: false, prelude: Prelude::default(), open: None }
    }

    /// A key is in progress.
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Feeds the bytes the game appended. Chunks may cut a line anywhere.
    pub fn push(&mut self, mut chunk: &[u8]) -> Vec<Cut> {
        let mut cuts = Vec::new();
        while let Some(i) = chunk.iter().position(|&b| b == b'\n') {
            let (line, rest) = chunk.split_at(i + 1);
            chunk = rest;
            if std::mem::take(&mut self.skipping) {
                continue;
            }
            if self.partial.is_empty() {
                self.line(line, &mut cuts);
            } else {
                self.partial.extend_from_slice(line);
                let whole = std::mem::take(&mut self.partial);
                self.line(&whole, &mut cuts);
            }
        }
        if !self.skipping {
            if self.partial.len() + chunk.len() > MAX_LINE_BYTES {
                self.partial.clear();
                self.skipping = true;
            } else {
                self.partial.extend_from_slice(chunk);
            }
        }
        cuts
    }

    /// The log is over (the game closed, or a new log replaced it): a key still open is abandoned, and the cutter
    /// starts afresh.
    pub fn end_of_log(&mut self) -> Option<Cut> {
        let open = self.open.take();
        *self = Self::new(self.max_key_bytes);
        open.map(|o| o.cut(KeyEnd::Abandoned))
    }

    fn line(&mut self, line: &[u8], cuts: &mut Vec<Cut>) {
        let body = line.strip_suffix(b"\n").unwrap_or(line);
        let body = body.strip_suffix(b"\r").unwrap_or(body);
        let Some((ts, rest)) = split_timestamp(body) else {
            return self.combat_line(line);
        };
        let event = rest.split(|&b| b == b',').next().unwrap_or(rest);
        match event {
            b"COMBAT_LOG_VERSION" => {
                self.prelude.header(line);
                self.structural_line(line);
            }
            b"ZONE_CHANGE" | b"MAP_CHANGE" => {
                self.prelude.place(line);
                self.structural_line(line);
            }
            b"CHALLENGE_MODE_START" => self.start(ts, rest, line, cuts),
            b"CHALLENGE_MODE_END" => self.end(rest, line, cuts),
            _ => self.combat_line(line),
        }
    }

    fn start(&mut self, ts: &[u8], rest: &[u8], line: &[u8], cuts: &mut Vec<Cut>) {
        let (Ok(ts), Ok(rest)) = (std::str::from_utf8(ts), std::str::from_utf8(rest)) else {
            return self.combat_line(line);
        };
        let fields: Vec<&str> = Fields::new(rest).collect();
        let (Some(key), Some(at)) = (Key::from_start(&fields), WallClock::parse(ts)) else {
            return self.combat_line(line);
        };
        match &mut self.open {
            Some(open) if open.key == key => {
                self.prelude.reset.clear();
                open.log.extend_from_slice(line);
            }
            _ => {
                if let Some(old) = self.open.take() {
                    cuts.push(old.cut(KeyEnd::Abandoned));
                }
                let mut log = self.prelude.take();
                log.extend_from_slice(line);
                self.open = Some(Open { key, log, truncated: false });
                cuts.push(Cut::Started { at });
            }
        }
    }

    fn end(&mut self, rest: &[u8], line: &[u8], cuts: &mut Vec<Cut>) {
        let Some(end) =
            std::str::from_utf8(rest).ok().and_then(|r| EndLine::parse(&Fields::new(r).collect::<Vec<_>>()))
        else {
            return self.combat_line(line);
        };
        if end.is_reset() {
            self.prelude.reset = line.to_vec();
            return self.structural_line(line);
        }
        match self.open.take_if(|o| o.key.map_id() == end.map_id) {
            Some(mut open) => {
                open.log.extend_from_slice(line);
                cuts.push(open.cut(KeyEnd::Ended));
            }
            None => self.structural_line(line),
        }
    }

    /// A line the key needs whatever its size: appended even past the key's size limit.
    fn structural_line(&mut self, line: &[u8]) {
        if let Some(open) = &mut self.open {
            open.log.extend_from_slice(line);
        }
    }

    fn combat_line(&mut self, line: &[u8]) {
        let Some(open) = &mut self.open else { return };
        if open.log.len() + line.len() > self.max_key_bytes {
            open.truncated = true;
        } else {
            open.log.extend_from_slice(line);
        }
    }
}

impl Open {
    fn cut(self, how: KeyEnd) -> Cut {
        Cut::Ended { log: self.log, how, truncated: self.truncated }
    }
}

/// `ts` and the text after the two spaces that follow it.
fn split_timestamp(line: &[u8]) -> Option<(&[u8], &[u8])> {
    let head = &line[..line.len().min(TIMESTAMP_SEARCH_BYTES)];
    let at = head.windows(2).position(|w| w == b"  ")?;
    Some((&line[..at], &line[at + 2..]))
}
