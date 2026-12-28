// OCPS Compliance Test Suite
//
// This file contains a separate test suite for verifying compliance
// with the Open Cron Pattern Specification (OCPS) 1.4 draft.
//
// Specification Reference: github.com/open-source-cron/ocsp
//
// Each module in this suite corresponds to a specific version of the OCPS,
// allowing for targeted testing of features as they were introduced.

#![cfg(any(feature = "chrono", feature = "jiff"))]

use croner::parser::CronParser;
use croner::Cron;
use std::str::FromStr;

/// Helper function to parse with a specific configuration.
fn custom_parse(pattern: &str, dom_and_dow: bool) -> Result<Cron, croner::errors::CronError> {
    CronParser::builder()
        .dom_and_dow(dom_and_dow)
        .build()
        .parse(pattern)
}

#[cfg(test)]
mod ocps_1_0_tests {
    use super::*;

    #[test]
    fn test_5_field_baseline() {
        assert!(
            Cron::from_str("15 10 1 10 *").is_ok(),
            "Should parse a 5-field pattern."
        );
    }

    #[test]
    fn test_special_chars_wildcard_list_range_step() {
        assert!(
            Cron::from_str("*/15 0-4,8-12 * JAN-MAR,DEC MON-FRI").is_ok(),
            "Should handle *, /, -, and , correctly."
        );
    }

    #[cfg(feature = "chrono")]
    #[test]
    fn chrono_test_logical_or_for_date_fields() {
        use chrono::{Local, TimeZone};

        let cron = Cron::from_str("0 12 1 * MON").unwrap();
        let first_of_month = Local.with_ymd_and_hms(2025, 7, 1, 12, 0, 0).unwrap();
        let a_monday = Local.with_ymd_and_hms(2025, 7, 14, 12, 0, 0).unwrap();

        assert!(cron.is_time_matching(&first_of_month).unwrap());
        assert!(cron.is_time_matching(&a_monday).unwrap());
    }

    #[cfg(feature = "jiff")]
    #[test]
    fn jiff_test_logical_or_for_date_fields() {
        use jiff::civil::date;

        let cron = Cron::from_str("0 12 1 * MON").unwrap();
        let first_of_month: jiff::civil::DateTime = date(2025, 7, 1).at(12, 0, 0, 0);
        let a_monday: jiff::civil::DateTime = date(2025, 7, 14).at(12, 0, 0, 0);

        assert!(cron.is_time_matching(&first_of_month).unwrap());
        assert!(cron.is_time_matching(&a_monday).unwrap());
    }

    #[test]
    fn test_wildcard_inside_list() {
        // A wildcard may be one entry of a list, and covers the whole field.
        assert!(Cron::from_str("*,5 * * * *").is_ok());
        assert!(Cron::from_str("1-30,* * * * *").is_ok());
        // Every entry is still validated.
        assert!(Cron::from_str("*,*,61 * * * *").is_err());
    }

    #[cfg(feature = "chrono")]
    #[test]
    fn chrono_test_leading_wildcard_in_day_list_is_unrestricted() {
        use chrono::{NaiveDate, Timelike};

        let at = |d: u32| {
            NaiveDate::from_ymd_opt(2025, 10, d)
                .unwrap()
                .and_hms_opt(12, 0, 0)
                .unwrap()
        };
        let (first, monday, tuesday) = (at(1), at(6), at(7));

        let cron = Cron::from_str("*,5 * * * *").unwrap();
        assert!(cron
            .is_time_matching(&tuesday.with_minute(17).unwrap())
            .unwrap());

        // A day field whose first list entry is `*` is unrestricted, so the
        // other day field decides on its own.
        for pattern in ["0 12 *,1 * MON", "0 12 ?,1 * MON"] {
            let cron = Cron::from_str(pattern).unwrap();
            assert!(cron.is_time_matching(&monday).unwrap(), "{pattern}");
            assert!(!cron.is_time_matching(&tuesday).unwrap(), "{pattern}");
        }
        let cron = Cron::from_str("0 12 1 * *,MON").unwrap();
        assert!(cron.is_time_matching(&first).unwrap());
        assert!(!cron.is_time_matching(&monday).unwrap());

        // A `*` later in the list leaves the field restricted, so OR applies.
        let cron = Cron::from_str("0 12 1,* * MON").unwrap();
        assert!(cron.is_time_matching(&tuesday).unwrap());
    }
}

