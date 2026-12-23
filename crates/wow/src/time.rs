use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A log timestamp, `M/D/YYYY HH:MM:SS.ffff`: the player's local time, with no zone. Kept as milliseconds since
/// 1970-01-01T00:00:00 read as if it were UTC, so that differences are exact and nothing depends on the host.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WallClock(i64);

impl WallClock {
    pub(crate) fn parse(ts: &str) -> Option<Self> {
        let (date, time) = ts.split_once(' ')?;
        let mut d = date.split('/');
        let (month, day, year): (i64, i64, i64) =
            (d.next()?.parse().ok()?, d.next()?.parse().ok()?, d.next()?.parse().ok()?);
        let (hms, frac) = time.split_once('.').unwrap_or((time, ""));
        let mut t = hms.split(':');
        let (h, m, s): (i64, i64, i64) = (t.next()?.parse().ok()?, t.next()?.parse().ok()?, t.next()?.parse().ok()?);
        if d.next().is_some() || t.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
            return None;
        }
        if h > 23 || m > 59 || s > 60 || !frac.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let millis = frac.bytes().chain(*b"000").take(3).fold(0, |acc, b| acc * 10 + i64::from(b - b'0'));
        let days = days_from_civil(year, month, day);
        Some(WallClock(((days * 24 + h) * 60 + m) * 60_000 + s * 1000 + millis))
    }

    pub fn as_millis(self) -> i64 {
        self.0
    }

    /// `YYYY-MM-DDTHH:mm:ss`, the shape of `MatchSummary::started_at`.
    pub fn iso(self) -> String {
        let secs = self.0.div_euclid(1000);
        let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
        let (y, m, d) = civil_from_days(days);
        format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}", rem / 3600, rem % 3600 / 60, rem % 60)
    }
}

impl Serialize for WallClock {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.iso())
    }
}

/// Reads what `iso` wrote. The log's milliseconds are not in that text, so a clock read back is the stored second.
impl<'de> Deserialize<'de> for WallClock {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let text = String::deserialize(d)?;
        let (date, time) = text.split_once('T').unwrap_or_default();
        let (year, rest) = date.split_once('-').unwrap_or_default();
        let (month, day) = rest.split_once('-').unwrap_or_default();
        WallClock::parse(&format!("{month}/{day}/{year} {time}"))
            .ok_or_else(|| serde::de::Error::custom(format!("{text:?} is not a `YYYY-MM-DDTHH:mm:ss` time")))
    }
}

/// Howard Hinnant's `days_from_civil`: days since 1970-01-01 of a proleptic Gregorian date.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_log_timestamp_and_prints_it_back() {
        let t = WallClock::parse("8/19/2026 20:00:50.7062").unwrap();
        assert_eq!(t.iso(), "2026-08-19T20:00:50");
        let later = WallClock::parse("8/19/2026 20:21:28.1972").unwrap();
        assert_eq!(later.as_millis() - t.as_millis(), 1_237_491);
    }

    #[test]
    fn reads_back_what_it_writes_to_the_second() {
        let t = WallClock::parse("8/19/2026 20:00:50.7062").unwrap();
        let back: WallClock = serde_json::from_str(&serde_json::to_string(&t).unwrap()).unwrap();
        assert_eq!(back.iso(), "2026-08-19T20:00:50");
        assert_eq!(back.as_millis(), t.as_millis() - 706);
        assert!(serde_json::from_str::<WallClock>("\"yesterday\"").is_err());
    }

    #[test]
    fn a_day_boundary_and_a_leap_day_are_exact() {
        let a = WallClock::parse("2/28/2028 23:59:59.0000").unwrap();
        let b = WallClock::parse("3/1/2028 0:00:01.0000").unwrap();
        assert_eq!(b.as_millis() - a.as_millis(), 86_400_000 + 2000);
        assert_eq!(WallClock::parse("2/29/2028 12:00:00.5").unwrap().iso(), "2028-02-29T12:00:00");
    }

    #[test]
    fn rejects_what_is_not_a_timestamp() {
        for bad in
            ["", "garbage", "13/1/2026 10:00:00.0000", "8/19/2026 25:00:00.0000", "8/19/2026 10:00", "8/19 10:00:00.0"]
        {
            assert_eq!(WallClock::parse(bad), None, "{bad}");
        }
    }
}
