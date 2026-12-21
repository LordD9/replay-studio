//! What the review's prose may not contain, as far as a program can tell: times written as seconds, and
//! *vous* in a French review. A refusal gets the same one retry as any other invalid answer.

use studio::{Annotation, Coaching, Diagram, Language, TacticalDiagram};

/// More refusals than this are summarised, so the retry prompt stays short.
const MAX_REPORTED: usize = 6;

/// The first minute ends here: a bare count of seconds above it is a time that should be `m:ss`.
const LAST_SECOND_OF_A_MINUTE: u64 = 59;

/// Refuses the answer's prose when it holds decimal seconds or seconds above 59, and, in French, *vous*, *vos*
/// or *votre*. The reason lists where, so the model can fix each place.
pub(super) fn check(coaching: &Coaching, language: Language) -> Result<(), String> {
    let mut refusals = Vec::new();
    for (place, text) in texts(coaching) {
        if let Some(cited) = seconds_cited(text) {
            refusals.push(format!(
                "{place} writes \"{cited}\": write match times as m:ss, for example 13:36, never as seconds"
            ));
        }
        if language == Language::Fr
            && let Some(word) = vous_form(text)
        {
            refusals.push(format!(
                "{place} says \"{word}\": a French review speaks to the player as tu, never vous, vos or votre"
            ));
        }
    }
    match refusals.len() {
        0 => Ok(()),
        n if n <= MAX_REPORTED => Err(refusals.join("; ")),
        n => Err(format!("{}; and {} more", refusals[..MAX_REPORTED].join("; "), n - MAX_REPORTED)),
    }
}

/// Every string of the review a person reads, with where it sits.
fn texts(coaching: &Coaching) -> Vec<(String, &str)> {
    let mut out = vec![("summary".to_owned(), coaching.summary.as_str())];
    for (i, chapter) in coaching.chapters.iter().enumerate() {
        out.push((format!("chapter {i} title"), chapter.title.as_str()));
        out.push((format!("chapter {i} note"), chapter.note.as_str()));
        for (j, annotation) in chapter.annotations.iter().enumerate() {
            let text = match annotation {
                Annotation::Arrow { label, .. } | Annotation::Circle { label, .. } | Annotation::Rect { label, .. } => {
                    label.as_deref()
                }
                Annotation::Label { text, .. } => Some(text.as_str()),
            };
            if let Some(text) = text {
                out.push((format!("chapter {i} annotation {j} label"), text));
            }
        }
    }
    for (i, diagram) in coaching.diagrams.iter().enumerate() {
        match diagram {
            Diagram::Tactical(d) => tactical_texts(i, d, &mut out),
            Diagram::Svg(d) => out.push((format!("diagram {i} title"), d.title.as_str())),
        }
    }
    out
}

fn tactical_texts<'a>(i: usize, diagram: &'a TacticalDiagram, out: &mut Vec<(String, &'a str)>) {
    out.push((format!("diagram {i} title"), diagram.title.as_str()));
    for (j, zone) in diagram.zones.iter().enumerate() {
        out.push((format!("diagram {i} zone {j} label"), zone.label.as_str()));
    }
    for (j, group) in diagram.groups.iter().enumerate() {
        out.push((format!("diagram {i} group {j} label"), group.label.as_str()));
    }
    for (j, note) in diagram.notes.iter().enumerate() {
        out.push((format!("diagram {i} note {j}"), note.as_str()));
    }
}

/// The first number written as seconds that should be `m:ss`: a decimal, or a whole number above 59, followed
/// by `s`, with at most one space (plain, no-break or narrow no-break) between them.
fn seconds_cited(text: &str) -> Option<&str> {
    let bytes = text.as_bytes();
    let digits_at = |from: usize| bytes.iter().skip(from).take_while(|b| b.is_ascii_digit()).count();
    let mut at = 0;
    while at < bytes.len() {
        let whole_len = digits_at(at);
        if whole_len == 0 {
            at += 1;
            continue;
        }
        let start = at;
        at += whole_len;
        let whole: u64 = text.get(start..at)?.parse().unwrap_or(u64::MAX);
        let mut decimal = false;
        if matches!(bytes.get(at), Some(b'.' | b',')) && digits_at(at + 1) > 0 {
            decimal = true;
            at += 1 + digits_at(at + 1);
        }
        let after = text.get(at..)?;
        let unit = after.strip_prefix([' ', '\u{a0}', '\u{202f}']).unwrap_or(after);
        if let Some(tail) = unit.strip_prefix('s') {
            let boundary = tail.chars().next().is_none_or(|n| !n.is_alphanumeric());
            if boundary && (decimal || whole > LAST_SECOND_OF_A_MINUTE) {
                return text.get(start..text.len() - tail.len());
            }
        }
    }
    None
}

/// The first word of the text that is a form of *vous*: `vous`, `vos` or `votre`, in any case.
fn vous_form(text: &str) -> Option<&str> {
    text.split(|c: char| !c.is_alphabetic())
        .find(|word| ["vous", "vos", "votre"].iter().any(|form| word.eq_ignore_ascii_case(form)))
}
