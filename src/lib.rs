//! # Croner
//!
//! Croner is a fully-featured, lightweight, and efficient Rust library designed for parsing and evaluating cron patterns.
//!
//! ## Features
//! - Parses a wide range of cron expressions, including extended formats.
//! - Generates human-readable descriptions of cron patterns.
//! - Evaluates cron patterns to calculate upcoming and previous execution times.
//! - Supports time zone-aware scheduling.
//! - Offers granularity up to seconds for precise task scheduling.
//! - Compatible with the `chrono` and `jiff` libraries for dealing with date and time in Rust.
//! - Supports `no_std` environments (requires `alloc`).
//!
//! ## Crate Features
//! - `std` *(enabled by default)*: Links the Rust standard library and enables the `std`
//!   features of `chrono`, `jiff` and `serde`. Disable default features to use croner in
//!   `no_std` environments; a global allocator (`alloc`) is still required.
//!   [`CronError`] implements `core::error::Error` (the same trait as `std::error::Error`)
//!   either way.
//! - `chrono` *(enabled by default)*: Enables support for `chrono::DateTime` and
//!   `chrono::NaiveDateTime`.
//! - `jiff`: Enables support for `jiff::ZonedDateTime` and `jiff::civil::DateTime`
//!   (jiff 1.0).
//!
//! Croner requires Rust 1.85 or newer.
//! - `serde`: Enables [`serde::Serialize`](https://docs.rs/serde/1/serde/trait.Serialize.html) and
//!   [`serde::Deserialize`](https://docs.rs/serde/1/serde/trait.Deserialize.html) implementations for
//!   [`Cron`](struct.Cron.html). This feature is disabled by default.
//!
//! ## Example
//! The following example demonstrates how to use Croner to parse a cron expression and find the next and previous occurrences.
//!
//! ```rust
//! # #[cfg(feature = "chrono")] {
//! use std::str::FromStr as _;
//!
//! use chrono::Utc;
//! use croner::Cron;
//!
//! // Parse a cron expression to find occurrences at 00:00 on Friday
//! let cron = Cron::from_str("0 0 * * FRI").expect("Successful parsing");
//! let now = Utc::now();
//!
//! // Get the next occurrence from the current time
//! let next = cron.find_next_occurrence(&now, false).unwrap();
//!
//! // Get the previous occurrence from the current time
//! let previous = cron.find_previous_occurrence(&now, false).unwrap();
//!
//! println!(
//!     "Pattern \"{}\" will match next at {}",
//!     cron.pattern.to_string(),
//!     next
//! );
//!
//! println!(
//!     "Pattern \"{}\" matched previously at {}",
//!     cron.pattern.to_string(),
//!     previous
//! );
//! # }
//! ```
//!
//! In this example, `Cron::from_str("0 0 * * FRI")` creates a new Cron instance for the pattern that represents every Friday at midnight. The `find_next_occurrence` method calculates the next time this pattern will be true from the current moment.
//!
//! The `false` argument in `find_next_occurrence` specifies that the current time is not included in the calculation, ensuring that only future occurrences are considered.
//!
//! ## Describing a Pattern
//! Croner can also generate a human-readable, English description of a cron pattern. This is highly useful for displaying schedule information in a UI or for debugging complex patterns.
//!
//! The .describe() method returns a String detailing what the schedule means.
//!
//! ## Getting Started
//! To start using Croner, add it to your project's `Cargo.toml` and follow the examples to integrate cron pattern parsing and scheduling into your application.
//!
//! ## Pattern
//!
//! The expressions used by Croner are very similar to those of Vixie Cron, but with
//! a few additions as outlined below:
//!
//! ```javascript
//! // ┌──────────────── (optional) second (0 - 59)
//! // │ ┌────────────── minute (0 - 59)
//! // │ │ ┌──────────── hour (0 - 23)
//! // │ │ │ ┌────────── day of month (1 - 31)
//! // │ │ │ │ ┌──────── month (1 - 12, JAN-DEC)
//! // │ │ │ │ │ ┌────── day of week (0 - 6, SUN-Mon)
//! // │ │ │ │ │ │       (0 to 6 are Sunday to Saturday; 7 is Sunday, the same as 0)
//! // │ │ │ │ │ │
//! // * * * * * *
//! ```
//!
//! | Field        | Required | Allowed values    | Allowed special characters | Remarks                                                                                         |
//! |--------------|----------|-------------------|----------------------------|-------------------------------------------------------------------------------------------------|
//! | Seconds      | Optional | 0-59              | * , - / ?                  |                                                                                                 |
//! | Minutes      | Yes      | 0-59              | * , - / ?                  |                                                                                                 |
//! | Hours        | Yes      | 0-23              | * , - / ?                  |                                                                                                 |
//! | Day of Month | Yes      | 1-31              | * , - / ? L W              |                                                                                                 |
//! | Month        | Yes      | 1-12 or JAN-DEC   | * , - / ?                  |                                                                                                 |
//! | Day of Week  | Yes      | 0-7 or SUN-MON    | * , - / ? # L              | 0 to 6 are Sunday to Saturday, 7 is Sunday, the same as 0. '#' is used to specify the nth weekday |
//!
//! For more information, refer to the full [README](https://github.com/hexagon/croner-rust).

#![cfg_attr(not(any(feature = "std", test)), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

pub mod describe;
pub mod errors;
pub mod parser;
pub mod time;

mod component;
mod iterator;
mod pattern;

// Enum to specify the direction of time search
#[derive(Clone, Copy, Debug, PartialOrd, Ord, PartialEq, Eq, Hash)]
pub enum Direction {
    Forward,
    Backward,
}

impl Direction {
    /// Returns one step in the search direction: `1` forwards and `-1`
    /// backwards. The unit is whatever the caller adds it to.
    pub(crate) const fn step(self) -> i64 {
        match self {
            Direction::Forward => 1,
            Direction::Backward => -1,
        }
    }

    /// Returns the time of day a reset component takes: the first second of
    /// the day when searching forwards, the last when searching backwards.
    pub(crate) const fn reset_time(self) -> CivilTime {
        match self {
            Direction::Forward => CivilTime::MIDNIGHT,
            Direction::Backward => CivilTime::END_OF_DAY,
        }
    }

    /// Whether `a` comes before `b` on the absolute time line: earlier when
    /// forward, later when backward.
    fn precedes<T: CronDateTime>(self, a: &T, b: &T) -> bool {
        match self {
            Direction::Forward => a.cmp_instant(b).is_lt(),
            Direction::Backward => a.cmp_instant(b).is_gt(),
        }
    }
}

#[derive(PartialEq, Eq, Ord, PartialOrd, Hash, Clone, Copy, Debug)]
pub enum TimeComponent {
    Second = 1,
    Minute,
    Hour,
    Day,
    Month,
    Year,
}

/// Categorizes a cron pattern as either a Fixed-Time Job or an Interval/Wildcard Job.
/// This is used to apply specific Daylight Saving Time (DST) transition rules.
#[derive(Debug, PartialEq, Eq)]
pub enum JobType {
    FixedTime,
    IntervalWildcard,
}

use alloc::string::String;
pub use component::CronComponent;
use core::str::FromStr;
pub use errors::CronError;
pub use iterator::CronIterator;
use parser::CronParser;
pub use pattern::CronPattern;

use time::{fold_of, other_fold_edge, Cursor, Fold};
pub use time::{CivilDate, CivilDateTime, CivilTime, CronDateTime, Resolution, Weekday};

#[cfg(feature = "serde")]
use core::fmt;
#[cfg(feature = "serde")]
use serde::{
    de::{self, Visitor},
    Deserialize, Serialize, Serializer,
};

/// Safeguard to prevent infinite loops when searching for future
/// occurrences of a cron pattern that may never match. It ensures that the search
/// function will eventually terminate and return an error instead of running indefinitely.
pub const YEAR_UPPER_LIMIT: i32 = 5000;

/// Sets the lower year limit to 1 AD/CE.
/// This is a pragmatic choice to avoid the complexities of year 0 (1 BCE) and pre-CE
/// dates, which involve different calendar systems and are outside the scope of a
/// modern scheduling library.
pub const YEAR_LOWER_LIMIT: i32 = 1;

// The Cron struct represents a cron schedule and provides methods to parse cron strings,
// check if a datetime matches the cron pattern, and find the next occurrence.
#[derive(Debug, Clone, Eq, Ord, PartialEq, PartialOrd, Hash)]
pub struct Cron {
    pub pattern: CronPattern, // Parsed cron pattern
}

impl FromStr for Cron {
    type Err = CronError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        CronParser::new().parse(s)
    }
}

impl Cron {
    /// Evaluates if a given `DateTime` matches the cron pattern.
    ///
    /// The function checks each cron field (seconds, minutes, hours, day of month, month and
    /// year) against the provided `DateTime` to determine if it aligns with the cron pattern.
    /// Each field is checked for a match, and all fields must match for the entire pattern
    /// to be considered a match.
    ///
    /// # Parameters
    ///
    /// - `time`: A reference to the `DateTime<Tz>` to be checked against the cron pattern.
    ///
    /// # Returns
    ///
    /// - `Ok(bool)`: `true` if `time` matches the cron pattern, `false` otherwise.
    /// - `Err(CronError)`: An error if there is a problem checking any of the pattern fields
    ///   against the provided `DateTime`.
    ///
    /// # Errors
    ///
    /// This method may return `CronError` if an error occurs during the evaluation of the
    /// cron pattern fields. Errors can occur due to invalid bit operations or invalid dates.
    ///
    /// # Examples
    ///
    /// ```
    /// # #[cfg(feature = "chrono")] {
    /// use std::str::FromStr as _;
    ///
    /// use croner::Cron;
    /// use chrono::Utc;
    ///
    /// // Parse cron expression
    /// let cron: Cron = Cron::from_str("* * * * *").expect("Couldn't parse cron string");
    ///
    /// // Compare to time now
    /// let time = Utc::now();
    /// let matches_all = cron.is_time_matching(&time).unwrap();
    ///
    /// // Output results
    /// println!("Time is: {}", time);
    /// println!(
    ///     "Pattern \"{}\" does {} time {}",
    ///     cron.pattern.to_string(),
    ///     if matches_all { "match" } else { "not match" },
    ///     time
    /// );
    /// # }
    /// ```
    pub fn is_time_matching<T: CronDateTime>(&self, time: &T) -> Result<bool, CronError> {
        self.is_cursor_matching(Cursor::new(time))
    }

    /// Checks a wall clock position, with its weekday, against every field of
    /// the pattern.
    fn is_cursor_matching(&self, cursor: Cursor) -> Result<bool, CronError> {
        Ok(self.pattern.second_match(cursor.second())?
            && self.pattern.minute_match(cursor.minute())?
            && self.pattern.hour_match(cursor.hour())?
            && self.pattern.day_match(
                cursor.year(),
                cursor.month(),
                cursor.day(),
                cursor.weekday(),
            )?
            && self.pattern.month_match(cursor.month())?
            && self.pattern.year_match(cursor.year())?) // Add year match check
    }

    /// Finds the next occurrence of a scheduled time that matches the cron pattern.
    /// starting from a given `start_time`. If `inclusive` is `true`, the search includes the
    /// `start_time`; otherwise, it starts from the next second.
    ///
    /// This method performs a search through time, beginning at `start_time`, to find the
    /// next date and time that aligns with the cron pattern defined within the `Cron` instance.
    /// The search respects cron fields (seconds, minutes, hours, day of month, month, day of week)
    /// and iterates through time until a match is found or an error occurs.
    ///
    /// # Parameters
    ///
    /// - `start_time`: A reference to a `DateTime<Tz>` indicating the start time for the search.
    /// - `inclusive`: A `bool` that specifies whether the search should include `start_time` itself.
    ///
    /// # Returns
    ///
    /// - `Ok(DateTime<Tz>)`: The next occurrence that matches the cron pattern.
    /// - `Err(CronError)`: An error if the next occurrence cannot be found within a reasonable
    ///   limit, if any of the date/time manipulations result in an invalid date, or if the
    ///   cron pattern match fails.
    ///
    /// # Errors
    ///
    /// - `CronError::InvalidTime`: If the start time provided is invalid or adjustments to the
    ///   time result in an invalid date/time.
    /// - `CronError::TimeSearchLimitExceeded`: If the search exceeds a reasonable time limit.
    ///   This prevents infinite loops in case of patterns that cannot be matched.
    /// - Other errors as defined by the `CronError` enum may occur if the pattern match fails
    ///   at any stage of the search.
    ///
    /// # Examples
    ///
    /// ```
    /// # #[cfg(feature = "chrono")] {
    /// use chrono::Utc;
    /// use croner::{Cron, parser::{Seconds, CronParser}};
    ///
    /// // Parse cron expression
    /// let cron: Cron = CronParser::builder().seconds(Seconds::Required).build().parse("0 18 * * * 5").expect("Success");
    ///
    /// // Get next match
    /// let time = Utc::now();
    /// let next = cron.find_next_occurrence(&time, false).unwrap();
    ///
    /// println!(
    ///     "Pattern \"{}\" will match next time at {}",
    ///     cron.pattern.to_string(),
    ///     next
    /// );
    /// # }
    /// ```
    pub fn find_next_occurrence<T: CronDateTime>(
        &self,
        start_time: &T,
        inclusive: bool,
    ) -> Result<T, CronError> {
        self.find_occurrence(start_time, inclusive, Direction::Forward)
    }