#[cfg(test)]
mod ocps_1_1_tests {
    use super::*;

    #[test]
    fn test_nicknames() {
        assert_eq!(
            custom_parse("@yearly", false)
                .unwrap()
                .pattern
                .to_string()
                .to_uppercase(),
            "0 0 1 1 *"
        );
        assert_eq!(
            custom_parse("@monthly", false)
                .unwrap()
                .pattern
                .to_string()
                .to_uppercase(),
            "0 0 1 * *"
        );
        assert_eq!(
            custom_parse("@weekly", false)
                .unwrap()
                .pattern
                .to_string()
                .to_uppercase(),
            "0 0 * * 0"
        );
        assert_eq!(
            custom_parse("@daily", false)
                .unwrap()
                .pattern
                .to_string()
                .to_uppercase(),
            "0 0 * * *"
        );
        assert_eq!(
            custom_parse("@hourly", false)
                .unwrap()
                .pattern
                .to_string()
                .to_uppercase(),
            "0 * * * *"
        );
    }

    #[test]
    fn test_midnight_nickname() {
        let cron = custom_parse("@midnight", false).unwrap();
        assert_eq!(cron.pattern.to_string().to_uppercase(), "0 0 * * *");
    }

    #[test]
    fn test_reboot_nickname() {
        // croner has no startup event, so @reboot is rejected with a clear error
        // (OCPS 1.1 section 7.2 allows rejecting it where it is unsupported).
        for pattern in ["@reboot", "  @reboot  "] {
            match custom_parse(pattern, false) {
                Err(croner::errors::CronError::InvalidPattern(msg)) => {
                    assert!(msg.contains("@reboot is not supported"), "{msg}")
                }
                other => panic!("{pattern}: expected @reboot error, got {other:?}"),
            }
        }
        assert!(custom_parse("@reboot 0 0 * * *", false).is_err());
    }
}

#[cfg(test)]
mod ocps_1_2_tests {
    use super::*;

    #[test]
    fn test_6_field_with_seconds() {
        let cron = custom_parse("30 15 10 1 10 *", false).unwrap();
        assert!(cron.pattern.seconds.is_bit_set(30, 1).unwrap());
        assert!(!cron.pattern.seconds.is_bit_set(0, 1).unwrap());
    }

    #[test]
    fn test_7_field_with_year() {
        let cron = custom_parse("0 0 12 1 1 * 2025", false).unwrap();
        assert!(cron.pattern.years.is_bit_set(2025, 1).unwrap());
    }
}

#[cfg(test)]
mod ocps_1_3_tests {
    use super::*;

    #[cfg(feature = "chrono")]
    mod chrono_tests {
        use super::*;
        use chrono::{Datelike, Local, TimeZone};

        #[test]
        fn test_last_day_of_month() {
            let cron = Cron::from_str("0 0 L * *").unwrap();
            let last_of_july = Local.with_ymd_and_hms(2025, 7, 31, 0, 0, 0).unwrap();
            let not_last_of_july = Local.with_ymd_and_hms(2025, 7, 30, 0, 0, 0).unwrap();
            assert!(cron.is_time_matching(&last_of_july).unwrap());
            assert!(!cron.is_time_matching(&not_last_of_july).unwrap());
        }

        #[test]
        fn test_last_weekday_of_month() {
            // The last Friday in July 2025 is the 25th.
            let cron = Cron::from_str("0 0 * * 5L").unwrap();
            let last_friday = Local.with_ymd_and_hms(2025, 7, 25, 0, 0, 0).unwrap();
            let not_last_friday = Local.with_ymd_and_hms(2025, 7, 18, 0, 0, 0).unwrap();
            assert!(cron.is_time_matching(&last_friday).unwrap());
            assert!(!cron.is_time_matching(&not_last_friday).unwrap());
        }

