use std::time::Duration;

use studio::Throughput;

const MB: u64 = 1_000_000;

fn at(s: u64) -> Duration {
    Duration::from_secs(s)
}

#[test]
fn the_rate_spans_the_last_30_seconds_of_acknowledgements() {
    let mut rate = Throughput::default();
    assert_eq!(rate.bytes_per_s(), None);
    rate.record(at(100), 0);
    assert_eq!(rate.bytes_per_s(), None);
    rate.record(at(110), 80 * MB);
    rate.record(at(120), 160 * MB);
    assert_eq!(rate.bytes_per_s(), Some(8 * MB));
    assert_eq!(rate.eta_s(1000 * MB - 160 * MB), Some(105));

    rate.record(at(140), 200 * MB);
    assert_eq!(rate.bytes_per_s(), Some(4 * MB));
}

#[test]
fn a_slow_link_keeps_the_previous_acknowledgement() {
    let mut rate = Throughput::default();
    rate.record(at(0), 0);
    rate.record(at(45), 8_388_608);
    rate.record(at(90), 16_777_216);
    assert_eq!(rate.bytes_per_s(), Some(186_414));
}

#[test]
fn an_offset_that_goes_back_restarts_the_measure() {
    let mut rate = Throughput::default();
    rate.record(at(0), 0);
    rate.record(at(10), 50 * MB);
    rate.record(at(11), 0);
    assert_eq!(rate.bytes_per_s(), None);
    rate.record(at(13), 6 * MB);
    assert_eq!(rate.bytes_per_s(), Some(3 * MB));
    assert_eq!(rate.eta_s(0), Some(0));
}