    /// Finds the previous occurrence of a scheduled time that matches the cron pattern.
    ///
    /// Unless `inclusive` is `true`, the result is before `start_time`. A run at 12:00:00 is
    /// before a `start_time` of 12:00:00.5, so it is returned.
    pub fn find_previous_occurrence<T: CronDateTime>(
        &self,
        start_time: &T,
        inclusive: bool,
    ) -> Result<T, CronError> {
        self.find_occurrence(start_time, inclusive, Direction::Backward)
    }

    /// The main generic search function.
    ///
    /// Returns the first time that matches the pattern, counting from
    /// `start_time` in `direction` along the absolute time line.
    ///
    /// A clock that goes back repeats a range of wall clock times, and one
    /// wall clock walk covers only one half of it. When `start_time` sits on
    /// the half the search meets first, the other half still lies ahead: the
    /// search walks it too, from its edge, and keeps the nearer match.
    fn find_occurrence<T: CronDateTime>(
        &self,
        start_time: &T,
        inclusive: bool,
        direction: Direction,
    ) -> Result<T, CronError> {
        let fixed_time = self.determine_job_type() == JobType::FixedTime;

        // The half of a repeated range that the search meets first.
        let first_half = match direction {
            Direction::Forward => Fold::Earlier,
            Direction::Backward => Fold::Later,
        };

        let in_fold = self.walk(start_time, inclusive, direction, fixed_time)?;

        if fixed_time && direction == Direction::Forward {
            // A second walk could only add the later half of a repeated
            // range, where a fixed-time job never runs. Return before the
            // fold check below spends a time zone lookup.
            return Ok(in_fold);
        }
        // The walk above never reaches the other half, and that half only
        // lies ahead when the start sits on `first_half`. Almost every
        // search returns here.
        if fold_of(start_time)? != Some(first_half) {
            return Ok(in_fold);
        }

        // The other half lies wholly at or past this edge, so an answer
        // before the edge beats anything it could offer and the second walk
        // is skipped.
        let other_edge = other_fold_edge(start_time, first_half)?;
        if direction.precedes(&in_fold, &other_edge) {
            return Ok(in_fold);
        }

        let in_other_fold = self.walk(&other_edge, true, direction, fixed_time)?;
        // A walk that finds no match on its half runs on past it, so only
        // the real order of the two results decides.
        Ok(if direction.precedes(&in_other_fold, &in_fold) {
            in_other_fold
        } else {
            in_fold
        })
    }

    /// Walks the wall clock from `origin` in `direction` until it reaches a
    /// time that matches the pattern. An exclusive walk first steps off
    /// `origin`'s wall clock second, unless it goes backward from a time with
    /// sub-seconds: the start of that second is already behind `origin`.
    ///
    /// `origin` supplies the time zone, and an ambiguous match picks between
    /// its two instants by order against it. A walk that finds no match on
    /// its half runs past it; the caller orders the walks' answers.
    fn walk<T: CronDateTime>(
        &self,
        origin: &T,
        inclusive: bool,
        direction: Direction,
        fixed_time: bool,
    ) -> Result<T, CronError> {
        let mut cursor = Cursor::new(origin);
        if !inclusive && (direction == Direction::Forward || Self::is_whole_second(origin)?) {
            cursor = cursor
                .checked_add_seconds(direction.step())
                .ok_or(CronError::InvalidTime)?;
        }

        let mut iterations = 0;
        const MAX_SEARCH_ITERATIONS: u32 = 366 * 24 * 60 * 60;

        loop {
            iterations += 1;
            if iterations > MAX_SEARCH_ITERATIONS {
                return Err(CronError::TimeSearchLimitExceeded);
            }

            let mut changed_component_in_this_pass = false;

            changed_component_in_this_pass |=
                self.find_matching_date_component(&mut cursor, direction, TimeComponent::Year)?;
            if !changed_component_in_this_pass {
                changed_component_in_this_pass |= self.find_matching_date_component(
                    &mut cursor,
                    direction,
                    TimeComponent::Month,
                )?;
            }
            if !changed_component_in_this_pass {
                changed_component_in_this_pass |=
                    self.find_matching_date_component(&mut cursor, direction, TimeComponent::Day)?;
            }

            if changed_component_in_this_pass {
                cursor = cursor.with_time(match direction {
                    Direction::Forward => CivilTime::MIDNIGHT,
                    Direction::Backward => CivilTime::END_OF_DAY,
                });
            }

            let mut time_component_adjusted_in_this_pass = false;
            time_component_adjusted_in_this_pass |=
                self.find_matching_granular_component(&mut cursor, direction, TimeComponent::Hour)?;
            if !time_component_adjusted_in_this_pass {
                time_component_adjusted_in_this_pass |= self.find_matching_granular_component(
                    &mut cursor,
                    direction,
                    TimeComponent::Minute,
                )?;
            }
            if !time_component_adjusted_in_this_pass {
                self.find_matching_granular_component(
                    &mut cursor,
                    direction,
                    TimeComponent::Second,
                )?;
            }

            // Every value that `resolve_civil` returns carries the cursor's wall
            // clock time, and the pattern only looks at the wall clock. So the
            // pattern is checked once, on the cursor itself, instead of
            // converting each resolved value back.
            match cursor.resolve_in(origin)? {
                Resolution::Single(dt) => {
                    debug_assert_eq!(
                        dt.to_civil(),
                        cursor.civil(),
                        "CronDateTime::resolve_civil must return the wall clock time it was given"
                    );
                    if self.is_cursor_matching(cursor)? {
                        return Ok(dt);
                    }
                    cursor = cursor
                        .checked_add_seconds(direction.step())
                        .ok_or(CronError::InvalidTime)?;
                }
                Resolution::Ambiguous(earlier, later) => {
                    // DST Overlap (Fall Back)
                    debug_assert_eq!(
                        earlier.to_civil(),
                        cursor.civil(),
                        "CronDateTime::resolve_civil must return the wall clock time it was given"
                    );
                    if self.is_cursor_matching(cursor)? {
                        // Behind means more than a second past `origin` in
                        // the search direction; the slack keeps the origin's
                        // own second in play, as the single-instant arm does.
                        let behind = |instant: &T| -> Result<bool, CronError> {
                            let nudged = instant
                                .checked_add_seconds(direction.step())
                                .ok_or(CronError::InvalidTime)?;
                            Ok(!direction.precedes(origin, &nudged))
                        };
                        if fixed_time {
                            // A fixed-time job runs once, at the earlier of
                            // the two instants.
                            if !behind(&earlier)? {
                                return Ok(earlier);
                            }
                        } else {
                            // An interval job runs on both instants; take
                            // the first, in search order, that is not behind.
                            let (near, far) = match direction {
                                Direction::Forward => (earlier, later),
                                Direction::Backward => (later, earlier),
                            };
                            if !behind(&near)? {
                                return Ok(near);
                            }
                            if !behind(&far)? {
                                return Ok(far);
                            }
                        }
                    }
                    // Either this wall clock time does not match, or every
                    // instant it offers is behind. Advance one second.
                    cursor = cursor
                        .checked_add_seconds(direction.step())
                        .ok_or(CronError::InvalidTime)?;
                }
                Resolution::Gap => {
                    // DST Gap (Spring Forward)
                    // Only a wall clock time the pattern actually schedules is
                    // carried past the gap. The cursor can also land in a gap
                    // after rolling over from a non-matching hour (e.g. the
                    // hour before the gap for a daily job); that time is
                    // simply skipped like any other non-matching one.
                    if fixed_time && self.is_cursor_matching(cursor)? {
                        // For fixed-time jobs that fall into a gap, the scheduled
                        // run is the first real instant after that gap.
                        // Find the very first valid wall clock time after the current
                        // cursor that can be successfully resolved to a real instant.
                        let (after_gap, resolved_dt_after_gap) =
                            Self::gap_edge(cursor, Direction::Forward, origin)?;

                        // `resolved_dt_after_gap` is now the first valid wall-clock time after the gap,
                        // and by the `resolve_civil` contract it carries `after_gap`.
                        // For a fixed-time job that fell into the gap, this is the time it should run.
                        // We must ensure that its date components (year, month, day, day of week) still match the pattern.
                        // We do NOT check the original fixed hour/minute/second from the pattern, as they were "missing".
                        if self.pattern.day_match(
                            after_gap.year(),
                            after_gap.month(),
                            after_gap.day(),
                            after_gap.weekday(),
                        )? && self.pattern.month_match(after_gap.month())?
                            && self.pattern.year_match(after_gap.year())?
                        {
                            let matches_direction = match resolved_dt_after_gap.cmp_instant(origin)
                            {
                                core::cmp::Ordering::Less => direction == Direction::Backward,
                                core::cmp::Ordering::Equal => inclusive,
                                core::cmp::Ordering::Greater => direction == Direction::Forward,
                            };
                            if matches_direction {
                                return Ok(resolved_dt_after_gap);
                            }
                        }

                        if direction == Direction::Backward {
                            cursor = Self::gap_edge(cursor, Direction::Backward, origin)?.0;
                        } else {
                            cursor = after_gap;
                        }
                    } else {
                        // Interval/Wildcard Job in DST Gap, or a wall clock
                        // time that the pattern does not schedule:
                        // simply advance by one second
                        cursor = cursor
                            .checked_add_seconds(direction.step())
                            .ok_or(CronError::InvalidTime)?;
                    }
                }
            }
        }
    }

    /// Whether `instant` is the start of its wall clock second.
    ///
    /// [`CivilDateTime`] drops sub-seconds, so resolving the wall clock time
    /// again gives back `instant` only if it had none.
    fn is_whole_second<T: CronDateTime>(instant: &T) -> Result<bool, CronError> {
        Ok(match instant.resolve_civil(instant.to_civil())? {
            Resolution::Single(dt) => dt.cmp_instant(instant).is_eq(),
            Resolution::Ambiguous(earlier, later) => {
                earlier.cmp_instant(instant).is_eq() || later.cmp_instant(instant).is_eq()
            }
            // A real instant is never in a gap.
            Resolution::Gap => true,
        })
    }

    /// Finds the first wall clock time past the gap that `in_gap` lies in,
    /// searching in `direction`, and the instant it resolves to.
    ///
    /// The search gallops out of the gap with steps that double up to an
    /// hour, then bisects back to the exact second, so a gap of any length
    /// (such as the whole day `Pacific/Apia` skipped on 2011-12-30) costs a
    /// few dozen time zone lookups. Steps never exceed an hour, far shorter
    /// than the time between two transitions, so the bisection only ever
    /// sees the one edge.
    fn gap_edge<T: CronDateTime>(
        in_gap: Cursor,
        direction: Direction,
        origin: &T,
    ) -> Result<(Cursor, T), CronError> {
        // No real transition skips more than a few days; past this the time
        // zone data is not behaving like a time zone.
        const MAX_GAP_SECONDS: i64 = 7 * 24 * 3600;
        const MAX_STEP_SECONDS: i64 = 3600;

        let probe = |offset: i64| -> Result<(Cursor, Resolution<T>), CronError> {
            let at = in_gap
                .checked_add_seconds(offset * direction.step())
                .ok_or(CronError::InvalidTime)?;
            Ok((at, at.resolve_in(origin)?))
        };

        // `inside` is always in the gap; `outside` is the first offset found
        // past it.
        let mut inside = 0;
        let mut step = 1;
        let mut outside = loop {
            let offset = inside + step;
            if offset > MAX_GAP_SECONDS {
                return Err(CronError::TimeSearchLimitExceeded);
            }
            match probe(offset)? {
                (_, Resolution::Gap) => inside = offset,
                found => break (offset, found),
            }
            step = (step * 2).min(MAX_STEP_SECONDS);
        };

        while outside.0 - inside > 1 {
            let mid = inside + (outside.0 - inside) / 2;
            match probe(mid)? {
                (_, Resolution::Gap) => inside = mid,
                found => outside = (mid, found),
            }
        }

        let (at, resolution) = outside.1;
        let instant = match resolution {
            Resolution::Single(dt) => dt,
            // A gap and a repeated range never touch, so this arm is
            // unreachable in a real time zone; take the instant nearest the
            // gap either way.
            Resolution::Ambiguous(earlier, later) => match direction {
                Direction::Forward => earlier,
                Direction::Backward => later,
            },
            Resolution::Gap => unreachable!("the bisection only keeps probes outside the gap"),
        };
        Ok((at, instant))
    }