        #[test]
        fn test_nth_weekday_of_month() {
            // The second Tuesday in July 2025 is the 8th.
            let cron = Cron::from_str("0 0 * * 2#2").unwrap();
            let second_tuesday = Local.with_ymd_and_hms(2025, 7, 8, 0, 0, 0).unwrap();
            let first_tuesday = Local.with_ymd_and_hms(2025, 7, 1, 0, 0, 0).unwrap();
            assert!(cron.is_time_matching(&second_tuesday).unwrap());
            assert!(!cron.is_time_matching(&first_tuesday).unwrap());
        }

        #[test]
        fn test_closest_weekday() {
            // July 5th, 2025 is a Saturday. The closest weekday is Friday the 4th.
            let cron = Cron::from_str("0 0 5W 7 *").unwrap();
            let closest_weekday = Local.with_ymd_and_hms(2025, 7, 4, 0, 0, 0).unwrap();
            assert!(cron.is_time_matching(&closest_weekday).unwrap());
        }

        #[test]
        fn test_last_weekday_lw() {
            // Test LW (last weekday of the month)
            let cron = Cron::from_str("0 0 LW * *").unwrap();

            // February 2025: last day is 28 (Friday), last weekday is 28 (Friday)
            let feb_last_weekday = Local.with_ymd_and_hms(2025, 2, 28, 0, 0, 0).unwrap();
            assert!(
                cron.is_time_matching(&feb_last_weekday).unwrap(),
                "Should match Feb 28 (Friday) as last weekday"
            );

            // August 2025: last day is 31 (Sunday), last weekday is 29 (Friday)
            let aug_last_weekday = Local.with_ymd_and_hms(2025, 8, 29, 0, 0, 0).unwrap();
            assert!(
                cron.is_time_matching(&aug_last_weekday).unwrap(),
                "Should match Aug 29 (Friday) as last weekday"
            );

            // August 2025: 31st is Sunday, should NOT match
            let aug_31 = Local.with_ymd_and_hms(2025, 8, 31, 0, 0, 0).unwrap();
            assert!(
                !cron.is_time_matching(&aug_31).unwrap(),
                "Should NOT match Aug 31 (Sunday)"
            );

            // November 2025: last day is 30 (Sunday), last weekday is 28 (Friday)
            let nov_last_weekday = Local.with_ymd_and_hms(2025, 11, 28, 0, 0, 0).unwrap();
            assert!(
                cron.is_time_matching(&nov_last_weekday).unwrap(),
                "Should match Nov 28 (Friday) as last weekday"
            );

            // November 2025: 30th is Sunday, should NOT match
            let nov_30 = Local.with_ymd_and_hms(2025, 11, 30, 0, 0, 0).unwrap();
            assert!(
                !cron.is_time_matching(&nov_30).unwrap(),
                "Should NOT match Nov 30 (Sunday)"
            );
        }

        #[test]
        fn test_31w_only_triggers_if_31st_exists() {
            // Test that 31W only triggers if the 31st is present in the current month
            let cron = Cron::from_str("0 0 31W * *").unwrap();

            // January 2025: has 31 days, 31st is Friday, so 31W should match Jan 31
            let jan_31 = Local.with_ymd_and_hms(2025, 1, 31, 0, 0, 0).unwrap();
            assert!(
                cron.is_time_matching(&jan_31).unwrap(),
                "Should match Jan 31 (Friday)"
            );

            // February 2025: has only 28 days, 31W should NOT trigger in February at all
            let feb_28 = Local.with_ymd_and_hms(2025, 2, 28, 0, 0, 0).unwrap();
            assert!(
                !cron.is_time_matching(&feb_28).unwrap(),
                "Should NOT match in February (no 31st)"
            );

            // April 2025: has only 30 days, 31W should NOT trigger in April at all
            let apr_30 = Local.with_ymd_and_hms(2025, 4, 30, 0, 0, 0).unwrap();
            assert!(
                !cron.is_time_matching(&apr_30).unwrap(),
                "Should NOT match in April (no 31st)"
            );

            // May 2025: has 31 days, 31st is Saturday, so 31W should match May 30 (Friday)
            let may_30 = Local.with_ymd_and_hms(2025, 5, 30, 0, 0, 0).unwrap();
            assert!(
                cron.is_time_matching(&may_30).unwrap(),
                "Should match May 30 (Friday) for 31W"
            );

            // August 2025: has 31 days, 31st is Sunday, so 31W should match Aug 29 (Friday)
            let aug_29 = Local.with_ymd_and_hms(2025, 8, 29, 0, 0, 0).unwrap();
            assert!(
                cron.is_time_matching(&aug_29).unwrap(),
                "Should match Aug 29 (Friday) for 31W"
            );
        }

