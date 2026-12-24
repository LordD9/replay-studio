//! Every claim an agent reads names its evidence. Grammar and rules: `knowledge/README.md`.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use studio::Game;

type Io<T> = Result<T, Box<dyn std::error::Error>>;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SourceFile {
    source: Vec<RawSource>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSource {
    id: String,
    kind: Kind,
    title: String,
    url: String,
    author: String,
    published: String,
    patch: RawPatch,
    accessed: String,
    #[serde(default)]
    note: Option<String>,
}

/// `patch = 1` for Dawn of War IV, `patch = "12.1.7"` for World of Warcraft.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum RawPatch {
    Number(u32),
    Text(String),
}

#[derive(Debug)]
struct Source {
    id: String,
    kind: Kind,
    title: String,
    url: String,
    author: String,
    published: String,
    patch: Patch,
    accessed: String,
    note: Option<String>,
}

/// A patch of one game. Dawn of War IV numbers its patches (`1`, 0 for launch), World of Warcraft versions them
/// (`12.1`, `12.1.7`). Versions compare component by component, a missing one counting as 0, so `12.1 < 12.1.5`.
#[derive(Debug, Clone)]
struct Patch(Vec<u32>);

impl Patch {
    fn parse(game: Game, text: &str) -> Result<Patch, String> {
        let parts = text
            .split('.')
            .map(|p| {
                let digits = !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
                digits.then(|| p.parse::<u32>().ok()).flatten().ok_or(format!("`{text}` is not a patch number"))
            })
            .collect::<Result<Vec<u32>, String>>()?;
        let (shape, game_shape) = match game {
            Game::Dow4 => (1..=1, "one number"),
            Game::Wow | Game::Lol => (2..=3, "major.minor or major.minor.patch"),
        };
        if !shape.contains(&parts.len()) {
            return Err(format!("`{text}` is not a {game} patch: {game_shape} expected"));
        }
        Ok(Patch(parts))
    }

    fn of_source(game: Game, raw: &RawPatch) -> Result<Patch, String> {
        match (game, raw) {
            (Game::Dow4, RawPatch::Number(n)) => Ok(Patch(vec![*n])),
            (Game::Wow | Game::Lol, RawPatch::Text(t)) => Patch::parse(game, t),
            (Game::Dow4, RawPatch::Text(t)) => Err(format!("patch = \"{t}\": {game} patches are integers")),
            (Game::Wow | Game::Lol, RawPatch::Number(n)) => {
                Err(format!("patch = {n}: {game} patches are dotted strings"))
            }
        }
    }
}

impl Ord for Patch {
    fn cmp(&self, other: &Patch) -> Ordering {
        let width = self.0.len().max(other.0.len());
        let at = |p: &Patch, i: usize| p.0.get(i).copied().unwrap_or(0);
        (0..width).map(|i| at(self, i).cmp(&at(other, i))).find(|o| o.is_ne()).unwrap_or(Ordering::Equal)
    }
}

impl PartialOrd for Patch {
    fn partial_cmp(&self, other: &Patch) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Patch {
    fn eq(&self, other: &Patch) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for Patch {}

impl fmt::Display for Patch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let parts: Vec<String> = self.0.iter().map(u32::to_string).collect();
        f.write_str(&parts.join("."))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    /// Developer or publisher: patch notes, official site, in-game text.
    Official,
    /// A site that publishes values read from the game files.
    Datamine,
    /// A named high-level player explaining a choice: guide, build order, commentary.
    Pro,
    /// One recorded competitive match.
    Match,
    Guide,
    Community,
}

#[derive(Debug)]
struct Tag {
    level: u8,
    stale_patch: Option<Patch>,
    refs: Vec<(String, Option<String>)>,
}

fn knowledge_dir(game: Game) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../knowledge").join(game.as_str())
}

fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter().enumerate().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

fn is_timestamp(s: &str) -> bool {
    let parts: Vec<&str> = s.split(':').collect();
    (2..=3).contains(&parts.len())
        && parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
        && parts[1..].iter().all(|p| p.len() == 2)
}

fn host(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let host = rest.split('/').next().unwrap_or(rest);
    host.strip_prefix("www.").unwrap_or(host)
}