    /// Creates a `CronIterator` starting from the specified time.
    ///
    /// The search can be performed forwards or backwards in time.
    ///
    /// # Arguments
    ///
    /// * `start_from` - Any [`CronDateTime`] that represents the starting point for the iterator.
    /// * `direction` - A `Direction` to specify the search direction.
    ///
    /// # Returns
    ///
    /// Returns a `CronIterator<T>` that can be used to iterate over scheduled times.
    pub fn iter_from<T: CronDateTime>(
        &self,
        start_from: T,
        direction: Direction,
    ) -> CronIterator<T> {
        CronIterator::new(self.clone(), start_from, true, direction)
    }

    /// Creates a `CronIterator` starting after the specified time, in forward direction.
    ///
    /// # Arguments
    ///
    /// * `start_after` - Any [`CronDateTime`] that represents the starting point for the iterator.
    ///
    /// # Returns
    ///
    /// Returns a `CronIterator<T>` that can be used to iterate over scheduled times.
    pub fn iter_after<T: CronDateTime>(&self, start_after: T) -> CronIterator<T> {
        CronIterator::new(self.clone(), start_after, false, Direction::Forward)
    }

    /// Creates a `CronIterator` starting before the specified time, in backwards direction.
    ///
    /// # Arguments
    ///
    /// * `start_before` - Any [`CronDateTime`] that represents the starting point for the iterator.
    ///
    /// # Returns
    ///
    /// Returns a `CronIterator<T>` that can be used to iterate over scheduled times.
    pub fn iter_before<T: CronDateTime>(&self, start_before: T) -> CronIterator<T> {
        CronIterator::new(self.clone(), start_before, false, Direction::Backward)
    }

    /// Returns a human-readable description of the cron pattern.
    ///
    /// This method provides a best-effort English description of the cron schedule.
    /// Note: The cron instance must be parsed successfully before calling this method.
    ///
    /// # Example
    /// ```
    /// use croner::Cron;
    /// use std::str::FromStr as _;
    ///
    /// let cron = Cron::from_str("0 12 * * MON-FRI").unwrap();
    /// println!("{}", cron.describe());
    /// // Output: At on minute 0, at hour 12, on Monday,Tuesday,Wednesday,Thursday,Friday.
    /// ```
    pub fn describe(&self) -> String {
        self.pattern.describe()
    }

    /// Returns a human-readable description using a provided language provider.
    ///
    /// # Arguments
    ///
    /// * `lang` - An object that implements the `Language` trait.
    pub fn describe_lang<L: crate::describe::Language>(&self, lang: L) -> String {
        self.pattern.describe_lang(lang)
    }

    /// Determines if the cron pattern represents a Fixed-Time Job or an Interval/Wildcard Job.
    ///
    /// With the default [`parser::FixedTimeRule::SingleValue`], a Fixed-Time Job has fixed
    /// (non-wildcard, non-stepped, single-value) Seconds, Minute, and Hour fields. With
    /// [`parser::FixedTimeRule::NoWildcard`], those fields only need to be free of wildcards
    /// and steps, so lists and ranges count too. With [`parser::FixedTimeRule::All`], every
    /// job is a Fixed-Time Job. Otherwise, it's an Interval/Wildcard Job.
    pub fn determine_job_type(&self) -> JobType {
        if self.pattern.fixed_time_rule == parser::FixedTimeRule::All {
            return JobType::FixedTime;
        }
        let single_value = self.pattern.fixed_time_rule == parser::FixedTimeRule::SingleValue;
        let is_fixed = |field: &component::CronComponent| {
            field.step == 1
                && !field.from_wildcard
                && (!single_value || field.count_set_values(component::ALL_BIT) == 1)
        };

        if is_fixed(&self.pattern.seconds)
            && is_fixed(&self.pattern.minutes)
            && is_fixed(&self.pattern.hours)
        {
            JobType::FixedTime
        } else {
            JobType::IntervalWildcard
        }
    }

    // TIME MANIPULATION FUNCTIONS

    /// Sets a time component and resets lower-order ones based on direction.
    fn set_time_component(
        cursor: &mut Cursor,
        component: TimeComponent,
        value: u32,
        direction: Direction,
    ) -> Result<(), CronError> {
        let time = match component {
            TimeComponent::Second => CivilTime::from_hms_opt(cursor.hour(), cursor.minute(), value),
            TimeComponent::Minute => CivilTime::from_hms_opt(cursor.hour(), value, cursor.second()),
            TimeComponent::Hour => CivilTime::from_hms_opt(value, cursor.minute(), cursor.second()),
            _ => return Err(CronError::InvalidTime),
        }
        .ok_or(CronError::InvalidTime)?;

        *cursor = cursor.with_time(Self::reset_lower_components(time, component, direction));
        Ok(())
    }

    /// Adjusts a time component up or down, resetting lower-order ones.
    fn adjust_time_component(
        cursor: &mut Cursor,
        component: TimeComponent,
        direction: Direction,
    ) -> Result<(), CronError> {
        // Check for limits
        match direction {
            Direction::Forward if cursor.year() >= YEAR_UPPER_LIMIT => {
                return Err(CronError::TimeSearchLimitExceeded)
            }
            Direction::Backward if cursor.year() <= YEAR_LOWER_LIMIT => {
                return Err(CronError::TimeSearchLimitExceeded)
            }
            _ => {}
        }

        // An hour or minute step carries the rest of the time of day forward,
        // so it only resets what sits below the component that moved.
        if matches!(component, TimeComponent::Hour | TimeComponent::Minute) {
            let step_seconds = if component == TimeComponent::Hour {
                3600
            } else {
                60
            };
            let stepped = cursor
                .checked_add_seconds(step_seconds * direction.step())
                .ok_or(CronError::InvalidTime)?;
            *cursor = stepped.with_time(Self::reset_lower_components(
                stepped.time(),
                component,
                direction,
            ));
            return Ok(());
        }

        // Stepping a date component lands on the far edge of the neighbouring
        // unit, so the whole time of day is written.
        *cursor = match (component, direction) {
            (TimeComponent::Year, Direction::Forward) => cursor.start_of_next_year(),
            (TimeComponent::Year, Direction::Backward) => cursor.end_of_previous_year(),
            (TimeComponent::Month, Direction::Forward) => cursor.start_of_next_month(),
            (TimeComponent::Month, Direction::Backward) => cursor.end_of_previous_month(),
            (TimeComponent::Day, _) => cursor
                .checked_add_days(direction.step())
                .map(|stepped| stepped.with_time(direction.reset_time())),
            _ => return Err(CronError::InvalidTime),
        }
        .ok_or(CronError::InvalidDate)?;
        Ok(())
    }

    /// Resets every time component below `component` to the start of its range
    /// when searching forwards, or the end of it when searching backwards.
    fn reset_lower_components(
        time: CivilTime,
        component: TimeComponent,
        direction: Direction,
    ) -> CivilTime {
        let reset = direction.reset_time();
        // The reset values are constants in range, so no check is needed.
        CivilTime::from_parts_unchecked(
            if component >= TimeComponent::Day {
                reset.hour()
            } else {
                time.hour()
            },
            if component >= TimeComponent::Hour {
                reset.minute()
            } else {
                time.minute()
            },
            if component >= TimeComponent::Minute {
                reset.second()
            } else {
                time.second()
            },
        )
    }

    fn find_matching_date_component(
        &self,
        cursor: &mut Cursor,
        direction: Direction,
        component: TimeComponent,
    ) -> Result<bool, CronError> {
        let mut changed = false;
        // Loop until the component matches the pattern
        while !(match component {
            TimeComponent::Year => self.pattern.year_match(cursor.year()), // Tillagd
            TimeComponent::Month => self.pattern.month_match(cursor.month()),
            TimeComponent::Day => self.pattern.day_match(
                cursor.year(),
                cursor.month(),
                cursor.day(),
                cursor.weekday(),
            ),
            _ => Ok(true), // Should not happen for other components, but this is safe
        })? {
            Self::adjust_time_component(cursor, component, direction)?;
            changed = true;
        }
        Ok(changed)
    }

    /// Consolidated helper for time-based components (Hour, Minute, Second).
    fn find_matching_granular_component(
        &self,
        cursor: &mut Cursor,
        direction: Direction,
        component: TimeComponent,
    ) -> Result<bool, CronError> {
        let mut changed = false;
        let (current_value, next_larger_component) = match component {
            TimeComponent::Hour => (cursor.hour(), TimeComponent::Day),
            TimeComponent::Minute => (cursor.minute(), TimeComponent::Hour),
            TimeComponent::Second => (cursor.second(), TimeComponent::Minute),
            _ => return Err(CronError::InvalidTime),
        };

        let match_result =
            self.pattern
                .find_match_in_component(current_value, component, direction)?;

        match match_result {
            Some(match_value) => {
                if match_value != current_value {
                    Self::set_time_component(cursor, component, match_value, direction)?;
                }
            }
            None => {
                Self::adjust_time_component(cursor, next_larger_component, direction)?;
                changed = true;
            }
        }
        Ok(changed)
    }

    pub fn as_str(&self) -> &str {
        self.pattern.as_str()
    }
}

impl core::fmt::Display for Cron {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.pattern)
    }
}

#[cfg(feature = "serde")]
impl Serialize for Cron {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.pattern.as_str())
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for Cron {
    fn deserialize<D>(deserializer: D) -> Result<Cron, D::Error>
    where
        D: de::Deserializer<'de>,
    {
        struct CronVisitor;

        impl Visitor<'_> for CronVisitor {
            type Value = Cron;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a valid cron pattern")
            }

            fn visit_str<E>(self, value: &str) -> Result<Cron, E>
            where
                E: de::Error,
            {
                Cron::from_str(value).map_err(de::Error::custom)
            }
        }

        deserializer.deserialize_str(CronVisitor)
    }
}

/// Converts a `chrono` naive date and time back to a zoned one.
///
/// It is a thin wrapper around [`chrono::TimeZone::from_local_datetime`] and
/// croner no longer uses it: wall clock times are resolved through
/// [`CronDateTime::resolve_civil`], which works with every supported date and
/// time library.
#[cfg(feature = "chrono")]
#[cfg_attr(docsrs, doc(cfg(feature = "chrono")))]
#[deprecated(
    since = "4.0.0",
    note = "call `chrono::TimeZone::from_local_datetime` directly"
)]
pub fn from_naive<Tz: chrono::TimeZone>(
    naive_time: chrono::NaiveDateTime,
    timezone: &Tz,
) -> chrono::LocalResult<chrono::DateTime<Tz>> {
    chrono::TimeZone::from_local_datetime(timezone, &naive_time)
}

// These tests search over `chrono` types, so they need that backend.
#[cfg(all(test, feature = "chrono"))]
mod tests {
    use std::hash::{DefaultHasher, Hash, Hasher as _};

    use crate::parser::Seconds;

    use super::*;
    use chrono::{Datelike as _, Local, TimeZone, Timelike as _};
    use chrono_tz::Tz;

    use rstest::rstest;
    #[test]
    fn test_is_time_matching() -> Result<(), CronError> {
        // This pattern is meant to match first second of 9 am on the first day of January.
        let cron = Cron::from_str("0 9 1 1 *")?;
        let time_matching = Local.with_ymd_and_hms(2023, 1, 1, 9, 0, 0).unwrap();
        let time_not_matching = Local.with_ymd_and_hms(2023, 1, 1, 10, 0, 0).unwrap();

        assert!(cron.is_time_matching(&time_matching)?);
        assert!(!cron.is_time_matching(&time_not_matching)?);

        Ok(())
    }

    #[test]
    fn test_last_day_of_february_non_leap_year() -> Result<(), CronError> {
        // This pattern is meant to match every second of 9 am on the last day of February in a non-leap year.
        let cron = Cron::from_str("0 9 L 2 *")?;

        // February 28th, 2023 is the last day of February in a non-leap year.
        let time_matching = Local.with_ymd_and_hms(2023, 2, 28, 9, 0, 0).unwrap();
        let time_not_matching = Local.with_ymd_and_hms(2023, 2, 28, 10, 0, 0).unwrap();
        let time_not_matching_2 = Local.with_ymd_and_hms(2023, 2, 27, 9, 0, 0).unwrap();

        assert!(cron.is_time_matching(&time_matching)?);
        assert!(!cron.is_time_matching(&time_not_matching)?);
        assert!(!cron.is_time_matching(&time_not_matching_2)?);

        Ok(())
    }

    #[test]
    fn test_last_day_of_february_leap_year() -> Result<(), CronError> {
        // This pattern is meant to match every second of 9 am on the last day of February in a leap year.
        let cron = Cron::from_str("0 9 L 2 *")?;

        // February 29th, 2024 is the last day of February in a leap year.
        let time_matching = Local.with_ymd_and_hms(2024, 2, 29, 9, 0, 0).unwrap();
        let time_not_matching = Local.with_ymd_and_hms(2024, 2, 29, 10, 0, 0).unwrap();
        let time_not_matching_2 = Local.with_ymd_and_hms(2024, 2, 28, 9, 0, 0).unwrap();

        assert!(cron.is_time_matching(&time_matching)?);
        assert!(!cron.is_time_matching(&time_not_matching)?);
        assert!(!cron.is_time_matching(&time_not_matching_2)?);

        Ok(())
    }

