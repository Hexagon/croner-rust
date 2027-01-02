# Changelog

## [Unreleased]

### Fixed
- `find_previous_occurrence` and `iter_before` no longer skip a run in the second the search starts in when the start time has a fraction of a second, as `Utc::now()` does. At 12:00:00.5, the previous run of `0 12 * * *` was yesterday's; it is now today's at 12:00:00. A start at exactly 12:00:00 still gives yesterday's run. Matches croner for JavaScript ([#127](https://github.com/Hexagon/croner-rust/issues/127), fixed in [#128](https://github.com/Hexagon/croner-rust/pull/128) by @bardrop).

## [5.1.3] - 2026-12-28

### Fixed
- `L` without `#` is now accepted after a weekday range or step, as in croner for JavaScript. `5L` was read as `5#L`, but `0 0 * * 5-6L` and `0 0 * * MON-FRIL` failed with "Invalid end of range." and `0 0 * * 1-5/2L` with "Invalid step.". They now mean the same as `5-6#L`, `MON-FRI#L` and `1-5/2#L`, which already worked ([#121](https://github.com/Hexagon/croner-rust/issues/121)).
- With `sloppy_ranges`, a day-of-week step from a number now stops at Saturday (6), as in croner for JavaScript. 7 is another name for Sunday, so `0 0 * * 5/2` matched Friday and Sunday, and `5/2#L` and `5/2L` matched the last Friday and the last Sunday. They now match Friday only. `*/2` and patterns with `alternative_weekdays`, where 7 is Saturday, do not change ([#123](https://github.com/Hexagon/croner-rust/issues/123)).

## [5.1.2] - 2026-12-23

### Fixed
- A day-of-week entry with text between the weekday and a final `L` is now a parse error, as in croner for JavaScript. The text was dropped, so `0 0 * * 5#2L` and `0 0 * * 5LL` were both read as `0 0 * * 5L`. `5L`, `5#L`, `FRIL` and ranges like `1-5#L` work as before ([#117](https://github.com/Hexagon/croner-rust/issues/117)).

## [5.1.1] - 2026-12-22

### Fixed
- `describe()` called a step that does not divide its field a constant interval: `*/21` minutes was "At every 21 minutes." although the job runs at minutes 0, 21 and 42, so the gap from :42 to the next :00 is 18 minutes. Such steps for seconds, minutes, hours and months now list the values, "At minute 0, 21, and 42 past every hour.", and `*/59` minutes is "At minute 0 and 59 past every hour.". Year steps are unchanged. Matches croner for JavaScript ([#114](https://github.com/Hexagon/croner-rust/issues/114)).

## [5.1.0] - 2026-12-17

The year-step change moves existing schedules, so this is a minor version.

### Changed
- **Behavior change:** a wildcard step in the year field counted from year 1, so `*/2` matched odd years and `*/4` the years after leap years. OCPS 1.2 (section 4.4) requires wildcard year steps to expand from an even lower bound, so `*/2` matches even years, as in croner for JavaScript, croner-py and croner-cpp. Steps now count from year 0 (which is not a year itself), and a step larger than the year range is an error instead of matching only year 1. To keep odd years, write a range such as `1971-5000/2` ([#109](https://github.com/Hexagon/croner-rust/issues/109)).
- `format_text_list` in `describe()` now ends lists of three or more with `Language::list_conjunction_and_comma`, which was never called before. A custom `Language` should return the text written right after the second-to-last item, with its leading comma or space (English ", and", Swedish " och").

### Fixed
- `@midnight` is now accepted as an alias for `@daily` (`0 0 * * *`), as OCPS 1.1 requires and as croner for JavaScript, croner-py, croner-dotnet and croner-cpp do.
- `@reboot` is now rejected with a clear error ("@reboot is not supported: it is an event, not a time. ...") instead of "Pattern must have between 5 and 7 fields.", as in the other croner implementations.
- The Swedish `describe()` wrote every step ordinal with ":e", so `0 */2 * * *` read "Vid minut 0, var 2:e timme.". Ordinals ending in 1 or 2 now take ":a" (2:a, 21:a, 22:a), except 11:e and 12:e. Ports Hexagon/croner's fix in 11.2.0 ([#107](https://github.com/Hexagon/croner-rust/issues/107)).
- `describe()` now says "one of" when an AND-combined day-of-week names several weekdays in one part, and no longer joins several days of month and week with an ambiguous "or". With `dom_and_dow`, `0 0 1 * MON,FRI` was "on day 1 (if it is also Monday and Friday)", a day that cannot exist; it is now "(if it is also one of: Monday and Friday)", as it already was for `FRI#L,MON#1`. Without it, `0 0 1,15 * FRI` was "on day 1 and 15 or Friday" and `0 0 1 * MON,FRI` "on day 1 or Monday and Friday"; when either side names more than one day they are now "on day 1 and 15, and on Friday" and "on day 1, and on Monday and Friday". One day on each side still reads "on day 15 or Friday". Matches croner for JavaScript.
- The Swedish `describe()` no longer puts a comma before "och" in a list of three or more ("timme 8, 12, och 18" is now "timme 8, 12 och 18"), calls `15W` "vardagen närmast dag 15" (the nearest working day, it said "veckodagen") and drops the "den" in "den andra fredag i månaden". Lists now end with `Language::list_conjunction_and_comma`, which was never called: English returns ", and" and Swedish now returns " och". Matches croner for JavaScript.
- Text after `W` in the day-of-month field is now a parse error, as in croner for JavaScript. It was dropped, so `0 0 15W5 * *` was read as `0 0 15W * *` and `0 0 LW5 * *` as `0 0 LW * *`. `15W`, `LW` and lists like `1W,15W,LW` work as before.

## [5.0.2] - 2026-12-10

### Added
- Added `FixedTimeRule::All`, which makes every job a fixed-time job in DST handling, as in croner 2.x. Interval jobs such as `*/30 * * * *` then run a repeated (fall-back) hour once, and `*/30 2 * * *` runs once right after a spring-forward gap instead of skipping that day. A forward search still never returns a time before its start, which croner 2.x could do when started on the second pass of a repeated hour. croner for JavaScript has no matching value ([#70](https://github.com/Hexagon/croner-rust/issues/70)).

### Fixed
- An empty field or list entry is now a parse error, as in croner for JavaScript. Empty entries were skipped, so `0 0 * * +` and `0 , * * *` parsed but never ran (every search failed with `TimeSearchLimitExceeded`), and `0 0 5, * *` was read as `0 0 5 * *`. Patterns like `1,`, `,1`, `1,,2` and a `+` with no weekday after it now fail with `CronError::ComponentError`.
- A wildcard can now be one entry of a list, as OCPS 1.0 allows. `*,5 * * * *` and `0 12 *,1 * MON` failed with "Invalid number". A day field whose first list entry is `*` is unrestricted, so `0 12 *,1 * MON` runs on Mondays only and `0 12 1 * *,MON` on the 1st only, as in croner for JavaScript. `1,*` stays restricted, and every entry is still checked, so `*,*,61` is rejected.
- Weekday and month names now have to stand alone, as in croner for JavaScript since 11.0.1. They were replaced by their numbers wherever they appeared in their field, so `0 0 * * SUN6` ran on Saturdays (read as `06`), `0 0 * JANFEB *` ran every day in December (read as `12`) and `0 0 * * */FRI` was read as `*/5`. A name can no longer follow a letter, digit, `/` or `#`, or be followed by a digit or a letter other than `L` (as in `FRIL`). Patterns like `SUN6`, `JANFEB`, `*/FRI`, `5#FRI`, `DEC1` and `MONTUE` now fail with `CronError::IllegalCharacters`, while `MON-FRI/2`, `JAN,FEB`, `FRI#2`, `FRI#L` and `FRIL` work as before. Ports Hexagon/croner#455 ([#96](https://github.com/Hexagon/croner-rust/issues/96)).
- `describe()` now calls `LW` "the last weekday of the month". It said "the last day of the month", the text for `L`. `Language` has a new method, `the_last_working_day_of_the_month`, with an English default.
- A day-of-month list with both `L` and `LW`, such as `0 0 L,LW * *`, now matches the last day of the month too. `LW` was stored as `L` plus a weekday flag, so the pair was read as `LW` alone: in a month ending on a weekend only the last weekday matched.
- `describe()` no longer calls a stepped field "every N" when its values are not those of `*/N`. A stepped range that starts at the field minimum (`0-10/2 * * * *` was "At every 2 minutes.") and a list with a step (`*/15,7 * * * *` dropped the 7) are now described by their values, e.g. "At minute 0, 2, 4, 6, 8, and 10 past every hour.". In the month field any step gave "every N months", so `0 0 * 6-12/2 *` is now "in June, August, October, and December". The year field is unchanged.
- `describe()` no longer calls a step wider than its field "every N". `*/100 * * * *` was "At every 100 minutes." and `0 0 * */13 *` was "in every 13 months", but they only run at minute 0 and in January, which is now what they say. A step is "every N" only when N is at most the field's max minus min.
- `describe()` no longer says "past of" for a stepped hour field. `* * */2 * * *` was "Every second past of every 2 hours." and `* */2 * * *` was "Every minute past of every 2 hours."; they are now "Every second, of every 2 hours." and "Every minute, of every 2 hours.". `Language` has a new method, `every_past_every_x_hours_phrase`, with a default built from `every_x_hours`. The Swedish text is unchanged.
- `describe()` now treats a stepped year field like the month field. Any year step gave "every N", so `0 0 0 1 1 * 2024-2030/2` was "in year every 2." and dropped the range; it is now "in every 2 years from 2024 to 2030.". A range that runs to the last supported year has no end year (`2024-5000/2` is "in every 2 years from 2024."), and a stepped range with only one or two years lists them. `*/2` is still "every 2 years", and the English default of `Language::every_x_years` now reads "every 2 years" instead of "year every 2". `Language` has a new method, `every_x_years_from`, with a default built from `every_x_years`; Swedish overrides it.
- `describe()` now reads a stepped list by its values. A list keeps only its last step, so `*/3,*/6 * * * *` (the values of `*/3`) listed all 20 minutes; it is now "At every 3 minutes.". A stepped list that holds every value of its field is left out like `*`: `*/2,1-59/2 * * * *` was "At minute 0-59 past every hour." and is now "Every minute.", and `0 0 1 */2,2-12/2 *` no longer lists all twelve months. Lists without a step, such as `0,30`, are listed as before.
- `describe()` now reads the step of a stepped year range from its values too. `0 0 0 1 1 * 2024-5000/2,2024-5000/4` kept only the last step (4), so it listed every even year from 2024 to 5000; it is now "in every 2 years from 2024.".
- `describe()` now gives a stepped second, minute or hour field that holds one value as a time of day. `*/100 12 * * *` was "At minute 0, hour 12." and `0 */24 * * *` was "At minute 0, of hour 0."; they are now "At 12:00." and "At 00:00.". A seconds field such as `*/60` that only holds 0 is left out like `0`, so `*/60 0 * * * *` is "At minute 0 past every hour.".

## [5.0.1] - 2026-11-25

### Added
- Added the parser option `fixed_time_rule` with `parser::FixedTimeRule`, matching the `fixedTimeRule` option of croner for JavaScript. It decides which jobs count as fixed-time jobs in DST handling. The default, `FixedTimeRule::SingleValue`, keeps the current rule: a single value in each of seconds, minutes and hours. `FixedTimeRule::NoWildcard` also counts lists and ranges without a wildcard or step, closer to Vixie cron, so `0 1,13 * * *` runs once in a repeated (fall-back) hour instead of on both passes ([#91](https://github.com/Hexagon/croner-rust/issues/91)).
- Added `CronPattern::fixed_time_rule()`.

### Changed
- Parsing a pattern without letters is about 2x faster, because the weekday and month name replacement is skipped for it.

### Fixed
- A day-of-week range of `SUN-SUN` now matches Sundays only. `-SUN` is read as 7 so that ranges like `SAT-SUN` work, which turned `SUN-SUN` into `0-7` and matched every day (e.g. `0 0 * * SUN-SUN` ran daily). Ports Hexagon/croner#469 ([#87](https://github.com/Hexagon/croner-rust/issues/87), [#88](https://github.com/Hexagon/croner-rust/pull/88)).
- With `alternative_weekdays` (Quartz-style, `SUN` = 1), day-of-week ranges ending in `SUN` such as `SAT-SUN` and `MON-SUN` failed with "Range out of bounds.", because they became `7-1` and `2-1`. As in Quartz, a day-of-week range whose end is before its start now wraps around the week in this mode, so `SAT-SUN` is Saturday and Sunday and `FRI-MON` is Friday to Monday. Numeric and stepped ranges wrap too (`7-1`, `FRI-TUE/2`). Standard mode and other fields are unchanged ([#89](https://github.com/Hexagon/croner-rust/pull/89)).

## [5.0.0] - 2026-11-22

This release has breaking changes. See [MIGRATION.md](MIGRATION.md) for how to upgrade from 4.x.

### Added
- Added `no_std` support through a new `std` feature, enabled by default. Without it croner only needs `alloc` ([#69](https://github.com/Hexagon/croner-rust/pull/69)).
- Added `CronIterator::last_error()`, which tells an iterator that stopped on an error (such as `TimeSearchLimitExceeded`) apart from one that ran out of occurrences.
- `CronError` now implements `Clone`, `PartialEq` and `Eq`.
- `CronError` implements `core::error::Error`, also without `std`. `std::error::Error` is the same trait, so nothing changes for `std` users.
- `CronError` is re-exported at the crate root as `croner::CronError`. `croner::errors::CronError` still works.
- `CronParserBuilder` now implements `Debug`, `Clone`, `Copy`, `PartialEq` and `Eq`.
- Added the `no-std` crates.io category.

### Changed
- **Breaking:** the `jiff` feature now uses jiff 1.0 instead of jiff 0.2. jiff 1.0 renamed `jiff::Zoned` to `jiff::ZonedDateTime`, so croner now takes and returns `jiff::ZonedDateTime`, and code using the `jiff` feature must upgrade to jiff 1.0 as well. jiff 1.0 requires Rust 1.85. See [MIGRATION.md](MIGRATION.md) ([#76](https://github.com/Hexagon/croner-rust/issues/76)).
- **Breaking:** croner now requires Rust 1.85 or newer (`rust-version` is set in `Cargo.toml`), with or without the `jiff` feature. This matches jiff 1.0's minimum.
- **Breaking:** with `default-features = false`, croner is now `no_std`. `CronError` keeps its `Error` impl, but `serde` is built without its `std` feature. Add the `std` feature to keep the previous behaviour, e.g. `features = ["std", "jiff"]`.
- **Breaking:** removed the unused `parser::CronParserBuilderError` type. `CronParserBuilder` is now written by hand instead of with `derive_builder`, which is no longer a dependency; its methods are unchanged.
- **Breaking:** weekday and month names are only accepted in their own fields, and a bare `L` in the day-of-week field is rejected. Patterns that used to parse (and run on an unintended schedule) now return an error; see **Fixed** below.
- Removed the `strum` dependency. The `is_*` methods on `Seconds` and `Year` are now hand-written, `const`, and otherwise unchanged ([#61](https://github.com/Hexagon/croner-rust/pull/61), [#80](https://github.com/Hexagon/croner-rust/pull/80)). Together with the `derive_builder` removal, a build with only the `jiff` feature now compiles 3 crates (croner, jiff, jiff-core) instead of 19.
- `CronIterator` no longer prints errors to stderr, with or without `std`. Use `CronIterator::last_error()` to see why an iterator stopped.
- `CronIterator`'s `PartialEq`, `PartialOrd` and `Hash` ignore `last_error`.
- A parsed `Cron` keeps much less heap: about 160 bytes instead of 5.2 KB for a pattern like `0 0 * * MON-FRI`, and parsing peaks at about 0.5 KB instead of 5.5 KB. A year field that is `*` (or left out) no longer stores one byte per year up to `YEAR_UPPER_LIMIT`. A pattern with an explicit year list or range still does. Equality, ordering and hashing of `Cron`, `CronPattern` and `CronComponent` are unchanged.
- Parsing is about 8x faster, because a `*` field now sets its bits in one pass, and finding the next or previous occurrence scans the bits of a field directly ([#77](https://github.com/Hexagon/croner-rust/pull/77)).

### Fixed
- Weekday names (`MON`…`SUN`) are now only accepted in the day-of-week field and month names (`JAN`…`DEC`) only in the month field. Names in any other field were silently read as the number they stand for (e.g. `0 0 * * jan` ran on Mondays and `mon * * * *` at minute 1); such patterns now fail with `CronError::IllegalCharacters` ([#72](https://github.com/Hexagon/croner-rust/issues/72), [#73](https://github.com/Hexagon/croner-rust/pull/73)).
- A bare `L` in the day-of-week field is now rejected. It has no weekday to apply to, so it was silently dropped: `0 0 * * L` never matched (`find_next_occurrence` ended in `TimeSearchLimitExceeded`) and `0 0 * * 1,L` ran on Mondays only. Such patterns now fail with `CronError::ComponentError`. `L` after a weekday (`5L`, `5#L`) and in day-of-month is unchanged ([#75](https://github.com/Hexagon/croner-rust/pull/75)).
- Fixed fixed-time jobs failing with `CronError::TimeSearchLimitExceeded` when their wall clock time fell in a gap longer than two hours, such as the whole day `Pacific/Apia` skipped on 2011-12-30. The end of a gap was searched one second at a time with a two-hour cap; it is now found by stepping out of the gap and bisecting back, so a gap of any length is crossed in a few dozen time zone lookups, and the documented gap rule applies (e.g. `0 12 * * *` runs at 2011-12-31 00:00 +14:00, and `0 12 30 * *` skips to 2012-01-30) ([#84](https://github.com/Hexagon/croner-rust/issues/84)).

### Documentation
- Corrected the README's description of fixed-time jobs in a spring-forward DST gap. They run at the first valid time after the gap only if that time still matches the day, month and year fields. When the gap ends at midnight, that time is on the next calendar day: a daily job runs there, and a job restricted to the gap's day skips that occurrence (e.g. `30 23 30 * *` in `America/Nuuk` has no run in March 2024) ([#74](https://github.com/Hexagon/croner-rust/issues/74)).
- The README's DST gap section now notes that the gap rule holds for gaps of any length, with `Pacific/Apia` on 2011-12-30 as an example ([#84](https://github.com/Hexagon/croner-rust/issues/84)).

## [4.0.3]

### Fixed
- Fixed fixed-time jobs scheduled in the hour before a spring-forward DST gap also running at the first instant after the gap (e.g. a daily `0 0 * * *` job in `Europe/London` running at both 00:00 and 02:00 on the transition day). Only a scheduled wall clock time that falls inside the gap is moved past it, as documented. Regression since 3.0.0 ([#67](https://github.com/Hexagon/croner-rust/issues/67)).
- Fixed `*/n` (and `/n` with `sloppy_ranges`) being rejected in the day-of-week field when `alternative_weekdays` is enabled.
- `describe_lang` now routes every phrase through `Language`: "hour N", "X past Y", "every N months" and "every N years" were hard-coded English. Added `Language` methods with English defaults (`every_past_phrase`, `past_hour_phrase`, `every_x_months`, `every_x_years`), so existing implementations still compile, and translated them for Swedish.
- Fixed `7L` and `7#L` (last Sunday using `7`) never matching in the day-of-week field.

### Added
- Added `Language::time_of_day()` so a language can format times of day, e.g. with a 12-hour clock.

## [4.0.2]

### Added
- Exported `CronPattern` and `CronComponent`, so the parsed fields of `Cron::pattern` can be named outside the crate.
- Added `CronComponent::values()` and `CronComponent::has_modifiers()` to read a field's plain values and whether it uses `L`, `W` or `#`.
- Added `CronPattern::is_dom_wildcard()`, `is_dow_wildcard()` and `matches_dom_and_dow()` to read how day-of-month and day-of-week combine.

## [4.0.1]

### Fixed
- Fixed the `@weekly` nickname in Quartz weekday mode.

## [4.0.0]

### Added
- Added backend-agnostic searching through the `CronDateTime` trait and shared civil-time abstractions.
- Added an optional `jiff` backend, `simple_demo_jiff`, and backend parity coverage.
- Added OCPS-focused coverage for `LW`, `+`, and strict step-syntax validation.
- Added a dedicated migration guide for 3.x to 4.0 upgrades.
- Added regression tests for backward searches across DST gaps.

### Changed
- Made the `chrono` backend optional while keeping it enabled by default.
- Made occurrence-finding APIs generic over the input datetime type.
- Tightened default step parsing to the OCPS-compliant forms, with `sloppy_ranges(true)` available for backward compatibility.

### Fixed
- Fixed DST overlap iteration and search ordering for both backends.
- Fixed backward fixed-time searches in DST gaps so they return the post-gap scheduled instant instead of a pre-gap placeholder.
- Refined README and example guidance for the 4.0 backend split.

## [3.0.1]

### Fixed
- Fixed natural-language descriptions for patterns such as `* 0 * * *` and `* * 0 * * *`.

### Changed
- Updated dependency versions and refreshed versioned README examples.