fn load_sources(game: Game) -> Io<BTreeMap<String, Source>> {
    let dir = knowledge_dir(game).join("sources");
    let mut all = BTreeMap::new();
    for entry in std::fs::read_dir(&dir)? {
        let path = entry?.path();
        assert_eq!(
            path.extension().and_then(|e| e.to_str()),
            Some("toml"),
            "{}: sources/ holds only .toml",
            path.display()
        );
        let file: SourceFile =
            toml::from_str(&std::fs::read_to_string(&path)?).map_err(|e| format!("{}: {e}", path.display()))?;
        for raw in file.source {
            let at = format!("{} [{}]", path.display(), raw.id);
            let patch = Patch::of_source(game, &raw.patch).map_err(|e| format!("{at}: {e}"))?;
            let s = Source {
                id: raw.id,
                kind: raw.kind,
                title: raw.title,
                url: raw.url,
                author: raw.author,
                published: raw.published,
                patch,
                accessed: raw.accessed,
                note: raw.note,
            };
            assert!(
                !s.id.is_empty() && s.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
                "{at}: id is lowercase-kebab"
            );
            assert!(s.url.starts_with("https://") || s.url.starts_with("http://"), "{at}: url");
            assert!(is_date(&s.published) && is_date(&s.accessed), "{at}: dates are YYYY-MM-DD");
            assert!(!s.title.trim().is_empty() && !s.author.trim().is_empty(), "{at}: title and author");
            assert!(s.note.as_deref().is_none_or(|n| !n.trim().is_empty()), "{at}: empty note");
            let id = s.id.clone();
            assert!(all.insert(id, s).is_none(), "{at}: duplicate source id");
        }
    }
    Ok(all)
}