    #[test]
    fn test_last_friday_of_year() -> Result<(), CronError> {
        // This pattern is meant to match 0:00:00 last friday of current year
        let cron = Cron::from_str("0 0 * * FRI#L")?;

        // February 29th, 2024 is the last day of February in a leap year.
        let time_matching = Local.with_ymd_and_hms(2023, 12, 29, 0, 0, 0).unwrap();

        assert!(cron.is_time_matching(&time_matching)?);

        Ok(())
    }

    #[test]
    fn test_last_friday_of_year_alternative_alpha_syntax() -> Result<(), CronError> {
        // This pattern is meant to match 0:00:00 last friday of current year
        let cron = Cron::from_str("0 0 * * FRIl")?;

        // February 29th, 2024 is the last day of February in a leap year.
        let time_matching = Local.with_ymd_and_hms(2023, 12, 29, 0, 0, 0).unwrap();

        assert!(cron.is_time_matching(&time_matching)?);

        Ok(())
    }

    #[test]
    fn test_last_friday_of_year_alternative_number_syntax() -> Result<(), CronError> {
        // This pattern is meant to match 0:00:00 last friday of current year
        let cron = Cron::from_str("0 0 * * 5L")?;

        // February 29th, 2024 is the last day of February in a leap year.
        let time_matching = Local.with_ymd_and_hms(2023, 12, 29, 0, 0, 0).unwrap();

        assert!(cron.is_time_matching(&time_matching)?);

        Ok(())
    }

    #[test]
    fn test_find_next_occurrence() -> Result<(), CronError> {
        // This pattern is meant to match every minute at 30 seconds past the minute.
        let cron = CronParser::builder()
            .seconds(Seconds::Optional)
            .build()
            .parse("* * * * * *")?;

        // Set the start time to a known value.
        let start_time = Local.with_ymd_and_hms(2023, 1, 1, 0, 0, 29).unwrap();
        // Calculate the next occurrence from the start time.
        let next_occurrence = cron.find_next_occurrence(&start_time, false)?;

        // Verify that the next occurrence is at the expected time.
        let expected_time = Local.with_ymd_and_hms(2023, 1, 1, 0, 0, 30).unwrap();
        assert_eq!(next_occurrence, expected_time);

        Ok(())
    }

    #[test]
    fn test_find_next_minute() -> Result<(), CronError> {
        let cron = Cron::from_str("* * * * *")?;

        // Set the start time to a known value.
        let start_time = Local.with_ymd_and_hms(2023, 1, 1, 0, 0, 29).unwrap();
        // Calculate the next occurrence from the start time.
        let next_occurrence = cron.find_next_occurrence(&start_time, false)?;

        // Verify that the next occurrence is at the expected time.
        let expected_time = Local.with_ymd_and_hms(2023, 1, 1, 0, 1, 0).unwrap();
        assert_eq!(next_occurrence, expected_time);

        Ok(())
    }

    #[test]
    fn test_wrap_month_and_year() -> Result<(), CronError> {
        // This pattern is meant to match every minute at 30 seconds past the minute.
        let cron = CronParser::builder()
            .seconds(Seconds::Optional)
            .build()
            .parse("0 0 15 * * *")?;

        // Set the start time to a known value.
        let start_time = Local.with_ymd_and_hms(2023, 12, 31, 16, 0, 0).unwrap();
        // Calculate the next occurrence from the start time.
        let next_occurrence = cron.find_next_occurrence(&start_time, false)?;

        // Verify that the next occurrence is at the expected time.
        let expected_time = Local.with_ymd_and_hms(2024, 1, 1, 15, 0, 0).unwrap();
        assert_eq!(next_occurrence, expected_time);

        Ok(())
    }

    #[test]
    fn test_weekday_pattern_correct_weekdays() -> Result<(), CronError> {
        let schedule = CronParser::builder()
            .seconds(Seconds::Optional)
            .build()
            .parse("0 0 0 * * 5,6")?;
        let start_time = Local
            .with_ymd_and_hms(2022, 2, 17, 0, 0, 0)
            .single()
            .unwrap();
        let mut next_runs = Vec::new();

        for next in schedule.iter_after(start_time).take(6) {
            next_runs.push(next);
        }

        assert_eq!(next_runs[0].year(), 2022);
        assert_eq!(next_runs[0].month(), 2);
        assert_eq!(next_runs[0].day(), 18);

        assert_eq!(next_runs[1].day(), 19);
        assert_eq!(next_runs[2].day(), 25);
        assert_eq!(next_runs[3].day(), 26);

        assert_eq!(next_runs[4].month(), 3);
        assert_eq!(next_runs[4].day(), 4);
        assert_eq!(next_runs[5].day(), 5);

        Ok(())
    }

    #[test]
    fn test_weekday_pattern_combined_with_day_of_month() -> Result<(), CronError> {
        let schedule = CronParser::builder()
            .seconds(Seconds::Optional)
            .build()
            .parse("59 59 23 2 * 6")?;
        let start_time = Local
            .with_ymd_and_hms(2022, 1, 31, 0, 0, 0)
            .single()
            .unwrap();
        let mut next_runs = Vec::new();

        for next in schedule.iter_after(start_time).take(6) {
            next_runs.push(next);
        }

        assert_eq!(next_runs[0].year(), 2022);
        assert_eq!(next_runs[0].month(), 2);
        assert_eq!(next_runs[0].day(), 2);

        assert_eq!(next_runs[1].month(), 2);
        assert_eq!(next_runs[1].day(), 5);

        assert_eq!(next_runs[2].month(), 2);
        assert_eq!(next_runs[2].day(), 12);

        assert_eq!(next_runs[3].month(), 2);
        assert_eq!(next_runs[3].day(), 19);

        assert_eq!(next_runs[4].month(), 2);
        assert_eq!(next_runs[4].day(), 26);

        assert_eq!(next_runs[5].month(), 3);
        assert_eq!(next_runs[5].day(), 2);

        Ok(())
    }

    #[test]
    fn test_weekday_pattern_alone() -> Result<(), CronError> {
        let schedule = Cron::from_str("15 9 * * mon")?;
        let start_time = Local
            .with_ymd_and_hms(2022, 2, 28, 23, 59, 0)
            .single()
            .unwrap();
        let mut next_runs = Vec::new();

        for next in schedule.iter_after(start_time).take(3) {
            next_runs.push(next);
        }

        assert_eq!(next_runs[0].year(), 2022);
        assert_eq!(next_runs[0].month(), 3);
        assert_eq!(next_runs[0].day(), 7);
        assert_eq!(next_runs[0].hour(), 9);
        assert_eq!(next_runs[0].minute(), 15);

        assert_eq!(next_runs[1].day(), 14);
        assert_eq!(next_runs[1].hour(), 9);
        assert_eq!(next_runs[1].minute(), 15);

        assert_eq!(next_runs[2].day(), 21);
        assert_eq!(next_runs[2].hour(), 9);
        assert_eq!(next_runs[2].minute(), 15);

        Ok(())
    }

    #[test]
    fn test_cron_expression_13w_wed() -> Result<(), CronError> {
        // Parse the cron expression
        let cron = Cron::from_str("0 0 13W * WED")?;

        // Define the start date for the test
        let start_date = Local.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();

        // Define the expected matching dates
        let expected_dates = [
            Local.with_ymd_and_hms(2024, 1, 3, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2024, 1, 10, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2024, 1, 12, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2024, 1, 17, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2024, 1, 24, 0, 0, 0).unwrap(),
        ];

        // Iterate over the expected dates, checking each one
        for (idx, current_date) in cron
            .clone()
            .iter_from(start_date, Direction::Forward)
            .take(5)
            .enumerate()
        {
            assert_eq!(expected_dates[idx], current_date);
        }

        Ok(())
    }

    #[test]
    fn test_cron_expression_31dec_fri() -> Result<(), CronError> {
        // Parse the cron expression
        let cron = CronParser::builder()
            .seconds(Seconds::Required)
            .dom_and_dow(true)
            .build()
            .parse("0 0 0 31 12 FRI")?;

        // Define the start date for the test
        let start_date = Local.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();

        // Define the expected matching dates
        let expected_dates = [
            Local.with_ymd_and_hms(2027, 12, 31, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2032, 12, 31, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2038, 12, 31, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2049, 12, 31, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2055, 12, 31, 0, 0, 0).unwrap(),
        ];

        // Iterate over the expected dates, checking each one
        for (idx, current_date) in cron
            .clone()
            .iter_from(start_date, Direction::Forward)
            .take(5)
            .enumerate()
        {
            assert_eq!(expected_dates[idx], current_date);
        }

        Ok(())
    }

    #[test]
    fn test_cron_parse_invalid_expressions() {
        let invalid_expressions = vec![
            "* * *",
            "invalid",
            "123",
            "0 0 * * * * * *",
            "* * * *",
            "* 60 * * * *",
            "-1 59 * * * *",
            "1- 59 * * * *",
            "0 0 0 5L * *",
            "0 0 0 5#L * *",
        ];
        for expr in invalid_expressions {
            assert!(CronParser::builder()
                .seconds(Seconds::Optional)
                .build()
                .parse(expr)
                .is_err());
        }
    }

    #[test]
    fn test_cron_parse_valid_expressions() {
        let valid_expressions = vec![
            "* * * * *",
            "0 0 * * *",
            "*/10 * * * *",
            "0 0 1 1 *",
            "0 12 * * MON",
            "0 0   * * 1",
            "0 0 1 1,7 * ",
            "00 00 01 * SUN  ",
            "0 0 1-7 * SUN",
            "5-10/2 * * * *",
            "0 0-23/2 * * *",
            "0 12 15-21 * 1-FRI",
            "0 0 29 2 *",
            "0 0 31 * *",
            "*/15 9-17 * * MON-FRI",
            "0 12 * JAN-JUN *",
            "0 0 1,15,L * SUN#L",
            "0 0 2,1 1-6/2 *",
            "0 0 5,L * 5L",
            "0 0 5,L * 7#2",
        ];
        for expr in valid_expressions {
            assert!(Cron::from_str(expr).is_ok());
        }
    }

    #[test]
    fn test_is_time_matching_different_time_zones() -> Result<(), CronError> {
        use chrono::FixedOffset;

        let cron = Cron::from_str("0 12 * * *")?;
        let time_east_matching = FixedOffset::east_opt(3600)
            .expect("Success")
            .with_ymd_and_hms(2023, 1, 1, 12, 0, 0)
            .unwrap(); // UTC+1
        let time_west_matching = FixedOffset::west_opt(3600)
            .expect("Success")
            .with_ymd_and_hms(2023, 1, 1, 12, 0, 0)
            .unwrap(); // UTC-1

        assert!(cron.is_time_matching(&time_east_matching)?);
        assert!(cron.is_time_matching(&time_west_matching)?);

        Ok(())
    }

    #[test]
    fn test_find_next_occurrence_edge_case_inclusive() -> Result<(), CronError> {
        let cron = CronParser::builder()
            .seconds(Seconds::Required)
            .build()
            .parse("59 59 23 * * *")?;
        let start_time = Local.with_ymd_and_hms(2023, 3, 14, 23, 59, 59).unwrap();
        let next_occurrence = cron.find_next_occurrence(&start_time, true)?;
        let expected_time = Local.with_ymd_and_hms(2023, 3, 14, 23, 59, 59).unwrap();
        assert_eq!(next_occurrence, expected_time);
        Ok(())
    }

    #[test]
    fn test_find_next_occurrence_edge_case_exclusive() -> Result<(), CronError> {
        let cron = CronParser::builder()
            .seconds(Seconds::Optional)
            .build()
            .parse("59 59 23 * * *")?;
        let start_time = Local.with_ymd_and_hms(2023, 3, 14, 23, 59, 59).unwrap();
        let next_occurrence = cron.find_next_occurrence(&start_time, false)?;
        let expected_time = Local.with_ymd_and_hms(2023, 3, 15, 23, 59, 59).unwrap();
        assert_eq!(next_occurrence, expected_time);
        Ok(())
    }

    #[test]
    fn test_cron_iterator_large_time_jumps() -> Result<(), CronError> {
        let cron = Cron::from_str("0 0 * * *")?;
        let start_time = Local.with_ymd_and_hms(2020, 1, 1, 0, 0, 0).unwrap();
        let mut iterator = cron.iter_after(start_time);
        let next_run = iterator.nth(365 * 5 + 1); // Jump 5 years ahead
        let expected_time = Local.with_ymd_and_hms(2025, 1, 1, 0, 0, 0).unwrap();
        assert_eq!(next_run, Some(expected_time));
        Ok(())
    }

