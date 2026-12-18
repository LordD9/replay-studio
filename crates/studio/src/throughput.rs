use std::collections::VecDeque;
use std::time::Duration;

/// How far back the rate looks. An 8 MiB chunk takes 45 s at 1.5 Mbit/s, so the rate spans at least
/// two acknowledgements on a slow link and many on a fast one.
const WINDOW: Duration = Duration::from_secs(30);

/// Bytes per second of a transfer, from the offsets acknowledged over the last [`WINDOW`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Throughput {
    samples: VecDeque<(Duration, u64)>,
}

impl Throughput {
    /// `at` counts from any fixed origin. An offset or a time that goes back restarts the measure.
    pub fn record(&mut self, at: Duration, offset: u64) {
        if self.samples.back().is_some_and(|&(t, o)| at < t || offset < o) {
            self.samples.clear();
        }
        self.samples.push_back((at, offset));
        while self.samples.get(1).is_some_and(|&(t, _)| at.saturating_sub(t) >= WINDOW) {
            self.samples.pop_front();
        }
    }

    /// `None` until two samples are apart in time.
    pub fn bytes_per_s(&self) -> Option<u64> {
        let (&(t0, o0), &(t1, o1)) = (self.samples.front()?, self.samples.back()?);
        let secs = t1.saturating_sub(t0).as_secs_f64();
        if secs <= 0.0 {
            return None;
        }
        Some(((o1 - o0) as f64 / secs).round() as u64)
    }

    /// Whole seconds to send `remaining` bytes at the current rate, rounded up.
    pub fn eta_s(&self, remaining: u64) -> Option<u64> {
        let rate = self.bytes_per_s().filter(|&r| r > 0)?;
        Some(remaining.div_ceil(rate))
    }
}