/// `[L3 med P1 | src@4:12, other]` or `[L5 low]`, with the patch written the way `game` writes it (`P12.1`).
fn parse_tag(game: Game, body: &str) -> Result<Tag, String> {
    let (head, refs) = match body.split_once('|') {
        Some((h, r)) => (h.trim(), Some(r.trim())),
        None => (body.trim(), None),
    };
    let words: Vec<&str> = head.split_whitespace().collect();
    let level = match words.first().and_then(|w| w.strip_prefix('L')).and_then(|n| n.parse::<u8>().ok()) {
        Some(n @ 1..=5) => n,
        _ => return Err(format!("level L1..L5 expected in `{head}`")),
    };
    if !matches!(words.get(1), Some(&("high" | "med" | "low"))) {
        return Err(format!("confidence high|med|low expected in `{head}`"));
    }
    let stale_patch = match words.get(2) {
        None => None,
        Some(w) => {
            let text = w.strip_prefix('P').ok_or(format!("`{w}` is not P<patch>"))?;
            Some(Patch::parse(game, text).map_err(|e| format!("`{w}`: {e}"))?)
        }
    };
    if words.len() > 3 {
        return Err(format!("unexpected words in `{head}`"));
    }
    let refs = refs
        .map(|r| {
            r.split(',')
                .map(|one| {
                    let one = one.trim();
                    match one.split_once('@') {
                        Some((id, ts)) => (id.to_owned(), Some(ts.to_owned())),
                        None => (one.to_owned(), None),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(Tag { level, stale_patch, refs })
}

fn tags_in(game: Game, line: &str) -> Vec<Result<Tag, String>> {
    let mut out = Vec::new();
    let mut rest = line;
    while let Some(start) = rest.find("[L") {
        let after = &rest[start + 1..];
        let Some(end) = after.find(']') else { break };
        let body = &after[..end];
        if body.len() > 1 && body.as_bytes()[1].is_ascii_digit() {
            out.push(parse_tag(game, body));
        }
        rest = &after[end..];
    }
    out
}

/// Bullets, numbered items and table body rows are claims. A bullet ending in `:` only introduces its children.
fn claim_lines(text: &str) -> Vec<(usize, &str)> {
    let lines: Vec<&str> = text.lines().collect();
    let is_sep = |l: &str| l.trim().starts_with('|') && l.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '));
    let mut fence = false;
    let mut out = Vec::new();
    for (i, raw) in lines.iter().enumerate() {
        let l = raw.trim();
        if l.starts_with("```") {
            fence = !fence;
            continue;
        }
        if fence || l.is_empty() || l.starts_with('#') || l.starts_with('>') {
            continue;
        }
        let bullet = l.starts_with("- ")
            || l.starts_with("* ")
            || l.split_once(". ").is_some_and(|(n, _)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
        let row = l.starts_with('|') && !is_sep(l) && !lines.get(i + 1).is_some_and(|n| is_sep(n));
        if (bullet && !l.ends_with(':')) || row {
            out.push((i + 1, l));
        }
    }
    out
}

/// The `P` marker a claim needs: the newest cited source's patch when it predates the current one, none otherwise.
fn expected_marker(cited: &[&Patch], current: &Patch) -> Option<Patch> {
    let newest = (*cited.iter().max()?).clone();
    (newest < *current).then_some(newest)
}

fn current_patch(game: Game) -> Io<Patch> {
    Ok(Patch::parse(game, game.knowledge().patch.trim_start_matches("Patch "))?)
}

#[test]
fn every_claim_names_its_evidence() {
    for game in Game::ALL {
        let sources = load_sources(game).unwrap();
        let current = current_patch(game).unwrap();
        let mut used = BTreeSet::new();
        let mut errors = Vec::new();
        let mut docs: Vec<PathBuf> = std::fs::read_dir(knowledge_dir(game))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "md"))
            .collect();
        docs.sort();
        for path in docs {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let text = std::fs::read_to_string(&path).unwrap();
            for (n, line) in claim_lines(&text) {
                let at = format!("{game}/{name}:{n}");
                let tags = tags_in(game, line);
                if tags.is_empty() {
                    errors.push(format!("{at}: claim without a [L.. ] tag: {line}"));
                }
                for tag in tags {
                    let tag = match tag {
                        Ok(t) => t,
                        Err(e) => {
                            errors.push(format!("{at}: {e}"));
                            continue;
                        }
                    };
                    let mut cited = Vec::new();
                    for (id, ts) in &tag.refs {
                        let Some(src) = sources.get(id) else {
                            errors.push(format!("{at}: unknown source `{id}`"));
                            continue;
                        };
                        used.insert(id.clone());
                        let video = ["youtube.com", "youtu.be", "twitch.tv"].contains(&host(&src.url));
                        match ts {
                            Some(ts) if !is_timestamp(ts) => errors.push(format!("{at}: `{ts}` is not m:ss")),
                            None if video => errors.push(format!("{at}: video source `{id}` needs @m:ss")),
                            _ => {}
                        }
                        cited.push(src);
                    }
                    let kinds = |k: &[Kind]| cited.iter().filter(|s| k.contains(&s.kind)).collect::<Vec<_>>();
                    let rule = match tag.level {
                        1 => {
                            let mined: BTreeSet<&str> = kinds(&[Kind::Datamine]).iter().map(|s| host(&s.url)).collect();
                            (!kinds(&[Kind::Official]).is_empty() || mined.len() > 1)
                                .then_some(())
                                .ok_or("L1 needs an official source or two datamine sites")
                        }
                        2 => (kinds(&[Kind::Match]).len() > 1).then_some(()).ok_or("L2 needs two recorded matches"),
                        3 => (!kinds(&[Kind::Pro, Kind::Match]).is_empty())
                            .then_some(())
                            .ok_or("L3 needs a pro or match source"),
                        4 => (!cited.is_empty()).then_some(()).ok_or("L4 needs a source"),
                        _ => Ok(()),
                    };
                    if let Err(e) = rule {
                        errors.push(format!("{at}: {e}"));
                    }
                    if let Some(newest) = cited.iter().map(|s| &s.patch).max() {
                        let expected = expected_marker(&cited.iter().map(|s| &s.patch).collect::<Vec<_>>(), &current);
                        if tag.stale_patch != expected {
                            errors.push(format!(
                                "{at}: newest source is from patch {newest}, so the tag needs {}",
                                expected.as_ref().map_or("no P marker".to_owned(), |p| format!("P{p}"))
                            ));
                        }
                    }
                }
            }
        }
        let unused: Vec<_> = sources.keys().filter(|id| !used.contains(*id)).collect();
        if !unused.is_empty() {
            errors.push(format!("{game}: sources never cited: {unused:?}"));
        }
        assert!(errors.is_empty(), "{} problems:\n{}", errors.len(), errors.join("\n"));
    }
}

#[test]
fn the_tag_grammar_reads_what_the_readme_shows() {
    let dow4 = |line: &str| tags_in(Game::Dow4, line).into_iter().map(Result::unwrap).collect::<Vec<Tag>>();
    let tags = dow4("- Deathmarks lost damage. [L1 high | patch-2-notes] [L3 med P1 | ml-bo@4:12, x]");
    assert_eq!(tags.len(), 2);
    assert_eq!((tags[0].level, tags[0].stale_patch.clone(), tags[0].refs.len()), (1, None, 1));
    assert_eq!((tags[1].level, tags[1].stale_patch.clone()), (3, Some(Patch(vec![1]))));
    assert_eq!(tags[1].refs, [("ml-bo".to_owned(), Some("4:12".to_owned())), ("x".to_owned(), None)]);
    assert!(tags_in(Game::Dow4, "see [Link](x) and [L5 low]").pop().unwrap().is_ok());
    assert!(tags_in(Game::Dow4, "[L6 high | a]").pop().unwrap().is_err());
    assert!(is_timestamp("1:02:03") && is_timestamp("4:12") && !is_timestamp("4:1"));
}

#[test]
fn wow_patches_compare_component_by_component() {
    let wow = |t: &str| Patch::parse(Game::Wow, t).unwrap();
    assert!(wow("12.1") < wow("12.1.5"));
    assert!(wow("12.1.5") < wow("12.1.7"));
    assert!(wow("12.1.7") < wow("12.2"));
    assert!(wow("12.1.10") > wow("12.1.9"), "10 is greater than 9, not a string compare");
    assert!(wow("12.9") < wow("12.10"));
    assert_eq!(wow("12.1"), wow("12.1.0"));
    assert_eq!(wow("12.1.7").to_string(), "12.1.7");
}

#[test]
fn a_patch_has_the_shape_of_its_game() {
    assert!(Patch::parse(Game::Dow4, "2").is_ok());
    for bad in ["12.1", "", "x", "-1", "+1"] {
        assert!(Patch::parse(Game::Dow4, bad).is_err(), "dow4 `{bad}`");
    }
    for bad in ["12", "12.1.7.1", "12..1", "12.x", "+12.1", ""] {
        assert!(Patch::parse(Game::Wow, bad).is_err(), "wow `{bad}`");
    }
    assert!(Patch::of_source(Game::Dow4, &RawPatch::Text("1".to_owned())).is_err());
    assert!(Patch::of_source(Game::Wow, &RawPatch::Number(12)).is_err());
}

#[test]
fn a_wow_claim_carries_p_only_when_its_newest_source_predates_the_current_patch() {
    let wow = |t: &str| Some(Patch::parse(Game::Wow, t).unwrap());
    let marker = |cited: &[&str]| {
        let cited: Vec<Patch> = cited.iter().map(|c| Patch::parse(Game::Wow, c).unwrap()).collect();
        expected_marker(&cited.iter().collect::<Vec<_>>(), &Patch::parse(Game::Wow, "12.1.7").unwrap())
    };
    assert_eq!(marker(&["12.1", "12.1.5"]), wow("12.1.5"));
    assert_eq!(marker(&["12.1", "12.1.7"]), None);
    assert_eq!(marker(&["12.1.7"]), None);
    assert_eq!(marker(&["12.1"]).unwrap().to_string(), "12.1");
    let tag = tags_in(Game::Wow, "- x. [L1 high P12.1 | a]").pop().unwrap().unwrap();
    assert_eq!(tag.stale_patch, wow("12.1"));
    assert!(tags_in(Game::Wow, "- x. [L1 high P12 | a]").pop().unwrap().is_err());
    assert!(tags_in(Game::Dow4, "- x. [L1 high P12.1 | a]").pop().unwrap().is_err());
}
