//! A run in the second the search starts in is a previous run once that second
//! has begun, so a start time with a fraction of a second must not skip it.

#![cfg(feature = "chrono")]

use chrono::{DateTime, TimeDelta, Utc};
use chrono_tz::Europe::Paris;
use chrono_tz::Tz;
use croner::Cron;

fn cron(pattern: &str) -> Cron {
    pattern.parse().unwrap()
}

fn utc(text: &str) -> DateTime<Utc> {
    text.parse().unwrap()
}

/// Paris repeats 02:00 to 03:00 on 2024-10-27, at 01:00 UTC.
fn paris(text: &str) -> DateTime<Tz> {
    utc(text).with_timezone(&Paris)
}

#[test]
fn previous_returns_the_run_in_the_second_the_search_starts_in() {
    let daily = cron("0 12 * * *");
    let noon = utc("2024-06-15T12:00:00Z");

    for nanos in [1, 500_000_000, 999_999_999] {
        let now = noon + TimeDelta::nanoseconds(nanos);
        assert_eq!(daily.find_previous_occurrence(&now, false).unwrap(), noon);
        assert_eq!(daily.iter_before(now).next(), Some(noon));
    }
}

#[test]
fn previous_still_excludes_a_start_on_the_whole_second() {
    let daily = cron("0 12 * * *");
    assert_eq!(
        daily
            .find_previous_occurrence(&utc("2024-06-15T12:00:00Z"), false)
            .unwrap(),
        utc("2024-06-14T12:00:00Z")
    );
}

#[test]
fn previous_reads_the_fraction_on_both_passes_of_a_repeated_hour() {
    let half_hourly = cron("*/30 * * * *");
    let half = TimeDelta::milliseconds(500);

    for (run, before) in [
        ("2024-10-27T00:30:00Z", "2024-10-27T00:00:00Z"),
        ("2024-10-27T01:30:00Z", "2024-10-27T01:00:00Z"),
    ] {
        let run = paris(run);
        assert_eq!(
            half_hourly
                .find_previous_occurrence(&(run + half), false)
                .unwrap(),
            run
        );
        assert_eq!(
            half_hourly.find_previous_occurrence(&run, false).unwrap(),
            paris(before)
        );
    }
}