    #[test]
    fn test_handling_different_month_lengths() -> Result<(), CronError> {
        let cron = Cron::from_str("0 0 L * *")?; // Last day of the month
        let feb_non_leap_year = Local.with_ymd_and_hms(2023, 2, 1, 0, 0, 0).unwrap();
        let feb_leap_year = Local.with_ymd_and_hms(2024, 2, 1, 0, 0, 0).unwrap();
        let april = Local.with_ymd_and_hms(2023, 4, 1, 0, 0, 0).unwrap();

        assert_eq!(
            cron.find_next_occurrence(&feb_non_leap_year, false)?,
            Local.with_ymd_and_hms(2023, 2, 28, 0, 0, 0).unwrap()
        );
        assert_eq!(
            cron.find_next_occurrence(&feb_leap_year, false)?,
            Local.with_ymd_and_hms(2024, 2, 29, 0, 0, 0).unwrap()
        );
        assert_eq!(
            cron.find_next_occurrence(&april, false)?,
            Local.with_ymd_and_hms(2023, 4, 30, 0, 0, 0).unwrap()
        );

        Ok(())
    }

    #[test]
    fn test_cron_iterator_non_standard_intervals() -> Result<(), CronError> {
        let cron = CronParser::builder()
            .seconds(Seconds::Optional)
            .build()
            .parse("*/29 */13 * * * *")?;
        let start_time = Local.with_ymd_and_hms(2023, 1, 1, 0, 0, 0).unwrap();
        let mut iterator = cron.iter_after(start_time);
        let first_run = iterator.next().unwrap();
        let second_run = iterator.next().unwrap();

        assert_eq!(first_run.hour() % 13, 0);
        assert_eq!(first_run.minute() % 29, 0);
        assert_eq!(second_run.hour() % 13, 0);
        assert_eq!(second_run.minute() % 29, 0);

        Ok(())
    }

    #[test]
    fn test_cron_iterator_non_standard_intervals_with_offset() -> Result<(), CronError> {
        let cron = Cron::from_str("7-59/29 2-23/13 * * *")?;
        let start_time = Local.with_ymd_and_hms(2023, 1, 1, 0, 0, 0).unwrap();
        let mut iterator = cron.iter_after(start_time);

        let first_run = iterator.next().unwrap();
        // Expect the first run to be at 02:07 (2 hours and 7 minutes after midnight)
        assert_eq!(first_run.hour(), 2);
        assert_eq!(first_run.minute(), 7);

        let second_run = iterator.next().unwrap();
        // Expect the second run to be at 02:36 (29 minutes after the first run)
        assert_eq!(second_run.hour(), 2);
        assert_eq!(second_run.minute(), 36);

        Ok(())
    }

    // Unusual cron pattern found online, perfect for testing
    #[test]
    fn test_unusual_cron_expression_end_month_start_month_mon() -> Result<(), CronError> {
        use chrono::TimeZone;

        // Parse the cron expression with specified options
        let cron = Cron::from_str("0 0 */31,1-7 */1 MON")?;

        // Define the start date for the test
        let start_date = Local.with_ymd_and_hms(2023, 12, 24, 0, 0, 0).unwrap();

        // Define the expected matching dates
        let expected_dates = vec![
            Local.with_ymd_and_hms(2023, 12, 25, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2024, 1, 2, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2024, 1, 3, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2024, 1, 4, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2024, 1, 5, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2024, 1, 6, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2024, 1, 7, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2024, 1, 8, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2024, 1, 15, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2024, 1, 22, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2024, 1, 29, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2024, 2, 1, 0, 0, 0).unwrap(),
        ];

        // Iterate over the expected dates, checking each one
        let mut idx = 0;
        for current_date in cron
            .iter_from(start_date, Direction::Forward)
            .take(expected_dates.len())
        {
            assert_eq!(expected_dates[idx], current_date);
            idx += 1;
        }

        assert_eq!(idx, 13);

        Ok(())
    }

    // Unusual cron pattern found online, perfect for testing, with dom_and_dow
    #[test]
    fn test_unusual_cron_expression_end_month_start_month_mon_dom_and_dow() -> Result<(), CronError>
    {
        use chrono::TimeZone;

        // Parse the cron expression with specified options
        let cron = CronParser::builder()
            .seconds(Seconds::Optional) // Just to differ as much from the non dom-and-dow test
            .dom_and_dow(true)
            .build()
            .parse("0 0 */31,1-7 */1 MON")?;

        // Define the start date for the test
        let start_date = Local.with_ymd_and_hms(2023, 12, 24, 0, 0, 0).unwrap();

        // Define the expected matching dates
        let expected_dates = [
            Local.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2024, 2, 5, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2024, 3, 4, 0, 0, 0).unwrap(),
        ];

        // Iterate over the expected dates, checking each one
        let mut idx = 0;
        for current_date in cron
            .iter_from(start_date, Direction::Forward)
            .take(expected_dates.len())
        {
            assert_eq!(expected_dates[idx], current_date);
            idx += 1;
        }

        assert_eq!(idx, 3);

