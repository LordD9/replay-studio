use crate::services::Report;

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

    pub fn tooltip(self) -> &'static str {
        match self {
            Self::Idle => "Replay Studio: waiting for a match",
            Self::Recording => "Replay Studio: recording",
            Self::Uploading => "Replay Studio: uploading",
            Self::Error => "Replay Studio: something failed, open Settings for details",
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