        #[test]
        fn test_lw_find_next_occurrences() {
            // Test that LW correctly finds the last weekday of each month
            let cron = Cron::from_str("0 0 LW * *").expect("Failed to parse LW pattern");

            // Start from Jan 1, 2025
            let start_date = Local.with_ymd_and_hms(2025, 1, 1, 0, 0, 0).unwrap();

            // Expected last weekdays for each month in 2025
            let expected = vec![
                (2025, 1, 31),  // January 31 (Friday)
                (2025, 2, 28),  // February 28 (Friday)
                (2025, 3, 31),  // March 31 (Monday)
                (2025, 4, 30),  // April 30 (Wednesday)
                (2025, 5, 30),  // May 30 (Friday)
                (2025, 6, 30),  // June 30 (Monday)
                (2025, 7, 31),  // July 31 (Thursday)
                (2025, 8, 29),  // August 29 (Friday) - 31st is Sunday
                (2025, 9, 30),  // September 30 (Tuesday)
                (2025, 10, 31), // October 31 (Friday)
                (2025, 11, 28), // November 28 (Friday) - 30th is Sunday
                (2025, 12, 31), // December 31 (Wednesday)
            ];

            let mut current = start_date;
            for (i, (year, month, day)) in expected.iter().enumerate() {
                match cron.find_next_occurrence(&current, false) {
                    Ok(next) => {
                        assert_eq!(next.year(), *year, "Year mismatch at index {}", i);
                        assert_eq!(next.month(), *month, "Month mismatch at index {}", i);
                        assert_eq!(next.day(), *day, "Day mismatch at index {}", i);
                        current = next;
                    }
                    Err(e) => panic!("Error finding occurrence at index {}: {:?}", i, e),
                }
            }
        } // closes test_lw_find_next_occurrences

        #[test]
        fn test_last_day_and_last_weekday_in_one_list() {
            // August 2025 ends on Sunday the 31st, so its last weekday is Friday the 29th.
            // A list of L and LW must match both days, in either order.
            for pattern in ["0 0 L,LW * *", "0 0 LW,L * *"] {
                let cron = Cron::from_str(pattern).unwrap();
                let runs: Vec<_> = cron
                    .iter_after(Local.with_ymd_and_hms(2025, 8, 1, 0, 0, 0).unwrap())
                    .take(3)
                    .map(|t| (t.month(), t.day()))
                    .collect();
                assert_eq!(runs, vec![(8, 29), (8, 31), (9, 30)], "{pattern}");
            }
        }
    } // closes chrono_tests

    #[cfg(feature = "jiff")]
    mod jiff_tests {
        use super::*;
        use jiff::civil::date;

        #[test]
        fn test_last_day_of_month() {
            let cron = Cron::from_str("0 0 L * *").unwrap();
            let last_of_july: jiff::civil::DateTime = date(2025, 7, 31).at(0, 0, 0, 0);
            let not_last_of_july: jiff::civil::DateTime = date(2025, 7, 30).at(0, 0, 0, 0);
            assert!(cron.is_time_matching(&last_of_july).unwrap());
            assert!(!cron.is_time_matching(&not_last_of_july).unwrap());
        }

        #[test]
        fn test_last_weekday_of_month() {
            let cron = Cron::from_str("0 0 * * 5L").unwrap();
            let last_friday: jiff::civil::DateTime = date(2025, 7, 25).at(0, 0, 0, 0);
            let not_last_friday: jiff::civil::DateTime = date(2025, 7, 18).at(0, 0, 0, 0);
            assert!(cron.is_time_matching(&last_friday).unwrap());
            assert!(!cron.is_time_matching(&not_last_friday).unwrap());
        }