        Ok(())
    }

    #[test]
    fn test_cron_expression_29feb_march_fri() -> Result<(), CronError> {
        use chrono::TimeZone;

        // Parse the cron expression with specified options
        let cron = CronParser::builder()
            .seconds(Seconds::Optional) // Just to differ as much from the non dom-and-dow test
            .dom_and_dow(true)
            .build()
            .parse("0 0 29 2-3 FRI")?;

        // Define the start date for the test
        let start_date = Local.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();

        // Define the expected matching dates
        let expected_dates = [
            Local.with_ymd_and_hms(2024, 3, 29, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2030, 3, 29, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2036, 2, 29, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2041, 3, 29, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2047, 3, 29, 0, 0, 0).unwrap(),
        ];

        // Iterate over the expected dates, checking each one
        let mut idx = 0;
        for current_date in cron.iter_from(start_date, Direction::Forward).take(5) {
            assert_eq!(expected_dates[idx], current_date);
            idx += 1;
        }

        assert_eq!(idx, 5);

        Ok(())
    }

    #[test]
    fn test_cron_expression_second_sunday_using_seven() -> Result<(), CronError> {
        use chrono::TimeZone;

        // Parse the cron expression with specified options
        let cron = CronParser::builder()
            .seconds(Seconds::Optional)
            .build()
            .parse("0 0 0 * * 7#2")?;

        // Define the start date for the test
        let start_date = Local.with_ymd_and_hms(2024, 10, 1, 0, 0, 0).unwrap();

        // Define the expected matching dates
        let expected_dates = [
            Local.with_ymd_and_hms(2024, 10, 13, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2024, 11, 10, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2024, 12, 8, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2025, 1, 12, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2025, 2, 9, 0, 0, 0).unwrap(),
        ];

        // Iterate over the expected dates, checking each one
        let mut idx = 0;
        for current_date in cron.iter_from(start_date, Direction::Forward).take(5) {
            assert_eq!(expected_dates[idx], current_date);
            idx += 1;
        }

        assert_eq!(idx, 5);

        Ok(())
    }

    #[test]
    fn test_cron_expression_last_sunday_using_seven() -> Result<(), CronError> {
        use chrono::TimeZone;

        let cron = CronParser::builder()
            .seconds(Seconds::Optional)
            .build()
            .parse("0 0 0 * * 7L")?;

        let start_date = Local.with_ymd_and_hms(2024, 10, 1, 0, 0, 0).unwrap();
        let last_sundays = vec![
            Local.with_ymd_and_hms(2024, 10, 27, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2024, 11, 24, 0, 0, 0).unwrap(),
            Local.with_ymd_and_hms(2024, 12, 29, 0, 0, 0).unwrap(),
        ];
        let dates: Vec<_> = cron
            .iter_from(start_date, Direction::Forward)
            .take(3)
            .collect();
        assert_eq!(dates, last_sundays);

        // A range ending in 7 includes the last Sunday as well
        let cron = Cron::from_str("0 0 * * 6-7#L")?;
        for date in &last_sundays {
            assert!(cron.is_time_matching(date)?, "{date}");
        }

        Ok(())
    }

    #[test]
    fn test_bare_l_in_day_of_week_is_rejected() {
        // A bare `L` has no weekday to apply to, so it used to be dropped: `0 0 * * L`
        // never matched and `0 0 * * 1,L` ran on Mondays only.
        for expr in [
            "0 0 * * L",
            "0 0 * * 1,L",
            "0 0 1 * L",
            "0 0 L * L",
            "0 0 * * l",
        ] {
            assert!(Cron::from_str(expr).is_err(), "{expr}");
            assert!(
                CronParser::builder()
                    .alternative_weekdays(true)
                    .build()
                    .parse(expr)
                    .is_err(),
                "{expr} (alternative weekdays)"
            );
        }

        // `L` keeps working in day-of-month and after a weekday
        for expr in [
            "0 0 L * *",
            "0 0 L * 5",
            "0 0 * * 5L",
            "0 0 * * 5#L",
            "0 0 * * FRI#L",
        ] {
            assert!(Cron::from_str(expr).is_ok(), "{expr}");
        }
    }

    #[test]
    fn test_empty_list_entry_is_rejected() {
        // An empty entry used to be skipped. `0 0 * * +` and `0 , * * *` parsed,
        // but had no values left and never ran, and `0 0 5, * *` was read as `0 0 5 * *`.
        for expr in [
            "0 0 * * +",
            "0 0 1 * +",
            "0 , * * *",
            "0 0 5, * *",
            "0 0 ,5 * *",
            "5,,6 * * * *",
            "5, 0 0 * * *",
            "0 0 * 1, *",
            "0 0 * * MON,",
            "0 0 0 1 1 * 2030,",
        ] {
            assert!(Cron::from_str(expr).is_err(), "{expr}");
        }

        // Lists without an empty entry keep working
        for expr in ["0 0 5,6 * *", "0 0 1 * +MON", "0 0 * * MON,FRI"] {
            assert!(Cron::from_str(expr).is_ok(), "{expr}");
        }
    }

    #[test]
    fn test_text_after_w_is_rejected() {
        // Everything after the `W` used to be dropped, so `15W5` was read as `15W`
        // and `LW5` as `LW`.
        for expr in [
            "0 0 15W5 * *",
            "0 0 1W1 * *",
            "0 0 15WW * *",
            "0 0 LW5 * *",
            "0 0 LWW * *",
        ] {
            assert!(Cron::from_str(expr).is_err(), "{expr}");
        }

        // `W` and `LW` keep working on their own and in a list
        for expr in [
            "0 0 15W * *",
            "0 0 LW * *",
            "0 0 1W,15W,LW * *",
            "0 0 L,LW * *",
        ] {
            assert!(Cron::from_str(expr).is_ok(), "{expr}");
        }
    }

    #[test]
    fn test_text_between_weekday_and_l_is_rejected() {
        // Anything ending in `L` used to be read as the last weekday, so `5#2L`
        // and `5LL` were both read as `5L`.
        for expr in [
            "0 0 * * 5#2L",
            "0 0 * * 5#9L",
            "0 0 * * 5LL",
            "0 0 * * 5#LL",
            "0 0 * * 5#2#L",
            "0 0 * * FRI#2L",
            "0 0 * * FRILL",
            "0 0 * * 1,5#2L",
            "0 0 * * 1-5#2L",
            "0 0 * * 1-5/2#2L",
        ] {
            assert!(Cron::from_str(expr).is_err(), "{expr}");
        }

        // `L` right after the weekday or the `#` keeps working
        for expr in [
            "0 0 * * 5L",
            "0 0 * * 5#L",
            "0 0 * * FRIL",
            "0 0 * * 1#2,5#L",
            "0 0 * * 1-5#L",
            "0 0 * * 1-5/2#L",
        ] {
            assert!(Cron::from_str(expr).is_ok(), "{expr}");
        }
    }

    #[test]
    fn test_l_after_weekday_range_or_step() -> Result<(), CronError> {
        // `L` without `#` used to work after a single weekday only: `5L` was read as
        // `5#L`, but `5-6L` and `1-5/2L` were parse errors.
        let start = Local.with_ymd_and_hms(2024, 3, 1, 0, 0, 0).unwrap();
        for (expr, days) in [
            // The last Friday and Saturday of March, then April
            ("0 0 * * 5-6L", vec![(3, 29), (3, 30), (4, 26), (4, 27)]),
            ("0 0 * * FRI-SATL", vec![(3, 29), (3, 30), (4, 26), (4, 27)]),
            ("0 0 * * 6-7L", vec![(3, 30), (3, 31), (4, 27), (4, 28)]),
            ("0 0 * * 1-5/2L", vec![(3, 25), (3, 27), (3, 29), (4, 24)]),
            ("0 0 * * */3L", vec![(3, 27), (3, 30), (3, 31), (4, 24)]),
            ("0 0 * * 1#1,5-6L", vec![(3, 4), (3, 29), (3, 30), (4, 1)]),
        ] {
            let runs: Vec<_> = Cron::from_str(expr)?
                .iter_from(start, Direction::Forward)
                .take(4)
                .map(|run| (run.month(), run.day()))
                .collect();
            assert_eq!(runs, days, "{expr}");
        }

        // A bare `L` keeps its own error
        let err = Cron::from_str("0 0 * * L").unwrap_err().to_string();
        assert!(err.contains("must follow a weekday"), "{err}");

        // `L` still has to end the entry, and day-of-month has no last weekday
        for expr in [
            "0 0 * * 5-6LL",
            "0 0 * * 5L-6",
            "0 0 * * 5L-6L",
            "0 0 * * 1-5L/2",
            "0 0 * * *L",
            "0 0 5L * *",
            "0 0 1-5L * *",
            "0 0 1-5/2L * *",
        ] {
            assert!(Cron::from_str(expr).is_err(), "{expr}");
        }

        Ok(())
    }

    #[test]
    fn test_specific_and_wildcard_entries() -> Result<(), CronError> {
        let cron = Cron::from_str("15 */2 * 3,5 FRI")?;
        let matching_time = Local.with_ymd_and_hms(2023, 3, 3, 2, 15, 0).unwrap();
        let non_matching_time = Local.with_ymd_and_hms(2023, 3, 3, 3, 15, 0).unwrap();

        assert!(cron.is_time_matching(&matching_time)?);
        assert!(!cron.is_time_matching(&non_matching_time)?);

        Ok(())
    }

    #[test]
    fn test_month_weekday_edge_cases() -> Result<(), CronError> {
        let cron = Cron::from_str("0 0 * 2-3 SUN")?;

        let matching_time = Local.with_ymd_and_hms(2023, 2, 5, 0, 0, 0).unwrap();
        let non_matching_time = Local.with_ymd_and_hms(2023, 2, 5, 0, 0, 1).unwrap();

        assert!(cron.is_time_matching(&matching_time)?);
        assert!(!cron.is_time_matching(&non_matching_time)?);

        Ok(())
    }

    #[test]
    fn test_leap_year() -> Result<(), CronError> {
        let cron = Cron::from_str("0 0 29 2 *")?;
        let leap_year_matching = Local.with_ymd_and_hms(2024, 2, 29, 0, 0, 0).unwrap();

        assert!(cron.is_time_matching(&leap_year_matching)?);

        Ok(())
    }

    #[test]
    fn test_tabs_for_separator() -> Result<(), CronError> {
        let cron = Cron::from_str("0 0   29  2   *")?;
        let leap_year_matching = Local.with_ymd_and_hms(2024, 2, 29, 0, 0, 0).unwrap();

        assert!(cron.is_time_matching(&leap_year_matching)?);

        Ok(())
    }

    #[test]
    fn test_mixed_separators() -> Result<(), CronError> {
        let cron = Cron::from_str("0  0    29  2      *")?;
        let leap_year_matching = Local.with_ymd_and_hms(2024, 2, 29, 0, 0, 0).unwrap();

        assert!(cron.is_time_matching(&leap_year_matching)?);

        Ok(())
    }

    #[test]
    fn test_mixed_leading_separators() -> Result<(), CronError> {
        let cron = Cron::from_str("  0 0 29 2 *")?;
        let leap_year_matching = Local.with_ymd_and_hms(2024, 2, 29, 0, 0, 0).unwrap();

        assert!(cron.is_time_matching(&leap_year_matching)?);

        Ok(())
    }

    #[test]
    fn test_mixed_tailing_separators() -> Result<(), CronError> {
        let cron = Cron::from_str("0 0 29 2 *    ")?;
        let leap_year_matching = Local.with_ymd_and_hms(2024, 2, 29, 0, 0, 0).unwrap();

        assert!(cron.is_time_matching(&leap_year_matching)?);

        Ok(())
    }

    #[test]
    fn test_time_overflow() -> Result<(), CronError> {
        let cron_match = CronParser::builder()
            .seconds(Seconds::Optional)
            .build()
            .parse("59 59 23 31 12 *")?;
        let cron_next = CronParser::builder()
            .seconds(Seconds::Optional)
            .build()
            .parse("0 0 0 1 1 *")?;
        let time_matching = Local.with_ymd_and_hms(2023, 12, 31, 23, 59, 59).unwrap();
        let next_day = Local.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
        let next_match = Local.with_ymd_and_hms(2024, 12, 31, 23, 59, 59).unwrap();

        let is_matching = cron_match.is_time_matching(&time_matching)?;
        let next_occurrence = cron_next.find_next_occurrence(&time_matching, false)?;
        let next_match_occurrence = cron_match.find_next_occurrence(&time_matching, false)?;

        assert!(is_matching);
        assert_eq!(next_occurrence, next_day);
        assert_eq!(next_match_occurrence, next_match);

        Ok(())
    }

    #[test]
    fn test_yearly_recurrence() -> Result<(), CronError> {
        let cron = Cron::from_str("0 0 1 1 *")?;
        let matching_time = Local.with_ymd_and_hms(2023, 1, 1, 0, 0, 0).unwrap();
        let non_matching_time = Local.with_ymd_and_hms(2023, 1, 2, 0, 0, 0).unwrap();

        assert!(cron.is_time_matching(&matching_time)?);
        assert!(!cron.is_time_matching(&non_matching_time)?);

        Ok(())
    }

    /// Utility function used in hashing test
    fn calculate_hash<T: Hash>(t: &T) -> u64 {
        let mut s = DefaultHasher::new();
        t.hash(&mut s);
        s.finish()
    }

    #[rstest]
    // Frequency & Nicknames
    #[case("@hourly", "@daily", false)]
    #[case("@daily", "@weekly", false)]
    #[case("@weekly", "@monthly", false)]
    #[case("@monthly", "@yearly", false)]
    #[case("* * * * *", "@hourly", false)]
    #[case("@annually", "@yearly", true)]
    // Optional Seconds Field (5 vs 6 fields)
    #[case("* * * * * *", "* * * * *", false)]
    #[case("0 12 * * *", "30 0 12 * * *", false)]
    #[case("0 0 * * * *", "@hourly", true)]
    // Field Specificity (Earlier vs. Later)
    #[case("5 * * * * *", "10 * * * * *", false)]
    #[case("15 * * * *", "45 * * * *", false)]
    #[case("* * 8 * *", "* * 18 * *", false)]
    #[case("* * * 1 *", "* * * 6 *", false)]
    #[case("* * * JAN *", "* * * JUL *", false)]
    #[case("* * * * 0", "* * * * 3", false)]
    #[case("* * * * SUN", "* * * * WED", false)]
    #[case("* * * * 7", "* * * * 1", false)]
    // Ranges (`-`)
    #[case("0-29 * * * *", "30-59 * * * *", false)]
    #[case("* * 1-11 * *", "* * 12-23 * *", false)]
    #[case("* * * JAN-JUN *", "* * * JUL-DEC *", false)]
    #[case("* * * * MON-WED", "* * * * THU-SAT", false)]
    #[case("* * * * *", "0-5 * * * *", false)]
    // Steps (`/`)
    #[case("*/15 * * * *", "*/30 * * * *", false)]
    #[case("0-59/10 * * * *", "5-59/10 * * * *", false)]
    #[case("* * 1-10/2 * *", "* * 1-10/3 * *", false)]
    #[case("* * * * *", "*/2 * * * *", false)]
    // Lists (`,`)
    #[case("0,10,20 * * * *", "30,40,50 * * * *", false)]
    #[case("* * * * MON,WED,FRI", "* * * * TUE,THU,SAT", false)]
    // Equivalency & Wildcards
    #[case("* * * ? * ?", "* * * * * *", true)]
    #[case("@monthly", "0 0 1 * *", true)]
    #[case("* * * * 1,3,5", "* * * * MON,WED,FRI", true)]
    #[case("* * * mar *", "* * * 3 *", true)]
    // Day-of-Month vs. Day-of-Week
    #[case("0 0 * * 1", "0 0 15 * *", false)]
    #[case("0 0 1 * *", "0 0 1 * 1", false)]
    // Special Character `L` (Last)
    #[case("* * 1 * *", "* * L * *", false)]
    #[case("* * L FEB *", "* * L MAR *", false)]
    #[case("* * * * 1#L", "* * * * 2#L", false)]
    #[case("* * * * 4#L", "* * * * FRI#L", false)]
    // Special Character `W` (Weekday)
    #[case("* * 1W * *", "* * 1 * *", false)]
    #[case("* * 15W * *", "* * 16W * *", false)]
    // Special Character `#` (Nth Weekday)
    #[case("* * * * 1#2", "* * * * 1#1", false)]
    #[case("* * * * TUE#4", "* * * * TUE#2", false)]
    #[case("* * * * 5#1", "* * * * FRI#1", true)]
    #[case("* * * * MON#1", "* * * * TUE#1", false)]
    // Complex Combinations
    #[case("0 10 * * MON#2", "0 10 1-7 * MON", false)]
    #[case("*/10 8-10 * JAN,DEC 1-5", "0 12 * * 6", false)]
    fn test_comparison_and_hash(
        #[case] pattern_1: &str,
        #[case] pattern_2: &str,
        #[case] equal: bool,
    ) {
        use crate::parser::Seconds;

        eprintln!("Parsing {pattern_1}");
        let cron_1 = Cron::from_str(pattern_1).unwrap_or_else(|err| {
            eprintln!(
                "Initial parse attempt failed ({err}). Trying again but with allowed seconds."
            );
            CronParser::builder()
                .seconds(Seconds::Required)
                .build()
                .parse(pattern_1)
                .unwrap()
        });

        eprintln!("Parsing {pattern_2}");
        let cron_2 = Cron::from_str(pattern_2).unwrap_or_else(|err| {
            eprintln!(
                "Initial parse attempt failed ({err}). Trying again but with allowed seconds."
            );
            CronParser::builder()
                .seconds(Seconds::Required)
                .build()
                .parse(pattern_2)
                .unwrap()
        });

        assert_eq!(
            cron_1 == cron_2,
            equal,
            "Equality relation between both patterns is not {equal}. {cron_1} != {cron_2}."
        );
        assert_eq!(
            calculate_hash(&cron_1) == calculate_hash(&cron_2),
            equal,
            "Hashes don't respect quality relation"
        );

        if !equal {
            assert!(
                cron_1 > cron_2,
                "Ordering between first an second pattern is wrong"
            );
        }

        #[expect(clippy::eq_op, reason = "Want to check Eq is correctly implemented")]
        {
            assert!(
                cron_1 == cron_1,
                "Eq implementation is incorrect for first patter"
            );
            assert!(
                cron_2 == cron_2,
                "Eq implementation is incorrect for second patter"
            );
        }
    }

    /// KNOWN BUG: these patterns are technically identical but the current
    /// `PartialEq` implementation doesn't respect that.
    #[rstest]
    #[case("0 0 1-7 * 1", "0 0 * * 1#1")]
    #[case("0 0 8-14 * MON", "0 0 * * MON#2")]
    #[should_panic(expected = "Patterns are not equal")]
    fn failed_equality(#[case] pattern_1: &str, #[case] pattern_2: &str) {
        let cron_1 = Cron::from_str(pattern_1).unwrap();
        let cron_2 = Cron::from_str(pattern_2).unwrap();
        assert!(cron_1 == cron_2, "Patterns are not equal");
    }

    #[test]
    fn test_find_previous_occurrence() -> Result<(), CronError> {
        let cron = Cron::from_str("* * * * *")?;
        let start_time = Local.with_ymd_and_hms(2023, 1, 1, 0, 1, 30).unwrap();
        let prev_occurrence = cron.find_previous_occurrence(&start_time, false)?;
        let expected_time = Local.with_ymd_and_hms(2023, 1, 1, 0, 1, 0).unwrap();
        assert_eq!(prev_occurrence, expected_time);
        Ok(())
    }

    #[test]
    fn test_find_previous_occurrence_inclusive() -> Result<(), CronError> {
        let cron = Cron::from_str("* * * * *")?;
        let start_time = Local.with_ymd_and_hms(2023, 1, 1, 0, 1, 0).unwrap();
        let prev_occurrence = cron.find_previous_occurrence(&start_time, true)?;
        assert_eq!(prev_occurrence, start_time);
        Ok(())
    }

    #[test]
    fn test_wrap_year_backwards() -> Result<(), CronError> {
        let cron = Cron::from_str("0 0 1 1 *")?; // Jan 1st, 00:00
        let start_time = Local.with_ymd_and_hms(2024, 1, 1, 0, 0, 1).unwrap();
        let prev_occurrence = cron.find_previous_occurrence(&start_time, false)?;
        let expected_time = Local.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
        assert_eq!(prev_occurrence, expected_time);

        let start_time_2 = Local.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
        let prev_occurrence_2 = cron.find_previous_occurrence(&start_time_2, false)?;
        let expected_time_2 = Local.with_ymd_and_hms(2023, 1, 1, 0, 0, 0).unwrap();
        assert_eq!(prev_occurrence_2, expected_time_2);
        Ok(())
    }

    #[test]
    fn test_find_occurrence_at_min_year_limit() -> Result<(), CronError> {
        // This pattern matches at midnight on January 1st every year.
        let cron = Cron::from_str("0 0 1 1 *")?;

        // Start the search just after midnight on the first day of the minimum allowed year.
        let start_time = Local
            .with_ymd_and_hms(YEAR_LOWER_LIMIT, 1, 1, 0, 0, 1)
            .unwrap();

        // Find the previous occurrence, which should be exactly at the start of the minimum year.
        let prev_occurrence = cron.find_previous_occurrence(&start_time, false)?;
        let expected_time = Local
            .with_ymd_and_hms(YEAR_LOWER_LIMIT, 1, 1, 0, 0, 0)
            .unwrap();
        assert_eq!(prev_occurrence, expected_time);

        // Searching past the limit will return TimeSearchLimitExceeded.
        let result = cron.find_previous_occurrence(&expected_time, false);
        assert!(matches!(result, Err(CronError::TimeSearchLimitExceeded)));

        Ok(())
    }

    #[test]
    fn test_find_occurrence_at_max_year_limit() -> Result<(), CronError> {
        // This pattern matches at midnight on January 1st every year.
        let cron = Cron::from_str("0 0 1 1 *")?;

        // Start the search late in the year just before the upper limit.
        let start_time = Local
            .with_ymd_and_hms(YEAR_UPPER_LIMIT - 1, 12, 31, 23, 59, 59)
            .unwrap();

        let next_occurrence = cron.find_next_occurrence(&start_time, false)?;
        let expected_time = Local
            .with_ymd_and_hms(YEAR_UPPER_LIMIT, 1, 1, 0, 0, 0)
            .unwrap();
        assert_eq!(next_occurrence, expected_time);

        // Any search beyond the maximum year limit should fail.
        let result = cron.find_next_occurrence(&expected_time, false);
        assert!(matches!(result, Err(CronError::TimeSearchLimitExceeded)));

        Ok(())
    }

    #[test]
    fn test_weekday_for_historical_date_1831() -> Result<(), CronError> {
        // This pattern should match at midnight every Sunday.
        let cron = Cron::from_str("0 0 * * SUN")?;

        // June 5, 1831 was a Sunday.
        let matching_sunday = Local.with_ymd_and_hms(1831, 6, 5, 0, 0, 0).unwrap();

        // June 6, 1831 was a Monday.
        let non_matching_monday = Local.with_ymd_and_hms(1831, 6, 6, 0, 0, 0).unwrap();

        // Verify that the Sunday matches and the Monday does not.
        assert!(
            cron.is_time_matching(&matching_sunday)?,
            "Should match on Sunday, June 5, 1831"
        );
        assert!(
            !cron.is_time_matching(&non_matching_monday)?,
            "Should not match on Monday, June 6, 1831"
        );

        Ok(())
    }

    #[test]
    fn test_find_next_occurrence_with_year_range_outside_start() {
        let cron = Cron::from_str("0 0 0 1 1 * 2080-2085").unwrap();

        let start_time = Local.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();

        let next_occurrence = cron.find_next_occurrence(&start_time, false).unwrap();
        let expected_time = Local.with_ymd_and_hms(2080, 1, 1, 0, 0, 0).unwrap();

        assert_eq!(
            next_occurrence, expected_time,
            "Iterator should jump forward to the correct year."
        );
    }

    #[test]
    fn test_find_previous_occurrence_with_year_range_outside_start() {
        let cron = Cron::from_str("0 0 0 1 1 * 2030-2035").unwrap();

        let start_time = Local.with_ymd_and_hms(2050, 1, 1, 0, 0, 0).unwrap();

        let prev_occurrence = cron.find_previous_occurrence(&start_time, false).unwrap();
        let expected_time = Local.with_ymd_and_hms(2035, 1, 1, 0, 0, 0).unwrap();

        assert_eq!(
            prev_occurrence, expected_time,
            "Iteratorn should jump backwards to the correct year."
        );
    }

    // --- DST Gap (Spring Forward) Tests ---
    #[test]
    fn test_dst_gap_fixed_time_job() -> Result<(), CronError> {
        // Europe/Stockholm: 2025-03-30 02:00:00 (CET) -> 03:00:00 (CEST)
        // The hour 02:00-02:59:59 does not exist.
        let timezone: Tz = "Europe/Stockholm".parse().unwrap();

        // Fixed-Time Job: Scheduled for 02:30:00, which falls in the gap.
        // According to spec: Should execute at the first valid second/minute immediately following the gap (03:00:00).
        let cron = Cron::from_str("0 30 2 * * *")?; // 02:30:00
        let start_time = timezone.with_ymd_and_hms(2025, 3, 30, 1, 59, 59).unwrap(); // Just before the gap

        let next_occurrence = cron.find_next_occurrence(&start_time, false)?;

        // The hour 02:00-02:59:59 does not exist.
        // According to spec: Should execute at the first valid second/minute immediately following the gap (03:00:00).
        let expected_time = timezone.with_ymd_and_hms(2025, 3, 30, 3, 0, 0).unwrap();
        assert_eq!(
            next_occurrence, expected_time,
            "Fixed-time job in DST gap should execute on the next valid occurrence of its pattern."
        );
        Ok(())
    }

    #[test]
    fn test_dst_gap_interval_wildcard_job_minute() -> Result<(), CronError> {
        // Europe/Stockholm: 2025-03-30 02:00:00 (CET) -> 03:00:00 (CEST)
        // The hour 02:00-02:59:59 does not exist.
        let timezone: Tz = "Europe/Stockholm".parse().unwrap();

        // Interval/Wildcard Job: Every 5 minutes, scheduled at 02:05, 02:10, etc.
        // These should be skipped. Next run should be relative to new wall clock time.
        let cron = Cron::from_str("0 */5 * * * *")?; // Every 5 minutes
        let start_time = timezone.with_ymd_and_hms(2025, 3, 30, 1, 59, 59).unwrap(); // Just before the gap

        let next_occurrence = cron.find_next_occurrence(&start_time, false)?;
        // After 01:59:59, clock jumps to 03:00:00.
        // The next 5-minute interval after 03:00:00 is 03:00:00 itself (03:00 is a multiple of 5).
        let expected_time = timezone.with_ymd_and_hms(2025, 3, 30, 3, 0, 0).unwrap();

        assert_eq!(
            next_occurrence, expected_time,
            "Interval job in DST gap should skip the gap and resume relative to new wall time."
        );
        Ok(())
    }

    #[test]
    fn test_dst_gap_interval_wildcard_job_second() -> Result<(), CronError> {
        // Europe/Stockholm: 2025-03-30 02:00:00 (CET) -> 03:00:00 (CEST)
        // The hour 02:00-02:59:59 does not exist.
        let timezone: Tz = "Europe/Stockholm".parse().unwrap();

        // Interval/Wildcard Job: Every second
        let cron = Cron::from_str("* * * * * *")?; // Every second
        let start_time = timezone.with_ymd_and_hms(2025, 3, 30, 1, 59, 59).unwrap(); // Just before the gap

        let next_occurrence = cron.find_next_occurrence(&start_time, false)?;
        // After 01:59:59, clock jumps to 03:00:00.
        // The next second is 03:00:00.
        let expected_time = timezone.with_ymd_and_hms(2025, 3, 30, 3, 0, 0).unwrap();

        assert_eq!(
            next_occurrence, expected_time,
            "Every second job in DST gap should jump to the first valid second after the gap."
        );
        Ok(())
    }

    // --- DST Overlap (Fall Back) Tests ---

    #[test]
    fn test_dst_overlap_fixed_time_job() -> Result<(), CronError> {
        // Europe/Stockholm: 2025-10-26 03:00:00 (CEST) -> 02:00:00 (CET)
        // The hour 02:00-02:59:59 occurs twice.
        // First occurrence: 02:00:00-02:59:59 CEST
        // Second occurrence: 02:00:00-02:59:59 CET (after fallback from 03:00 CEST)
        let timezone: Tz = "Europe/Stockholm".parse().unwrap();

        // Fixed-Time Job: Scheduled for 02:30:00.
        // Should execute only once, at its first occurrence (CEST).
        let cron = Cron::from_str("0 30 2 * * *")?; // 02:30:00
        let start_time = timezone.with_ymd_and_hms(2025, 10, 26, 1, 59, 59).unwrap(); // Just before the repeated hour

        // First expected run: 02:30:00 CEST
        let first_occurrence = cron.find_next_occurrence(&start_time, false)?;
        let expected_first_time = timezone
            .with_ymd_and_hms(2025, 10, 26, 2, 30, 0)
            .earliest()
            .unwrap(); // This is 02:30 CEST
        assert_eq!(
            first_occurrence, expected_first_time,
            "Fixed-time job in DST overlap should run at first occurrence."
        );

        // Check that it does NOT run again for the second occurrence of 02:30:00 (CET)
        // Start search just after the first occurrence of 02:30:00 CEST.
        // The naive_time 02:30:00 is ambiguous, so after `first_occurrence`, the next naive_time is 02:30:01.
        // We need to advance past the entire ambiguous period.
        let _next_search_start = timezone
            .with_ymd_and_hms(2025, 10, 26, 2, 59, 59)
            .earliest()
            .unwrap(); // End of first 2am hour (CEST)
        let next_search_start_after_overlap =
            timezone.with_ymd_and_hms(2025, 10, 26, 3, 0, 0).unwrap(); // Start of the *second* 2am hour (CET)

        // Find the next occurrence after the *entire* ambiguous period.
        // The next 02:30:00 will be on the next day.
        let next_occurrence_after_overlap =
            cron.find_next_occurrence(&next_search_start_after_overlap, false)?;
        let expected_next_day = timezone.with_ymd_and_hms(2025, 10, 27, 2, 30, 0).unwrap(); // Next day at 02:30 CET

        assert_eq!(
            next_occurrence_after_overlap, expected_next_day,
            "Fixed-time job should not re-run during the repeated hour."
        );
        Ok(())
    }

    #[test]
    fn test_dst_overlap_interval_wildcard_job() -> Result<(), CronError> {
        // Europe/Stockholm: 2025-10-26 03:00:00 (CEST) -> 02:00:00 (CET)
        // The hour 02:00-02:59:59 occurs twice.
        let timezone: Tz = "Europe/Stockholm".parse().unwrap();

        // Interval/Wildcard Job: Every minute
        // Should execute for both occurrences of each minute in the repeated hour.
        let cron = Cron::from_str("0 * * * * *")?; // Every minute at 0 seconds
        let start_time = timezone.with_ymd_and_hms(2025, 10, 26, 1, 59, 59).unwrap(); // Just before the repeated hour

        let mut occurrences = Vec::new();
        let mut iter = cron.iter_after(start_time);

        // Collect occurrences for the repeated hour (02:00:00 to 02:59:00 twice)
        // We expect two entries for each minute from 02:00 to 02:59.
        // The iterator runs in real order: the whole CEST hour first, then
        // the whole CET hour.
        // So, 60 minutes * 2 occurrences = 120 entries.
        for _ in 0..120 {
            if let Some(time) = iter.next() {
                occurrences.push(time);
            } else {
                break;
            }
        }

        assert_eq!(
            occurrences.len(),
            120,
            "Interval job in DST overlap should run for both occurrences of each minute."
        );

        // Verify occurrences for each minute
        for m in 0..60 {
            // m is u32
            let naive_time_m_00 = chrono::NaiveDateTime::new(
                chrono::NaiveDate::from_ymd_opt(2025, 10, 26).unwrap(),
                chrono::NaiveTime::from_hms_opt(2, m, 0).unwrap(),
            );
            let ambiguous_m_00 = timezone.from_local_datetime(&naive_time_m_00);

            // Assert CEST occurrence (earliest)
            assert_eq!(
                occurrences[m as usize],
                ambiguous_m_00.earliest().unwrap(),
                "Minute {m}: CEST occurrence mismatch"
            );

            // Assert CET occurrence (latest)
            assert_eq!(
                occurrences[(60 + m) as usize],
                ambiguous_m_00.latest().unwrap(),
                "Minute {m}: CET occurrence mismatch"
            );
        }

        // And the whole run moves forward, one instant at a time.
        assert_moves_one_way(&occurrences, Direction::Forward);

        Ok(())
    }

    // Europe/Paris on 2024-10-27: the clock goes 03:00 CEST back to 02:00
    // CET, so every wall clock time from 02:00 to 02:59:59 happens twice.
    fn cest(hour: u32, minute: u32, second: u32) -> chrono::DateTime<Tz> {
        chrono_tz::Europe::Paris
            .with_ymd_and_hms(2024, 10, 27, hour, minute, second)
            .earliest()
            .expect("the test time must exist")
    }

    fn cet(hour: u32, minute: u32, second: u32) -> chrono::DateTime<Tz> {
        chrono_tz::Europe::Paris
            .with_ymd_and_hms(2024, 10, 27, hour, minute, second)
            .latest()
            .expect("the test time must exist")
    }

    #[track_caller]
    fn assert_moves_one_way(times: &[chrono::DateTime<Tz>], direction: Direction) {
        for pair in times.windows(2) {
            let moved_the_right_way = match direction {
                Direction::Forward => pair[0] < pair[1],
                Direction::Backward => pair[0] > pair[1],
            };
            assert!(
                moved_the_right_way,
                "a {direction:?} search went the other way, from {} to {}",
                pair[0], pair[1]
            );
        }
    }

    #[test]
    fn dst_overlap_search_starts_from_the_half_it_is_given() -> Result<(), CronError> {
        let cron = Cron::from_str("* * * * *")?;

        // A search from the later 02:30 must not answer with the earlier
        // one, which is already in the past.
        assert_eq!(
            cron.find_next_occurrence(&cet(2, 30, 0), false)?,
            cet(2, 31, 0)
        );
        assert_eq!(
            cron.find_next_occurrence(&cest(2, 30, 0), false)?,
            cest(2, 31, 0)
        );

        // And the same going backwards.
        assert_eq!(
            cron.find_previous_occurrence(&cet(2, 30, 0), false)?,
            cet(2, 29, 0)
        );
        assert_eq!(
            cron.find_previous_occurrence(&cest(2, 30, 0), false)?,
            cest(2, 29, 0)
        );

        // Crossing from one half to the other keeps real order.
        assert_eq!(
            cron.find_next_occurrence(&cest(2, 59, 0), false)?,
            cet(2, 0, 0)
        );
        assert_eq!(
            cron.find_previous_occurrence(&cet(2, 0, 0), false)?,
            cest(2, 59, 0)
        );

        // A time outside the repeated range meets the half nearest to it.
        assert_eq!(
            cron.find_next_occurrence(&cest(1, 59, 0), false)?,
            cest(2, 0, 0)
        );
        assert_eq!(
            cron.find_previous_occurrence(&cet(3, 0, 0), false)?,
            cet(2, 59, 0)
        );

        Ok(())
    }

    #[test]
    fn dst_overlap_iterators_run_through_both_halves_in_order() -> Result<(), CronError> {
        let cron = Cron::from_str("* * * * *")?;

        // Forward from the last minute before the repeated range: 60 CEST
        // minutes, then 60 CET minutes, then 03:00.
        let forward: Vec<_> = cron.iter_after(cest(1, 59, 0)).take(121).collect();
        assert_moves_one_way(&forward, Direction::Forward);
        assert_eq!(forward[0], cest(2, 0, 0));
        assert_eq!(forward[59], cest(2, 59, 0));
        assert_eq!(forward[60], cet(2, 0, 0));
        assert_eq!(forward[119], cet(2, 59, 0));
        assert_eq!(forward[120], cet(3, 0, 0));

        // Backward from the first minute after it, in the mirror order.
        let mut backward: Vec<_> = cron.iter_before(cet(3, 0, 0)).take(121).collect();
        assert_moves_one_way(&backward, Direction::Backward);
        assert_eq!(backward[0], cet(2, 59, 0));
        assert_eq!(backward[59], cet(2, 0, 0));
        assert_eq!(backward[60], cest(2, 59, 0));
        assert_eq!(backward[119], cest(2, 0, 0));
        assert_eq!(backward[120], cest(1, 59, 0));

        // The two runs cover the same instants.
        backward.reverse();
        assert_eq!(&backward[1..], &forward[..120]);

        Ok(())
    }

    #[test]
    fn dst_overlap_starting_mid_range_stays_on_its_own_half() -> Result<(), CronError> {
        let cron = Cron::from_str("*/15 * * * *")?;

        // From the middle of the CEST half, the next quarter hour is the first
        // CET one, because the CEST half has no quarter hour left.
        let forward: Vec<_> = cron.iter_after(cest(2, 45, 0)).take(5).collect();
        assert_moves_one_way(&forward, Direction::Forward);
        assert_eq!(
            forward,
            vec![
                cet(2, 0, 0),
                cet(2, 15, 0),
                cet(2, 30, 0),
                cet(2, 45, 0),
                cet(3, 0, 0)
            ]
        );

        // And from the start of the CET half, the previous quarter hour is the
        // last CEST one.
        let backward: Vec<_> = cron.iter_before(cet(2, 0, 0)).take(4).collect();
        assert_moves_one_way(&backward, Direction::Backward);
        assert_eq!(
            backward,
            vec![
                cest(2, 45, 0),
                cest(2, 30, 0),
                cest(2, 15, 0),
                cest(2, 0, 0)
            ]
        );

        Ok(())
    }

    #[test]
    fn dst_overlap_fixed_time_job_runs_once_from_either_half() -> Result<(), CronError> {
        // A job pinned to one time of day runs once when that time happens
        // twice, at the earlier of the two instants.
        let cron = Cron::from_str("30 2 * * *")?;

        assert_eq!(
            cron.find_next_occurrence(&cest(1, 0, 0), false)?,
            cest(2, 30, 0)
        );

        // Once it has run, neither half offers it again that day.
        let next_day = chrono_tz::Europe::Paris
            .with_ymd_and_hms(2024, 10, 28, 2, 30, 0)
            .unwrap();
        assert_eq!(cron.find_next_occurrence(&cest(2, 30, 0), false)?, next_day);
        assert_eq!(cron.find_next_occurrence(&cet(2, 45, 0), false)?, next_day);

        // A backward search names the same instant, not the CET one.
        assert_eq!(
            cron.find_previous_occurrence(&cet(4, 0, 0), false)?,
            cest(2, 30, 0)
        );

        // From the later half, before the job's wall clock time: forward, the
        // job's one instant is already in the past; backward, it is the answer.
        assert_eq!(cron.find_next_occurrence(&cet(2, 0, 0), false)?, next_day);
        assert_eq!(
            cron.find_previous_occurrence(&cet(2, 15, 0), false)?,
            cest(2, 30, 0)
        );

        Ok(())
    }

    #[test]
    fn dst_overlap_fixed_time_match_in_a_later_overlap_still_counts() -> Result<(), CronError> {
        // The next 26 October with a 02:30 is 2025-10-26, itself a fall-back
        // day. Starting on the later half of the 2024 range must not
        // disqualify the 2025 match, which runs at its own earlier instant.
        let cron = Cron::from_str("30 2 26 10 *")?;
        let expected = chrono_tz::Europe::Paris
            .with_ymd_and_hms(2025, 10, 26, 2, 30, 0)
            .earliest()
            .expect("the test time must exist");
        assert_eq!(cron.find_next_occurrence(&cet(2, 45, 0), false)?, expected);
        Ok(())
    }

    #[test]
    fn dst_overlap_crossing_ignores_a_match_in_a_later_overlap() -> Result<(), CronError> {
        // On the earlier half, the pattern's next wall clock match is a year
        // on, in the 2025 fall-back range. The near later half still wins:
        // its 02:00 comes nineteen minutes after the start.
        let cron = Cron::from_str("*/20 2 26-27 10 *")?;
        assert_eq!(
            cron.find_next_occurrence(&cest(2, 41, 0), false)?,
            cet(2, 0, 0)
        );
        Ok(())
    }

    #[test]
    fn iteration_steps_over_no_matching_time() -> Result<(), CronError> {
        // The iterator resumes from the instant it just returned, so a pattern
        // that matches every second gives every second.
        let cron = CronParser::builder()
            .seconds(Seconds::Optional)
            .build()
            .parse("* * * * * *")?;
        let start = chrono::NaiveDate::from_ymd_opt(2024, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap();

        let seconds: Vec<_> = cron
            .iter_after(start)
            .take(5)
            .map(|time| time.second())
            .collect();
        assert_eq!(seconds, vec![1, 2, 3, 4, 5]);

        // Including the start time itself when the search is inclusive.
        let from_start: Vec<_> = cron
            .iter_from(start, Direction::Forward)
            .take(3)
            .map(|time| time.second())
            .collect();
        assert_eq!(from_start, vec![0, 1, 2]);

        Ok(())
    }

    #[test]
    fn test_dst_overlap_interval_wildcard_job_hour_step() -> Result<(), CronError> {
        // Europe/Stockholm: 2025-10-26 03:00:00 (CEST) -> 02:00:00 (CET)
        // The hour 02:00-02:59:59 occurs twice.
        let timezone: Tz = "Europe/Stockholm".parse().unwrap();

        // Interval/Wildcard Job: Every 2 hours, at 0 minutes and 0 seconds
        let cron = Cron::from_str("0 0 */2 * * *")?; // Every 2 hours
        let start_time = timezone.with_ymd_and_hms(2025, 10, 26, 0, 0, 0).unwrap(); // Start at midnight

        let mut iter = cron.iter_from(start_time, Direction::Forward);

        // Expected sequence:
        // 00:00:00 (CEST)
        // 02:00:00 (CEST) - first occurrence of 2 AM
        // 02:00:00 (CET) - the second occurrence of 2 AM
        // 04:00:00 (CET) - next 2-hour interval after the second 2 AM

        let first_run = iter.next().unwrap(); // 00:00:00 CEST
        let second_run = iter.next().unwrap(); // 02:00:00 CEST
        let third_run = iter.next().unwrap(); // 02:00:00 CET (the second occurrence of 2 AM)
        let fourth_run = iter.next().unwrap(); // 04:00:00 CET (next 2-hour interval after the second 2 AM)

        let naive_time_2_00 = chrono::NaiveDateTime::new(
            chrono::NaiveDate::from_ymd_opt(2025, 10, 26).unwrap(),
            chrono::NaiveTime::from_hms_opt(2, 0, 0).unwrap(),
        );
        let ambiguous_2_00 = timezone.from_local_datetime(&naive_time_2_00);

        assert_eq!(
            first_run,
            timezone.with_ymd_and_hms(2025, 10, 26, 0, 0, 0).unwrap()
        );
        assert_eq!(second_run, ambiguous_2_00.earliest().unwrap()); // First 2 AM (CEST)
        assert_eq!(third_run, ambiguous_2_00.latest().unwrap()); // Second 2 AM (CET)
        assert_eq!(
            fourth_run,
            timezone.with_ymd_and_hms(2025, 10, 26, 4, 0, 0).unwrap()
        ); // 4 AM CET - this is not ambiguous, so earlier() is fine

        Ok(())
    }

    #[test]
    fn weekday_stays_in_step_over_a_long_search() -> Result<(), CronError> {
        // The search carries the weekday from the start time and moves it by
        // the number of days each step covers, so a drift of even one day would
        // only show after the search has crossed many months. Walk far enough
        // to cross leap years in both directions and check every result against
        // chrono.
        let start = chrono::Utc.with_ymd_and_hms(2023, 1, 1, 0, 0, 0).unwrap();
        for (pattern, expected) in [
            ("0 0 * * FRI", chrono::Weekday::Fri),
            ("0 0 * * SUN", chrono::Weekday::Sun),
        ] {
            let cron = Cron::from_str(pattern)?;
            let forwards = cron.iter_after(start).take(300);
            let backwards = cron.iter_before(start).take(300);
            for occurrence in forwards.chain(backwards) {
                assert_eq!(
                    occurrence.weekday(),
                    expected,
                    "{pattern} matched {occurrence}"
                );
            }
        }
        Ok(())
    }

    #[test]
    fn nth_and_last_weekday_hold_across_months() -> Result<(), CronError> {
        // "the third Wednesday" and "the last Monday" both read the weekday of
        // days other than the one being tested, so they catch a weekday that
        // has drifted within a month as well as across one.
        let start = chrono::Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();

        for occurrence in Cron::from_str("0 0 * * WED#3")?.iter_after(start).take(60) {
            assert_eq!(occurrence.weekday(), chrono::Weekday::Wed);
            assert!(
                (15..=21).contains(&occurrence.day()),
                "the third Wednesday falls between the 15th and the 21st, got {occurrence}"
            );
        }

        for occurrence in Cron::from_str("0 0 * * MONL")?.iter_after(start).take(60) {
            assert_eq!(occurrence.weekday(), chrono::Weekday::Mon);
            let a_week_later = occurrence + chrono::Duration::days(7);
            assert_ne!(
                a_week_later.month(),
                occurrence.month(),
                "the last Monday has no Monday after it in the same month, got {occurrence}"
            );
        }

        Ok(())
    }
}

// Serialisation works on the pattern alone, so these tests need no backend.
#[cfg(all(test, feature = "serde"))]
mod serde_tests {
    use std::str::FromStr as _;

    use serde_test::{assert_de_tokens_error, assert_tokens, Token};

    use crate::Cron;

    #[test]
    fn test_serde_tokens() {
        let cron = Cron::from_str("0 0 * * *").expect("should be valid pattern");
        assert_tokens(&cron.to_string(), &[Token::Str("0 0 * * *")]);
    }

    #[test]
    fn test_shorthand_serde_tokens() {
        let expressions = [
            ("@daily", "0 0 * * *"),
            ("0 12 * * MON", "0 12 * * 1"),
            ("*/15 9-17 * * MON-FRI", "*/15 9-17 * * 1-5"),
        ];
        for (shorthand, expected) in expressions.iter() {
            let cron = Cron::from_str(shorthand).expect("should be valid pattern");
            assert_tokens(&cron.to_string(), &[Token::Str(expected)]);
        }
    }

    #[test]
    fn test_invalid_serde_tokens() {
        assert_de_tokens_error::<Cron>(
            &[Token::Str("Invalid cron pattern")],
            "Invalid pattern: Pattern must have between 5 and 7 fields.",
        );
    }
}
