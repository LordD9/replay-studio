use agent::{FailingPart, UploadState, Uploads};
use studio::Language;

use crate::services::Report;

/// Windows cuts a tray tooltip at 127 characters.
const MAX_TOOLTIP_CHARS: usize = 127;

/// What the tray icon shows, from the last tick of the agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayState {
    Idle,
    Recording,
    Uploading,
    Error,
}

impl TrayState {
    pub fn of(report: &Report) -> Self {
        let Some(activity) = &report.activity else {
            return if report.error.is_some() { Self::Error } else { Self::Idle };
        };
        if report.error.is_some() || !activity.failures.is_empty() {
            Self::Error
        } else if activity.recording {
            Self::Recording
        } else if activity.logs_unsent > 0 || (activity.recordings_queued > 0 && !activity.game_running) {
            Self::Uploading
        } else {
            Self::Idle
        }
    }

    /// Colour of the dot drawn over the app icon, RGBA. Idle has none.
    pub fn dot(self) -> Option<[u8; 4]> {
        match self {
            Self::Idle => None,
            Self::Recording => Some([0xef, 0x44, 0x44, 0xff]),
            Self::Uploading => Some([0x6a, 0xa3, 0xff, 0xff]),
            Self::Error => Some([0xe8, 0xb0, 0x4a, 0xff]),
        }
    }
}

/// The tray's tooltip, and the menu line that says what the uploads do, with the page it opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayText {
    pub state: TrayState,
    pub tooltip: String,
    pub line: String,
    /// Window path the line opens.
    pub opens: &'static str,
}

/// Names what failed first, then what is recorded, then what the uploads do. `uploads` is `None` when the
/// queue cannot be read.
pub fn tray_text(report: &Report, uploads: Option<&Uploads>, language: Language) -> TrayText {
    let fr = language == Language::Fr;
    let state = TrayState::of(report);
    let failure = report.error.as_deref().map(|e| (None, e)).or_else(|| {
        let failure = report.activity.as_ref()?.failures.first()?;
        Some((Some(failure.part), failure.error.as_str()))
    });
    let uploads = uploads.and_then(|u| uploads_line(u, fr));
    let (line, opens) = match failure {
        Some((part, error)) => {
            let what = match (part, fr) {
                (None, false) => "Replay Studio stopped",
                (None, true) => "Replay Studio s’est arrêté",
                (Some(FailingPart::LogUpload), false) => "Uploading the match log failed",
                (Some(FailingPart::LogUpload), true) => "L’envoi du journal de partie a échoué",
                (Some(FailingPart::Recorder), false) => "Recording failed",
                (Some(FailingPart::Recorder), true) => "L’enregistrement a échoué",
                (Some(FailingPart::Queue), false) => "Uploading a recording failed",
                (Some(FailingPart::Queue), true) => "L’envoi d’un enregistrement a échoué",
            };
            let opens = if part == Some(FailingPart::Queue) { "/uploads" } else { "/settings" };
            (format!("{what}{}{error}", colon(fr)), opens)
        }
        None => (uploads.clone().unwrap_or_else(|| (if fr { "Envois" } else { "Uploads" }).to_owned()), "/uploads"),
    };
    let about = match (failure, state, uploads) {
        (Some(_), _, _) => line.clone(),
        (None, TrayState::Recording, _) => (if fr { "enregistrement en cours" } else { "recording" }).to_owned(),
        (None, _, Some(uploads)) => uploads,
        (None, _, None) => (if fr { "en attente d’une partie" } else { "waiting for a match" }).to_owned(),
    };
    TrayText { state, tooltip: shorten(&format!("Replay Studio{}{about}", colon(fr))), line, opens }
}

fn colon(fr: bool) -> &'static str {
    if fr { "\u{a0}: " } else { ": " }
}