        #[test]
        fn test_nth_weekday_of_month() {
            let cron = Cron::from_str("0 0 * * 2#2").unwrap();
            let second_tuesday: jiff::civil::DateTime = date(2025, 7, 8).at(0, 0, 0, 0);
            let first_tuesday: jiff::civil::DateTime = date(2025, 7, 1).at(0, 0, 0, 0);
            assert!(cron.is_time_matching(&second_tuesday).unwrap());
            assert!(!cron.is_time_matching(&first_tuesday).unwrap());
        }

        #[test]
        fn test_closest_weekday() {
            let cron = Cron::from_str("0 0 5W 7 *").unwrap();
            let closest_weekday: jiff::civil::DateTime = date(2025, 7, 4).at(0, 0, 0, 0);
            assert!(cron.is_time_matching(&closest_weekday).unwrap());
        }

        #[test]
        fn test_last_weekday_lw() {
            let cron = Cron::from_str("0 0 LW * *").unwrap();
            let feb_last: jiff::civil::DateTime = date(2025, 2, 28).at(0, 0, 0, 0);
            assert!(
                cron.is_time_matching(&feb_last).unwrap(),
                "Feb 28 (Friday) as last weekday"
            );
            let aug_last: jiff::civil::DateTime = date(2025, 8, 29).at(0, 0, 0, 0);
            assert!(
                cron.is_time_matching(&aug_last).unwrap(),
                "Aug 29 (Friday) as last weekday"
            );
            let aug_31: jiff::civil::DateTime = date(2025, 8, 31).at(0, 0, 0, 0);
            assert!(
                !cron.is_time_matching(&aug_31).unwrap(),
                "Should NOT match Aug 31 (Sunday)"
            );
            let nov_last: jiff::civil::DateTime = date(2025, 11, 28).at(0, 0, 0, 0);
            assert!(
                cron.is_time_matching(&nov_last).unwrap(),
                "Nov 28 (Friday) as last weekday"
            );
            let nov_30: jiff::civil::DateTime = date(2025, 11, 30).at(0, 0, 0, 0);
            assert!(
                !cron.is_time_matching(&nov_30).unwrap(),
                "Should NOT match Nov 30 (Sunday)"
            );
        }

        #[test]
        fn test_31w_only_triggers_if_31st_exists() {
            let cron = Cron::from_str("0 0 31W * *").unwrap();
            let jan_31: jiff::civil::DateTime = date(2025, 1, 31).at(0, 0, 0, 0);
            assert!(
                cron.is_time_matching(&jan_31).unwrap(),
                "Should match Jan 31 (Friday)"
            );
            let feb_28: jiff::civil::DateTime = date(2025, 2, 28).at(0, 0, 0, 0);
            assert!(
                !cron.is_time_matching(&feb_28).unwrap(),
                "Should NOT match in February"
            );
            let apr_30: jiff::civil::DateTime = date(2025, 4, 30).at(0, 0, 0, 0);
            assert!(
                !cron.is_time_matching(&apr_30).unwrap(),
                "Should NOT match in April"
            );
            let may_30: jiff::civil::DateTime = date(2025, 5, 30).at(0, 0, 0, 0);
            assert!(
                cron.is_time_matching(&may_30).unwrap(),
                "Should match May 30 for 31W"
            );
            let aug_29: jiff::civil::DateTime = date(2025, 8, 29).at(0, 0, 0, 0);
            assert!(
                cron.is_time_matching(&aug_29).unwrap(),
                "Should match Aug 29 for 31W"
            );
        }

        #[test]
        fn test_lw_find_next_occurrences() {
            use jiff::civil::DateTime as CivilDateTime;

            let cron = Cron::from_str("0 0 LW * *").expect("Failed to parse LW pattern");
            let start_date: CivilDateTime = date(2025, 1, 1).at(0, 0, 0, 0);
            let expected = vec![
                (2025, 1, 31),
                (2025, 2, 28),
                (2025, 3, 31),
                (2025, 4, 30),
                (2025, 5, 30),
                (2025, 6, 30),
                (2025, 7, 31),
                (2025, 8, 29),
                (2025, 9, 30),
                (2025, 10, 31),
                (2025, 11, 28),
                (2025, 12, 31),
            ];
            let mut current = start_date;
            for (i, (year, month, day)) in expected.iter().enumerate() {
                match cron.find_next_occurrence(&current, false) {
                    Ok(next) => {
                        assert_eq!(next.year(), *year, "Year mismatch at index {i}");
                        assert_eq!(next.month(), *month, "Month mismatch at index {i}");
                        assert_eq!(next.day(), *day, "Day mismatch at index {i}");
                        current = next;
                    }
                    Err(e) => panic!("Error finding occurrence at index {i}: {e:?}"),
                }
            }
        }
    } // closes jiff_tests
} // closes ocps_1_3_tests

#[cfg(test)]
mod ocps_1_4_tests {
    use super::*;

    #[test]
    fn test_question_mark_is_alias_for_wildcard() {
        let cron_star = Cron::from_str("0 0 1 * *").unwrap();
        let cron_q = Cron::from_str("0 0 1 * ?").unwrap();
        assert_eq!(cron_star, cron_q);
    }

    #[cfg(feature = "chrono")]
    #[test]
    fn chrono_test_and_modifier() {
        use chrono::{Local, TimeZone};

        // Should ONLY match if the 1st of the month is a Monday.
        let cron = custom_parse("0 12 1 * +MON", false).unwrap();

        // September 1st, 2025 is a Monday.
        let first_is_monday = Local.with_ymd_and_hms(2025, 9, 1, 12, 0, 0).unwrap();
        // July 1st, 2025 is a Tuesday.
        let first_is_not_monday = Local.with_ymd_and_hms(2025, 7, 1, 12, 0, 0).unwrap();

        assert!(cron.is_time_matching(&first_is_monday).unwrap());
        assert!(!cron.is_time_matching(&first_is_not_monday).unwrap());
    }

    #[cfg(feature = "jiff")]
    #[test]
    fn jiff_test_and_modifier() {
        use jiff::civil::date;

        let cron = custom_parse("0 12 1 * +MON", false).unwrap();
        let first_is_monday: jiff::civil::DateTime = date(2025, 9, 1).at(12, 0, 0, 0);
        let first_is_not_monday: jiff::civil::DateTime = date(2025, 7, 1).at(12, 0, 0, 0);

        assert!(cron.is_time_matching(&first_is_monday).unwrap());
        assert!(!cron.is_time_matching(&first_is_not_monday).unwrap());
    }

    #[cfg(feature = "chrono")]
    #[test]
    fn chrono_test_global_and_mode() {
        use chrono::{Local, TimeZone};

        let cron = custom_parse("0 12 1 * MON", true).unwrap();

        // Should ONLY match if the 1st of the month is a Monday (due to global setting).
        let first_is_monday = Local.with_ymd_and_hms(2025, 9, 1, 12, 0, 0).unwrap();
        let first_is_not_monday = Local.with_ymd_and_hms(2025, 7, 1, 12, 0, 0).unwrap();
        let a_monday_not_first = Local.with_ymd_and_hms(2025, 7, 14, 12, 0, 0).unwrap();

        assert!(cron.is_time_matching(&first_is_monday).unwrap());
        assert!(!cron.is_time_matching(&first_is_not_monday).unwrap());
        assert!(!cron.is_time_matching(&a_monday_not_first).unwrap());
    }

    #[cfg(feature = "jiff")]
    #[test]
    fn jiff_test_global_and_mode() {
        use jiff::civil::date;

        let cron = custom_parse("0 12 1 * MON", true).unwrap();
        let first_is_monday: jiff::civil::DateTime = date(2025, 9, 1).at(12, 0, 0, 0);
        let first_is_not_monday: jiff::civil::DateTime = date(2025, 7, 1).at(12, 0, 0, 0);
        let a_monday_not_first: jiff::civil::DateTime = date(2025, 7, 14).at(12, 0, 0, 0);

        assert!(cron.is_time_matching(&first_is_monday).unwrap());
        assert!(!cron.is_time_matching(&first_is_not_monday).unwrap());
        assert!(!cron.is_time_matching(&a_monday_not_first).unwrap());
    }