/// `Envoi 2/2 — 12,2 / 13,3 Go — 4 min` while a job uploads: the second of two, counting the ones done
/// since the app started. `None` when nothing waits.
pub fn uploads_line(uploads: &Uploads, fr: bool) -> Option<String> {
    let queued: Vec<_> = uploads.jobs.iter().filter(|j| j.state != UploadState::Done).collect();
    let done = uploads.jobs.len() - queued.len();
    let uploading = queued.iter().enumerate().find_map(|(n, job)| match job.state {
        UploadState::Uploading { eta_s, .. } => Some((done + n + 1, job, eta_s)),
        _ => None,
    });
    if let Some((n, job, eta_s)) = uploading {
        let what = if fr { "Envoi" } else { "Upload" };
        let bytes = bytes_of(job.sent.unwrap_or(0), job.size, fr);
        let eta = eta_s.map(|s| format!(" — {}", duration(s))).unwrap_or_default();
        return Some(format!("{what} {n}/{} — {bytes}{eta}", uploads.jobs.len()));
    }
    let waiting = queued.len();
    if waiting == 0 {
        return None;
    }
    Some(match (uploads.paused, fr, waiting) {
        (true, false, _) => format!("Uploads paused — {waiting} waiting"),
        (true, true, _) => format!("Envois en pause — {waiting} en attente"),
        (false, false, 1) => "1 upload waits for the game to close".to_owned(),
        (false, false, _) => format!("{waiting} uploads wait for the game to close"),
        (false, true, 1) => "1 envoi attend la fermeture du jeu".to_owned(),
        (false, true, _) => format!("{waiting} envois attendent la fermeture du jeu"),
    })
}

/// `12,2 / 13,3 Go`: both in the unit of `size`, decimal like disks count, one decimal at most.
fn bytes_of(sent: u64, size: u64, fr: bool) -> String {
    let (scale, unit) = match size {
        1_000_000_000.. => (1e9, if fr { "Go" } else { "GB" }),
        1_000_000.. => (1e6, if fr { "Mo" } else { "MB" }),
        1_000.. => (1e3, if fr { "ko" } else { "kB" }),
        _ => (1.0, if fr { "o" } else { "B" }),
    };
    let number = |bytes: u64| {
        let text = format!("{:.1}", bytes as f64 / scale);
        let text = text.strip_suffix(".0").unwrap_or(&text).to_owned();
        if fr { text.replace('.', ",") } else { text }
    };
    format!("{} / {} {unit}", number(sent), number(size))
}

/// `45 s`, `4 min`, `1 h 05`.
fn duration(seconds: u64) -> String {
    match seconds {
        0..60 => format!("{seconds} s"),
        60..3600 => format!("{} min", seconds.div_ceil(60)),
        _ => format!("{} h {:02}", seconds / 3600, seconds % 3600 / 60),
    }
}

fn shorten(text: &str) -> String {
    if text.chars().count() <= MAX_TOOLTIP_CHARS {
        return text.to_owned();
    }
    let mut short: String = text.chars().take(MAX_TOOLTIP_CHARS - 1).collect();
    short.push('…');
    short
}

/// Draws the state dot in the bottom right quarter of a square RGBA icon, with a dark ring so it shows on
/// light and dark taskbars.
pub fn with_dot(rgba: &[u8], size: u32, state: TrayState) -> Vec<u8> {
    let mut out = rgba.to_vec();
    let Some(colour) = state.dot() else {
        return out;
    };
    let size_f = size as f32;
    let (cx, cy, radius, ring) = (size_f * 0.74, size_f * 0.74, size_f * 0.24, size_f * 0.06);
    for y in 0..size {
        for x in 0..size {
            let distance = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
            let pixel = if distance <= radius - ring {
                colour
            } else if distance <= radius {
                [0x0f, 0x12, 0x18, 0xff]
            } else {
                continue;
            };
            let at = ((y * size + x) * 4) as usize;
            if let Some(dst) = out.get_mut(at..at + 4) {
                dst.copy_from_slice(&pixel);
            }
        }
    }
    out
}