    #[test]
    fn test_plus_modifier_invalid_field() {
        // Using '+' in the day-of-month field should result in an error.
        let result = custom_parse("0 0 +1 * *", false);
        assert!(matches!(
            result,
            Err(croner::errors::CronError::IllegalCharacters(_))
        ));
    }

    #[test]
    fn test_invalid_step_syntax_single_number() {
        // Only */Z and X-Y/Z should be allowed, not X/Z
        // Test 0/10 in minute field
        let result = Cron::from_str("0/10 * * * *");
        assert!(
            result.is_err(),
            "Pattern '0/10 * * * *' should be rejected (invalid step syntax)"
        );

        // Test 30/10 in minute field
        let result = Cron::from_str("30/10 * * * *");
        assert!(
            result.is_err(),
            "Pattern '30/10 * * * *' should be rejected (invalid step syntax)"
        );

        // Test 5/15 in hour field
        let result = Cron::from_str("* 5/15 * * *");
        assert!(
            result.is_err(),
            "Pattern '* 5/15 * * *' should be rejected (invalid step syntax)"
        );

        // Test 15/5 in day-of-month field
        let result = Cron::from_str("* * 15/5 * *");
        assert!(
            result.is_err(),
            "Pattern '* * 15/5 * *' should be rejected (invalid step syntax)"
        );

        // Test 6/2 in month field
        let result = Cron::from_str("* * * 6/2 *");
        assert!(
            result.is_err(),
            "Pattern '* * * 6/2 *' should be rejected (invalid step syntax)"
        );

        // Test 1/2 in day-of-week field
        let result = Cron::from_str("* * * * 1/2");
        assert!(
            result.is_err(),
            "Pattern '* * * * 1/2' should be rejected (invalid step syntax)"
        );

        // Test /10 in minute field (omitting starting point)
        let result = Cron::from_str("/10 * * * *");
        assert!(
            result.is_err(),
            "Pattern '/10 * * * *' should be rejected (omitting starting point)"
        );

        // Test /5 in hour field
        let result = Cron::from_str("* /5 * * *");
        assert!(
            result.is_err(),
            "Pattern '* /5 * * *' should be rejected (omitting starting point)"
        );
    }

    #[test]
    fn test_valid_step_syntax() {
        // Verify that */Z syntax is still valid
        assert!(
            Cron::from_str("*/10 * * * *").is_ok(),
            "Pattern '*/10 * * * *' should be accepted (valid wildcard step)"
        );

        // Verify that X-Y/Z syntax is still valid
        assert!(
            Cron::from_str("0-30/10 * * * *").is_ok(),
            "Pattern '0-30/10 * * * *' should be accepted (valid range step)"
        );

        assert!(
            Cron::from_str("10-50/5 * * * *").is_ok(),
            "Pattern '10-50/5 * * * *' should be accepted (valid range step)"
        );
    }

    #[test]
    fn test_sloppy_ranges_enabled() {
        // When sloppy_ranges is enabled, X/Z and /Z patterns should be accepted
        let parser = CronParser::builder().sloppy_ranges(true).build();

        // Test single number with step (0/10)
        let result = parser.parse("0/10 * * * *");
        assert!(
            result.is_ok(),
            "Pattern '0/10 * * * *' should be accepted with sloppy_ranges enabled"
        );

        // Test single number with step (30/10)
        let result = parser.parse("30/10 * * * *");
        assert!(
            result.is_ok(),
            "Pattern '30/10 * * * *' should be accepted with sloppy_ranges enabled"
        );

        // Test omitted starting point (/10)
        let result = parser.parse("/10 * * * *");
        assert!(
            result.is_ok(),
            "Pattern '/10 * * * *' should be accepted with sloppy_ranges enabled"
        );

        // Test in different fields
        let result = parser.parse("* 5/15 * * *");
        assert!(
            result.is_ok(),
            "Pattern '* 5/15 * * *' should be accepted with sloppy_ranges enabled"
        );

        let result = parser.parse("* * /5 * *");
        assert!(
            result.is_ok(),
            "Pattern '* * /5 * *' should be accepted with sloppy_ranges enabled"
        );
    }

    #[test]
    fn test_sloppy_ranges_disabled_by_default() {
        // Default parser should have sloppy_ranges disabled
        let parser = CronParser::new();

        // These should fail with default strict mode
        assert!(
            parser.parse("0/10 * * * *").is_err(),
            "Pattern '0/10 * * * *' should be rejected by default"
        );

        assert!(
            parser.parse("/10 * * * *").is_err(),
            "Pattern '/10 * * * *' should be rejected by default"
        );
    }

    #[test]
    fn test_sloppy_ranges_behavior() {
        // Test that sloppy patterns produce correct behavior
        let parser = CronParser::builder().sloppy_ranges(true).build();

        // 0/10 should match 0, 10, 20, 30, 40, 50
        let cron = parser.parse("0/10 * * * *").unwrap();
        assert!(cron.pattern.minutes.is_bit_set(0, 1).unwrap());
        assert!(cron.pattern.minutes.is_bit_set(10, 1).unwrap());
        assert!(cron.pattern.minutes.is_bit_set(20, 1).unwrap());
        assert!(!cron.pattern.minutes.is_bit_set(5, 1).unwrap());

        // /10 should match 0, 10, 20, 30, 40, 50 (same as */10)
        let cron = parser.parse("/10 * * * *").unwrap();
        assert!(cron.pattern.minutes.is_bit_set(0, 1).unwrap());
        assert!(cron.pattern.minutes.is_bit_set(10, 1).unwrap());
        assert!(cron.pattern.minutes.is_bit_set(50, 1).unwrap());
    }

    #[test]
    fn test_sloppy_weekday_step_stops_at_saturday() {
        // 7 is another name for Sunday. A numeric-prefix step runs to 6, as in croner for
        // JavaScript, so `5/2` is Friday only and `1/3` is Monday and Thursday.
        let parser = CronParser::builder().sloppy_ranges(true).build();
        for (pattern, days) in [
            ("0 0 * * 5/2", vec![5]),
            ("0 0 * * 1/3", vec![1, 4]),
            ("0 0 * * 0/2", vec![0, 2, 4, 6]),
        ] {
            let cron = parser.parse(pattern).unwrap();
            for day in 0..=6 {
                assert_eq!(
                    cron.pattern.days_of_week.is_bit_set(day, 1).unwrap(),
                    days.contains(&day),
                    "{pattern}: day {day}"
                );
            }
        }

        // `7/2` starts at Sunday, so it still matches Sunday.
        let cron = parser.parse("0 0 * * 7/2").unwrap();
        assert!(cron.pattern.days_of_week.is_bit_set(0, 1).unwrap());

        // With Quartz numbering (1 = Sunday, 7 = Saturday), 7 is its own day and stays.
        let quartz = CronParser::builder()
            .sloppy_ranges(true)
            .alternative_weekdays(true)
            .build();
        let cron = quartz.parse("0 0 0 * * 5/2").unwrap();
        assert!(cron.pattern.days_of_week.is_bit_set(4, 1).unwrap()); // THU
        assert!(cron.pattern.days_of_week.is_bit_set(6, 1).unwrap()); // SAT
    }

    #[cfg(feature = "chrono")]
    #[test]
    fn test_sloppy_last_weekday_step_stops_at_saturday() {
        // The last-weekday forms from #122 get the same days: the last Friday only.
        let parser = CronParser::builder().sloppy_ranges(true).build();
        use chrono::TimeZone;
        let start = chrono::Utc.with_ymd_and_hms(2024, 3, 1, 0, 0, 0).unwrap();
        for pattern in ["0 0 * * 5/2#L", "0 0 * * 5/2L"] {
            let cron = parser.parse(pattern).unwrap();
            let first = cron.find_next_occurrence(&start, false).unwrap();
            let second = cron.find_next_occurrence(&first, false).unwrap();
            assert_eq!(
                first,
                chrono::Utc.with_ymd_and_hms(2024, 3, 29, 0, 0, 0).unwrap(),
                "{pattern}"
            );
            assert_eq!(
                second,
                chrono::Utc.with_ymd_and_hms(2024, 4, 26, 0, 0, 0).unwrap(),
                "{pattern}"
            );
        }
    }
}
