pub mod lang;
pub use lang::english::English;

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use alloc::{format, vec};

use crate::component::{
    CronComponent, ALL_BIT, CLOSEST_WEEKDAY_BIT, LAST_BIT, NTH_1ST_BIT, NTH_2ND_BIT, NTH_3RD_BIT,
    NTH_4TH_BIT, NTH_5TH_BIT,
};
use crate::pattern::CronPattern;

// This defines the contract for providing localized strings.
pub trait Language {
    fn every_minute(&self) -> &'static str;
    fn every_second_phrase(&self) -> &'static str;
    fn every_x_minutes(&self, step: u16) -> String; // Changed to u16
    fn every_x_seconds(&self, step: u16) -> String; // Changed to u16
    fn every_x_hours(&self, step: u16) -> String; // Changed to u16
    fn every_minute_of_every_x_hours(&self, step: u16) -> String; // Changed to u16

    fn at_time(&self, time: &str) -> String;
    fn at_time_and_every_x_seconds(&self, time: &str, step: u16) -> String; // Changed to u16
    fn at_time_at_second(&self, time: &str, second: &str) -> String;

    fn at_phrase(&self, phrase: &str) -> String;
    fn on_phrase(&self, phrase: &str) -> String;
    fn in_phrase(&self, phrase: &str) -> String;

    fn second_phrase(&self, s: &str) -> String;
    fn minute_phrase(&self, s: &str) -> String;
    fn minute_past_every_hour_phrase(&self, s: &str) -> String;
    fn hour_phrase(&self, s: &str) -> String;
    fn year_phrase(&self, s: &str) -> String; // New for year

    fn day_phrase(&self, s: &str) -> String;
    fn the_last_day_of_the_month(&self) -> &'static str;
    fn the_weekday_nearest_day(&self, day: &str) -> String;
    fn the_last_weekday_of_the_month(&self, day: &str) -> String;
    fn the_nth_weekday_of_the_month(&self, n: u8, day: &str) -> String;

    fn dom_and_dow_if_also(&self, dow: &str) -> String;
    fn dom_and_dow_if_also_one_of(&self, dow: &str) -> String;

    fn list_conjunction_and(&self) -> &'static str;
    fn list_conjunction_or(&self) -> &'static str;
    /// Joins the last item of a list of three or more, written right after the
    /// item before it: ", and" gives "a, b, and c", " och" gives "a, b och c".
    fn list_conjunction_and_comma(&self) -> &'static str;

    fn day_of_week_names(&self) -> [&'static str; 7];
    fn month_names(&self) -> [&'static str; 12];

    // The methods below have English defaults so existing implementations keep compiling.

    /// Formats a time of day, e.g. "14:00" or "14:00:30". Override for a 12-hour clock.
    fn time_of_day(&self, hour: u16, minute: u16, second: Option<u16>) -> String {
        match second {
            Some(s) => format!("{hour:02}:{minute:02}:{s:02}"),
            None => format!("{hour:02}:{minute:02}"),
        }
    }
    /// Joins a repeating phrase with an hour description, e.g. "Every minute past hour 0".
    fn every_past_phrase(&self, every: &str, hours: &str) -> String {
        format!("{every} past {hours}")
    }
    /// The hour part of `every_past_phrase`, e.g. "hour 0 and 12".
    fn past_hour_phrase(&self, s: &str) -> String {
        format!("hour {s}")
    }
    /// Joins a repeating phrase with a stepped hour field, e.g. "Every second, of every 2 hours".
    fn every_past_every_x_hours_phrase(&self, every: &str, step: u16) -> String {
        format!("{every}, {}", self.every_x_hours(step))
    }
    fn every_x_months(&self, step: u16) -> String {
        format!("every {step} months")
    }
    fn every_x_years(&self, step: u16) -> String {
        format!("every {step} years")
    }
    /// A stepped year range, e.g. "every 2 years from 2024 to 2030". `to` is
    /// `None` when the range runs to the last supported year: "every 2 years from 2024".
    fn every_x_years_from(&self, step: u16, from: u16, to: Option<u16>) -> String {
        match to {
            Some(to) => format!("{} from {from} to {to}", self.every_x_years(step)),
            None => format!("{} from {from}", self.every_x_years(step)),
        }
    }
    /// `LW` in the day-of-month field: the last Monday to Friday of the month.
    fn the_last_working_day_of_the_month(&self) -> &'static str {
        "the last weekday of the month"
    }
}

/// Generates a human-readable description for a `CronPattern`.
pub fn describe<L: Language>(pattern: &CronPattern, lang: &L) -> String {
    let time_desc = describe_time(pattern, lang);
    let day_desc = describe_day(pattern, lang);
    let month_desc = describe_month(pattern, lang);
    let year_desc = describe_year(pattern, lang); // Add year description

    let mut parts = vec![];
    if !time_desc.is_empty() {
        parts.push(time_desc);
    }
    if !day_desc.is_empty() {
        parts.push(day_desc);
    }
    if !month_desc.is_empty() {
        parts.push(month_desc);
    }
    if !year_desc.is_empty() {
        parts.push(year_desc);
    }

    let mut description = parts.join(", ");
    if !description.is_empty() {
        let mut chars = description.chars();
        description = match chars.next() {
            None => String::new(),
            Some(f) => f.to_uppercase().collect::<String>() + chars.as_str(),
        };
        description.push('.');
    }
    description
}

/// Helper function to determine if a component is fully set (like a wildcard `*`).
fn is_all_set(component: &CronComponent) -> bool {
    // We can't just check for a wildcard flag anymore.
    // A component is "all set" if every possible value is included, which a
    // stepped list such as `*/2,1-59/2` can be too.
    let total_values = (component.max - component.min + 1) as usize;
    // Handle large ranges efficiently
    if total_values > 10000 {
        // Heuristic for very large ranges like year
        return component.step == 1 && component.from_wildcard;
    }
    let set_values = (component.min..=component.max)
        .filter(|i| component.is_bit_set(*i, ALL_BIT).unwrap_or(false)) // Corrected
        .count();
    total_values == set_values
}

/// The step N when a stepped component holds exactly the values of `*/N`, so
/// it can be described as "every N". `0-10/2` and `*/15,7` also have a step
/// but other values, so they are described by their values. A step wider than
/// the field, like `*/100` for minutes, gives one value only. N is read from
/// the values, since a list such as `*/3,*/6` keeps only its last step.
/// Seconds, minutes, hours and months wrap around to their start, so a step is
/// only "every N" there when it divides the field: `*/21` minutes runs at 0,
/// 21 and 42, and the gap from 42 to the next 0 is 18 minutes, so its values
/// are listed. Years do not wrap.
fn every_step(component: &CronComponent, vals: &[u16], wraps: bool) -> Option<u16> {
    if component.step <= 1 || vals.len() < 2 {
        return None;
    }
    let step = vals[1] - vals[0];
    if step <= 1 {
        return None;
    }
    // `*/N` starts at the minimum, or for the year field at the first multiple of N
    let start = match component.step_origin() {
        Some(origin) if origin < component.min => {
            origin + (component.min - origin).div_ceil(step) * step
        }
        _ => component.min,
    };
    let is_every = vals[0] == start
        && vals
            .iter()
            .copied()
            .eq((start..=component.max).step_by(step as usize));
    let divides = !wraps || (component.max - component.min + 1) % step == 0;
    (is_every && divides).then_some(step)
}

fn describe_time<L: Language>(pattern: &CronPattern, lang: &L) -> String {
    let sec_vals = pattern.seconds.get_set_values(ALL_BIT);
    let min_vals = pattern.minutes.get_set_values(ALL_BIT);
    let hour_vals = pattern.hours.get_set_values(ALL_BIT);

    let is_default_seconds = sec_vals.len() == 1 && sec_vals[0] == 0;
    let is_every_second = is_all_set(&pattern.seconds);

    // Handle simplest cases first
    if is_every_second && is_all_set(&pattern.minutes) && is_all_set(&pattern.hours) {
        return lang.every_second_phrase().to_string();
    }
    if is_default_seconds && is_all_set(&pattern.minutes) && is_all_set(&pattern.hours) {
        return lang.every_minute().to_string();
    }
    if is_default_seconds && is_all_set(&pattern.hours) {
        if let Some(step) = every_step(&pattern.minutes, &min_vals, true) {
            return lang.at_phrase(&lang.every_x_minutes(step));
        }
    }

    // Handle specific HH:MM time
    if !is_every_second && hour_vals.len() == 1 && min_vals.len() == 1 {
        let time_str = lang.time_of_day(hour_vals[0], min_vals[0], None);

        if !is_default_seconds {
            if let Some(step) = every_step(&pattern.seconds, &sec_vals, true) {
                return lang.at_time_and_every_x_seconds(&time_str, step);
            }
            if sec_vals.len() == 1 {
                return lang.at_time(&lang.time_of_day(
                    hour_vals[0],
                    min_vals[0],
                    Some(sec_vals[0]),
                ));
            }
            return lang.at_time_at_second(&time_str, &format_number_list(&sec_vals, lang));
        }
        return lang.at_time(&time_str);
    }

    // Special case: "* 0 * * *" -> "Every minute past hour 0"
    // When minutes are all set (wildcard) and hours are specific (not all set)
    if is_default_seconds && is_all_set(&pattern.minutes) && !is_all_set(&pattern.hours) {
        if let Some(step) = every_step(&pattern.hours, &hour_vals, true) {
            return lang.every_past_every_x_hours_phrase(lang.every_minute(), step);
        }
        let hour_desc = lang.past_hour_phrase(&format_number_list(&hour_vals, lang));
        return lang.every_past_phrase(lang.every_minute(), &hour_desc);
    }

    // Special case: "* * 0 * * *" -> "Every second past hour 0"
    // When seconds and minutes are all set (wildcard) and hours are specific (not all set)
    if is_every_second && is_all_set(&pattern.minutes) && !is_all_set(&pattern.hours) {
        if let Some(step) = every_step(&pattern.hours, &hour_vals, true) {
            return lang.every_past_every_x_hours_phrase(lang.every_second_phrase(), step);
        }
        let hour_desc = lang.past_hour_phrase(&format_number_list(&hour_vals, lang));
        return lang.every_past_phrase(lang.every_second_phrase(), &hour_desc);
    }

    // Handle all other complex combinations
    let mut parts = vec![];

    if is_every_second {
        parts.push(lang.every_second_phrase().to_string());
    } else if !is_default_seconds {
        if let Some(step) = every_step(&pattern.seconds, &sec_vals, true) {
            parts.push(lang.every_x_seconds(step));
        } else {
            parts.push(lang.second_phrase(&format_number_list(&sec_vals, lang)));
        }
    }

    if let Some(step) = every_step(&pattern.minutes, &min_vals, true) {
        parts.push(lang.every_x_minutes(step));
    } else if !is_all_set(&pattern.minutes) {
        let min_desc = lang.minute_phrase(&format_number_list(&min_vals, lang));
        if is_all_set(&pattern.hours) {
            parts.push(lang.minute_past_every_hour_phrase(&min_desc));
        } else {
            parts.push(min_desc);
        }
    }

    if !is_all_set(&pattern.hours) {
        if let Some(step) = every_step(&pattern.hours, &hour_vals, true) {
            parts.push(lang.every_x_hours(step));
        } else {
            parts.push(lang.hour_phrase(&format_number_list(&hour_vals, lang)));
        }
    }

    if parts.is_empty() {
        return lang.every_minute().to_string();
    }

    if parts.len() > 1 && parts[0] == lang.every_second_phrase() {
        return parts.join(", ");
    }

    lang.at_phrase(&parts.join(", "))
}

fn format_text_list<L: Language>(items: Vec<String>, lang: &L) -> String {
    match items.len() {
        0 => String::new(),
        1 => items[0].clone(),
        2 => format!("{} {} {}", items[0], lang.list_conjunction_and(), items[1]),
        _ => {
            if let Some(last) = items.last() {
                let front = &items[..items.len() - 1];
                format!(
                    "{}{} {}",
                    front.join(", "),
                    lang.list_conjunction_and_comma(),
                    last
                )
            } else {
                String::new()
            }
        }
    }
}

fn format_number_list<L: Language>(values: &[u16], lang: &L) -> String {
    if values.is_empty() {
        return String::new();
    }
    let mut sorted_values = values.to_vec();
    sorted_values.sort_unstable();

    let mut items = vec![];
    let mut i = 0;
    while i < sorted_values.len() {
        let start = sorted_values[i];
        let mut j = i;
        while j + 1 < sorted_values.len() && sorted_values[j + 1] == sorted_values[j] + 1 {
            j += 1;
        }
        if j > i + 1 {
            // Only create a range for 3 or more consecutive numbers
            items.push(format!("{}-{}", start, sorted_values[j]));
        } else {
            for k in sorted_values.iter().take(j + 1).skip(i) {
                items.push(k.to_string());
            }
        }
        i = j + 1;
    }
    format_text_list(items, lang)
}

fn describe_day<L: Language>(pattern: &CronPattern, lang: &L) -> String {
    let dom_desc = describe_dom(pattern, lang);
    let dow_parts = describe_dow_parts(pattern, lang);

    if pattern.star_dom && pattern.star_dow {
        return "".to_string();
    }

    if !pattern.star_dom && pattern.star_dow {
        return lang.on_phrase(&dom_desc);
    }

    let dow_desc = format_text_list(dow_parts.clone(), lang);
    if pattern.star_dom && !pattern.star_dow {
        return lang.on_phrase(&dow_desc);
    }

    // One part can name several weekdays, "Monday and Friday", and a day is only one of them
    let mut weekdays = pattern
        .days_of_week
        .get_set_values(ALL_BIT)
        .iter()
        .map(|v| v % 7)
        .collect::<Vec<_>>();
    weekdays.sort_unstable();
    weekdays.dedup();
    let several_dow = dow_parts.len() > 1 || weekdays.len() > 1;

    if pattern.dom_and_dow {
        let final_phrase = if several_dow {
            lang.dom_and_dow_if_also_one_of(&dow_desc)
        } else {
            lang.dom_and_dow_if_also(&dow_desc)
        };
        format!("{} {}", lang.on_phrase(&dom_desc), final_phrase)
    } else if several_dow || dom_item_count(pattern) > 1 {
        // "on day 1 and 15 or Friday" would read as day 1, or day 15 or Friday
        format!(
            "{}, {} {}",
            lang.on_phrase(&dom_desc),
            lang.list_conjunction_and(),
            lang.on_phrase(&dow_desc)
        )
    } else {
        format!(
            "{} {} {}",
            lang.on_phrase(&dom_desc),
            lang.list_conjunction_or(),
            dow_desc
        )
    }
}

/// The number of days `describe_dom` lists.
fn dom_item_count(pattern: &CronPattern) -> usize {
    pattern.days.get_set_values(ALL_BIT).len()
        + pattern.days.get_set_values(CLOSEST_WEEKDAY_BIT).len()
        + usize::from(pattern.days.is_feature_enabled(LAST_BIT))
        + usize::from(pattern.days.is_feature_enabled(CLOSEST_WEEKDAY_BIT))
}

fn describe_dom<L: Language>(pattern: &CronPattern, lang: &L) -> String {
    let mut parts = vec![];

    let regular_days = pattern.days.get_set_values(ALL_BIT);
    if !regular_days.is_empty() {
        parts.push(lang.day_phrase(&format_number_list(&regular_days, lang)));
    }

    if pattern.days.is_feature_enabled(LAST_BIT) {
        parts.push(lang.the_last_day_of_the_month().to_string());
    }
    if pattern.days.is_feature_enabled(CLOSEST_WEEKDAY_BIT) {
        parts.push(lang.the_last_working_day_of_the_month().to_string());
    }
    let weekday_values = pattern.days.get_set_values(CLOSEST_WEEKDAY_BIT);
    if !weekday_values.is_empty() {
        parts.push(lang.the_weekday_nearest_day(&format_number_list(&weekday_values, lang)));
    }

    format_text_list(parts, lang)
}

fn describe_dow_parts<L: Language>(pattern: &CronPattern, lang: &L) -> Vec<String> {
    let mut parts = vec![];
    let dow_names_map = lang.day_of_week_names();

    // The `with_alternative_weekdays` flag is gone. Parser normalizes DOW.
    // This mapping handles the 0-7 range where 7 is Sunday.
    let dow_names = &[
        dow_names_map[0],
        dow_names_map[1],
        dow_names_map[2],
        dow_names_map[3],
        dow_names_map[4],
        dow_names_map[5],
        dow_names_map[6],
        dow_names_map[0],
    ];

    let last_values = pattern.days_of_week.get_set_values(LAST_BIT);
    if !last_values.is_empty() {
        let days = last_values
            .iter()
            .map(|v| dow_names[*v as usize].to_string())
            .collect::<Vec<_>>(); // Corrected
        parts.push(lang.the_last_weekday_of_the_month(&format_text_list(days, lang)));
    }

    for (i, nth_bit) in [
        NTH_1ST_BIT,
        NTH_2ND_BIT,
        NTH_3RD_BIT,
        NTH_4TH_BIT,
        NTH_5TH_BIT,
    ]
    .iter()
    .enumerate()
    {
        let values = pattern.days_of_week.get_set_values(*nth_bit);
        if !values.is_empty() {
            let days = values
                .iter()
                .map(|v| dow_names[*v as usize].to_string())
                .collect::<Vec<_>>(); // Corrected
            parts.push(
                lang.the_nth_weekday_of_the_month((i + 1) as u8, &format_text_list(days, lang)),
            );
        }
    }

    let regular_values = pattern.days_of_week.get_set_values(ALL_BIT);
    if !regular_values.is_empty() {
        let list = regular_values
            .iter()
            .map(|v| dow_names[*v as usize].to_string())
            .collect::<Vec<_>>(); // Corrected
        parts.push(format_text_list(list, lang));
    }
    parts
}

fn describe_month<L: Language>(pattern: &CronPattern, lang: &L) -> String {
    if is_all_set(&pattern.months) {
        return "".to_string();
    }
    let month_names = lang.month_names();

    let values = pattern.months.get_set_values(ALL_BIT);
    if let Some(step) = every_step(&pattern.months, &values, true) {
        return lang.in_phrase(&lang.every_x_months(step));
    }

    let list = values
        .iter()
        .map(|v| month_names[*v as usize - 1].to_string()) // Corrected
        .collect::<Vec<_>>();
    lang.in_phrase(&format_text_list(list, lang))
}

fn describe_year<L: Language>(pattern: &CronPattern, lang: &L) -> String {
    if is_all_set(&pattern.years) {
        return "".to_string();
    }

    let values = pattern.years.get_set_values(ALL_BIT);
    if let Some(step) = every_step(&pattern.years, &values, false) {
        return lang.in_phrase(&lang.every_x_years(step));
    }

    // A stepped range such as `2024-5000/2` can match thousands of years, so
    // describe it by its first and last year instead of listing them. The
    // step is read from the values, since `pattern.years.step` only holds the
    // step of the last list item (e.g. `2024-5000/2,2024-5000/4`).
    if pattern.years.step > 1
        && values.len() >= 3
        && values
            .windows(2)
            .all(|w| w[1] - w[0] == values[1] - values[0])
    {
        let step = values[1] - values[0];
        let first = values[0];
        let last = values[values.len() - 1];
        let to = if last + step > pattern.years.max {
            None
        } else {
            Some(last)
        };
        return lang.in_phrase(&lang.every_x_years_from(step, first, to));
    }

    lang.in_phrase(&lang.year_phrase(&format_number_list(&values, lang)))
}

#[cfg(test)]
mod tests {
    use super::lang::english::English;
    use super::Language;
    use crate::parser::{CronParser, Seconds, Year};

    // Updated helper to use the new parser API
    fn get_description_lang_config<L: Language + Default>(
        pattern_str: &str,
        lang: L,
        seconds: Seconds,
        year: Year,
        dom_and_dow: bool,
    ) -> String {
        let cron = CronParser::builder()
            .seconds(seconds)
            .year(year)
            .dom_and_dow(dom_and_dow)
            .build()
            .parse(pattern_str)
            .expect("Failed to parse pattern for test");

        // The user wants to test the describe function in this module
        super::describe(&cron.pattern, &lang)
    }

    // Simplified helper for common cases.
    // It uses a permissive parser config that can handle any pattern
    // since the parser normalizes the pattern before describe is called.
    fn get_description(pattern_str: &str) -> String {
        get_description_lang_config(
            pattern_str,
            English,
            Seconds::Optional, // Be permissive
            Year::Optional,    // Be permissive
            false,
        )
    }

    #[test]
    fn test_time_descriptions() {
        assert_eq!(get_description("* * * * *"), "Every minute.");
        assert_eq!(get_description("*/15 * * * *"), "At every 15 minutes.");
        assert_eq!(get_description("0 * * * *"), "At minute 0 past every hour.");
        assert_eq!(get_description("0 14 * * *"), "At 14:00.");
        assert_eq!(
            get_description("2,4,6 * * * *"),
            "At minute 2, 4, and 6 past every hour."
        );
        assert_eq!(get_description("0 0-6 * * *"), "At minute 0, of hour 0-6.");
        assert_eq!(
            get_description("0 */2 * * *"),
            "At minute 0, of every 2 hours."
        );
        // Test for issue #35: "* 0 * * *" should describe properly
        assert_eq!(get_description("* 0 * * *"), "Every minute past hour 0.");
        assert_eq!(
            get_description("* 0,12 * * *"),
            "Every minute past hour 0 and 12."
        );
    }

    #[test]
    fn test_seconds_descriptions() {
        assert_eq!(get_description("*/10 * * * * *"), "At every 10 seconds.");
        assert_eq!(get_description("30 0 14 * * *"), "At 14:00:30.");
        assert_eq!(
            get_description("10-20 0 14 * * *"),
            "At 14:00, at second 10-20."
        );
        // Test for similar issue as #35 with seconds
        assert_eq!(get_description("* * 0 * * *"), "Every second past hour 0.");
        assert_eq!(get_description("* * 5 * * *"), "Every second past hour 5.");
    }

    #[test]
    fn test_year_descriptions() {
        assert_eq!(
            get_description("0 0 0 1 1 * 2025"),
            "At 00:00, on day 1, in January, in year 2025."
        );
        assert_eq!(
            get_description("0 0 0 1 1 * 2025-2030"),
            "At 00:00, on day 1, in January, in year 2025-2030."
        );
    }

    #[test]
    fn test_stepped_year_descriptions() {
        // Only `*/N` is "every N years"; a stepped range keeps its years.
        assert_eq!(
            get_description("0 0 0 1 1 * */2"),
            "At 00:00, on day 1, in January, in every 2 years."
        );
        assert_eq!(
            get_description("0 0 0 1 1 * */3"),
            "At 00:00, on day 1, in January, in every 3 years."
        );
        assert_eq!(
            get_description("0 0 0 1 1 * 2024-2030/2"),
            "At 00:00, on day 1, in January, in every 2 years from 2024 to 2030."
        );
        assert_eq!(
            get_description("0 0 0 1 1 * 2024-2026/2"),
            "At 00:00, on day 1, in January, in year 2024 and 2026."
        );
        // A range that runs to the last supported year has no end year.
        assert_eq!(
            get_description("0 0 0 1 1 * 2024-5000/2"),
            "At 00:00, on day 1, in January, in every 2 years from 2024."
        );
        assert_eq!(
            get_description("0 0 0 1 1 * 2-5000/3"),
            "At 00:00, on day 1, in January, in every 3 years from 2."
        );
        assert_eq!(
            get_description("0 0 0 1 1 * 2024-4990/2"),
            "At 00:00, on day 1, in January, in every 2 years from 2024 to 4990."
        );
        assert_eq!(
            get_description("0 0 0 1 1 * 2024-2025/5"),
            "At 00:00, on day 1, in January, in year 2024."
        );
        assert_eq!(
            get_description("0 0 0 1 1 * 2020-2030/5,2027"),
            "At 00:00, on day 1, in January, in year 2020, 2025, 2027, and 2030."
        );
        // The step is read from the values, not from the last list item.
        assert_eq!(
            get_description("0 0 0 1 1 * 2024-5000/2,2024-5000/4"),
            "At 00:00, on day 1, in January, in every 2 years from 2024."
        );
        assert_eq!(
            get_description("0 0 0 1 1 * 2024-2030/2,2024-2030/4"),
            "At 00:00, on day 1, in January, in every 2 years from 2024 to 2030."
        );
    }

    #[test]
    fn test_stepped_single_value_time() {
        // A step larger than the range leaves one value, which is a time of day.
        assert_eq!(get_description("*/100 12 * * *"), "At 12:00.");
        assert_eq!(get_description("0 */100 12 * * *"), "At 12:00.");
        assert_eq!(get_description("*/100 0 12 * * *"), "At 12:00.");
        assert_eq!(get_description("0 0 */100 * * *"), "At 00:00.");
    }

    #[test]
    fn test_day_descriptions() {
        assert_eq!(get_description("0 12 * * MON"), "At 12:00, on Monday.");
        assert_eq!(
            get_description("0 12 * * 1-5"),
            "At 12:00, on Monday, Tuesday, Wednesday, Thursday, and Friday."
        );
        assert_eq!(get_description("0 12 15 * *"), "At 12:00, on day 15.");
        assert_eq!(
            get_description("0 12 L * *"),
            "At 12:00, on the last day of the month."
        );
        assert_eq!(
            get_description("0 12 1,15 * *"),
            "At 12:00, on day 1 and 15."
        );
    }

    #[test]
    fn test_month_descriptions() {
        assert_eq!(get_description("* * * JAN *"), "Every minute, in January.");
        assert_eq!(
            get_description("* * * 1,3,5 *"),
            "Every minute, in January, March, and May."
        );
    }

    #[test]
    fn test_special_char_descriptions() {
        assert_eq!(
            get_description("* * * * 5L"),
            "Every minute, on the last Friday of the month."
        );
        assert_eq!(
            get_description("* * * * TUE#3"),
            "Every minute, on the 3rd Tuesday of the month."
        );
        assert_eq!(
            get_description("* * 15W * *"),
            "Every minute, on the weekday nearest day 15."
        );
    }

    #[test]
    fn test_last_weekday_of_month_descriptions() {
        assert_eq!(
            get_description("0 12 LW * *"),
            "At 12:00, on the last weekday of the month."
        );
        assert_eq!(
            get_description("0 12 L,LW * *"),
            "At 12:00, on the last day of the month and the last weekday of the month."
        );
        assert_eq!(
            get_description_lang_config(
                "0 12 LW * *",
                super::lang::swedish::Swedish,
                Seconds::Optional,
                Year::Optional,
                false,
            ),
            "Klockan 12:00, på sista vardagen i månaden."
        );
    }

    #[test]
    fn test_dom_and_dow_logic() {
        // Default behavior (OR)
        let or_desc = get_description("0 0 15 * FRI");
        assert_eq!(or_desc, "At 00:00, on day 15 or Friday.");

        // AND behavior
        let and_desc = get_description_lang_config(
            "0 0 15 * FRI",
            English,
            Seconds::Optional,
            Year::Optional,
            true,
        );
        assert_eq!(and_desc, "At 00:00, on day 15 (if it is also Friday).");
    }

    #[test]
    fn test_dom_or_dow_with_several_days() {
        assert_eq!(
            get_description("0 0 1,15 * FRI"),
            "At 00:00, on day 1 and 15, and on Friday."
        );
        assert_eq!(
            get_description("0 0 1 * MON,FRI"),
            "At 00:00, on day 1, and on Monday and Friday."
        );
        assert_eq!(
            get_description("0 0 1 * MON-FRI"),
            "At 00:00, on day 1, and on Monday, Tuesday, Wednesday, Thursday, and Friday."
        );
        assert_eq!(
            get_description("0 0 L,15W * 5L"),
            "At 00:00, on the last day of the month and the weekday nearest day 15, and on the last Friday of the month."
        );
        assert_eq!(
            get_description("0 0 1,15 MAR FRI#L,MON#1"),
            "At 00:00, on day 1 and 15, and on the last Friday of the month and the 1st Monday of the month, in March."
        );
        assert_eq!(
            get_description_lang_config(
                "0 0 1 * MON,FRI",
                super::lang::swedish::Swedish,
                Seconds::Optional,
                Year::Optional,
                false,
            ),
            "Klockan 00:00, på dag 1, och på måndag och fredag."
        );
        // One day of each still reads as a plain "or"
        assert_eq!(
            get_description("0 0 L * FRI"),
            "At 00:00, on the last day of the month or Friday."
        );
    }

    #[test]
    fn test_dom_and_dow_with_several_weekdays_in_one_part() {
        for (pattern, expected) in [
            (
                "0 0 1 * MON,FRI",
                "At 00:00, on day 1 (if it is also one of: Monday and Friday).",
            ),
            (
                "0 0 1 * MON-FRI/2",
                "At 00:00, on day 1 (if it is also one of: Monday, Wednesday, and Friday).",
            ),
            (
                "0 0 L * SAT,SUN",
                "At 00:00, on the last day of the month (if it is also one of: Sunday and Saturday).",
            ),
        ] {
            assert_eq!(
                get_description_lang_config(
                    pattern,
                    English,
                    Seconds::Optional,
                    Year::Optional,
                    true,
                ),
                expected
            );
        }
        assert_eq!(
            get_description_lang_config(
                "0 0 1 * MON,FRI",
                super::lang::swedish::Swedish,
                Seconds::Optional,
                Year::Optional,
                true,
            ),
            "Klockan 00:00, på dag 1 (om det också är en av: måndag och fredag)."
        );
    }

    #[test]
    fn test_swedish_lists_and_day_phrases() {
        let swedish = |p: &str| {
            get_description_lang_config(
                p,
                super::lang::swedish::Swedish,
                Seconds::Optional,
                Year::Optional,
                false,
            )
        };
        // No comma before "och" in a list of three or more
        assert_eq!(
            swedish("0 8,12,18 * * *"),
            "Vid minut 0, timme 8, 12 och 18."
        );
        assert_eq!(
            swedish("0 0 * * MON,WED,FRI"),
            "Klockan 00:00, på måndag, onsdag och fredag."
        );
        // W is the nearest working day (vardag), not any day of the week
        assert_eq!(
            swedish("0 0 15W * *"),
            "Klockan 00:00, på vardagen närmast dag 15."
        );
        assert_eq!(
            swedish("0 0 * * FRI#2"),
            "Klockan 00:00, på andra fredag i månaden."
        );
        // English keeps its serial comma
        assert_eq!(
            get_description("0 8,12,18 * * *"),
            "At minute 0, of hour 8, 12, and 18."
        );
    }

    #[test]
    fn test_complex_combinations() {
        assert_eq!(
            get_description("30 18 15,L MAR *"),
            "At 18:30, on day 15 and the last day of the month, in March."
        );

        let and_desc = get_description_lang_config(
            "30 18 15,L MAR FRI",
            English,
            Seconds::Optional,
            Year::Optional,
            true,
        );
        assert_eq!(
            and_desc,
            "At 18:30, on day 15 and the last day of the month (if it is also Friday), in March."
        );
    }

    #[test]
    fn test_second_and_minute_steps() {
        assert_eq!(
            get_description("* */2 * * * *"),
            "Every second, every 2 minutes."
        )
    }

    #[test]
    fn test_ranged_steps() {
        assert_eq!(
            get_description("18-28/2 * * * * *"),
            "At second 18, 20, 22, 24, 26, and 28."
        );
    }

    #[test]
    fn test_steps_that_are_not_the_whole_field() {
        // A stepped range that starts at the field minimum but ends early.
        assert_eq!(
            get_description("0-10/2 * * * *"),
            "At minute 0, 2, 4, 6, 8, and 10 past every hour."
        );
        assert_eq!(
            get_description("0-10/2 0 * * * *"),
            "At second 0, 2, 4, 6, 8, and 10, minute 0 past every hour."
        );
        assert_eq!(
            get_description("0 0-12/3 * * *"),
            "At minute 0, of hour 0, 3, 6, 9, and 12."
        );
        assert_eq!(
            get_description("* 0-6/2 * * *"),
            "Every minute past hour 0, 2, 4, and 6."
        );
        assert_eq!(
            get_description("0 0 * 1-6/2 *"),
            "At 00:00, in January, March, and May."
        );
        assert_eq!(
            get_description("0 0 * 6-12/2 *"),
            "At 00:00, in June, August, October, and December."
        );
        // A list with a step keeps its other values.
        assert_eq!(
            get_description("*/15,7 * * * *"),
            "At minute 0, 7, 15, 30, and 45 past every hour."
        );
        assert_eq!(
            get_description("*/20,10-12/2 * * * *"),
            "At minute 0, 10, 12, 20, and 40 past every hour."
        );
        // The same values as `*/step` are still "every".
        assert_eq!(get_description("0-58/2 * * * *"), "At every 2 minutes.");
        assert_eq!(
            get_description("0 0 1 1-12/3 *"),
            "At 00:00, on day 1, in every 3 months."
        );
    }

    #[test]
    fn test_steps_wider_than_the_field() {
        // `*/100` minutes runs at minute 0 only.
        assert_eq!(
            get_description("*/100 * * * *"),
            "At minute 0 past every hour."
        );
        assert_eq!(
            get_description("*/60 0 * * * *"),
            "At minute 0 past every hour."
        );
        assert_eq!(get_description("0 */24 * * *"), "At 00:00.");
        assert_eq!(get_description("0 0 * */13 *"), "At 00:00, in January.");
        // A step that gives two values but does not divide the field lists them.
        assert_eq!(
            get_description("*/59 * * * *"),
            "At minute 0 and 59 past every hour."
        );
        assert_eq!(
            get_description("0 0 1 */11 *"),
            "At 00:00, on day 1, in January and December."
        );
        assert_eq!(get_description("*/30 * * * *"), "At every 30 minutes.");
    }

    #[test]
    fn test_steps_that_do_not_divide_the_field() {
        // `*/21` minutes runs at 0, 21 and 42, and the gap from :42 to the next
        // :00 is 18 minutes, so it is not "every 21 minutes".
        assert_eq!(
            get_description("*/21 * * * *"),
            "At minute 0, 21, and 42 past every hour."
        );
        assert_eq!(
            get_description("*/7 * * * * *"),
            "At second 0, 7, 14, 21, 28, 35, 42, 49, and 56."
        );
        assert_eq!(
            get_description("0 */5 * * *"),
            "At minute 0, of hour 0, 5, 10, 15, and 20."
        );
        assert_eq!(
            get_description("0 0 1 */5 *"),
            "At 00:00, on day 1, in January, June, and November."
        );
        // Steps that divide the field are still "every".
        assert_eq!(
            get_description("0 */6 * * *"),
            "At minute 0, of every 6 hours."
        );
        assert_eq!(
            get_description("0 0 1 */3 *"),
            "At 00:00, on day 1, in every 3 months."
        );
    }

    #[test]
    fn test_every_second_or_minute_of_stepped_hours() {
        assert_eq!(
            get_description("* * */2 * * *"),
            "Every second, of every 2 hours."
        );
        assert_eq!(
            get_description("* */2 * * *"),
            "Every minute, of every 2 hours."
        );
        assert_eq!(
            get_description_lang_config(
                "* */2 * * *",
                super::lang::swedish::Swedish,
                Seconds::Optional,
                Year::Optional,
                false,
            ),
            "Varje minut under var 2:a timme."
        );
    }

    #[test]
    fn test_stepped_lists_with_the_values_of_one_step() {
        // A list of steps keeps only its last step, so the step is read from
        // the values: `*/3,*/6` holds the values of `*/3`.
        assert_eq!(get_description("*/3,*/6 * * * *"), "At every 3 minutes.");
        assert_eq!(
            get_description("0 */3,*/6 * * *"),
            "At minute 0, of every 3 hours."
        );
        assert_eq!(
            get_description("*/10,*/20 0 * * * *"),
            "At every 10 seconds, minute 0 past every hour."
        );
        assert_eq!(
            get_description("0 0 1 */2,*/4 *"),
            "At 00:00, on day 1, in every 2 months."
        );
        // Lists without a step are still listed.
        assert_eq!(
            get_description("0,30 * * * *"),
            "At minute 0 and 30 past every hour."
        );
        // Lists whose values are not those of one step are still listed.
        assert_eq!(
            get_description("*/4,*/6 * * * *"),
            "At minute 0, 4, 6, 8, 12, 16, 18, 20, 24, 28, 30, 32, 36, 40, 42, 44, 48, 52, 54, and 56 past every hour."
        );
    }

    #[test]
    fn test_stepped_lists_that_cover_the_whole_field() {
        assert_eq!(get_description("*/2,1-59/2 * * * *"), "Every minute.");
        assert_eq!(get_description("*/2,1-59/2 * * * * *"), "Every second.");
        assert_eq!(
            get_description("5 */2,1-23/2 * * *"),
            "At minute 5 past every hour."
        );
        assert_eq!(get_description("0 0 1 */2,2-12/2 *"), "At 00:00, on day 1.");
        assert_eq!(
            get_description("0 0 0 1 1 * */2,1-5000/2"),
            "At 00:00, on day 1, in January."
        );
    }

    #[test]
    fn test_complex_dom_and_dow() {
        let desc = get_description_lang_config(
            "0 0 1 * FRI#L,MON#1",
            English,
            Seconds::Optional,
            Year::Optional,
            true,
        );
        assert_eq!(
            desc,
            "At 00:00, on day 1 (if it is also one of: the last Friday of the month and the 1st Monday of the month)."
        );
    }

    // Issue #35: Incorrect descriptor
    // https://github.com/Hexagon/croner-rust/issues/35
    // Pattern "* 0 * * *" was producing "At of hour 0." instead of "Every minute past hour 0."

    #[test]
    fn test_issue_35_wildcard_minutes_specific_hours() {
        // Original bug: "* 0 * * *" produced "At of hour 0."
        assert_eq!(get_description("* 0 * * *"), "Every minute past hour 0.");
        assert_eq!(get_description("* 5 * * *"), "Every minute past hour 5.");
        assert_eq!(
            get_description("* 0-5 * * *"),
            "Every minute past hour 0-5."
        );
    }

    #[test]
    fn test_issue_35_seconds_variant() {
        // Similar issue with seconds: "* * 0 * * *" was producing "Every second, of hour 0."
        assert_eq!(get_description("* * 0 * * *"), "Every second past hour 0.");
        assert_eq!(get_description("* * 5 * * *"), "Every second past hour 5.");
        assert_eq!(
            get_description("* * 0,12 * * *"),
            "Every second past hour 0 and 12."
        );
    }

    #[test]
    fn test_issue_35_with_other_fields() {
        // Test combinations with days, months, weekdays
        assert_eq!(
            get_description("* 0 * 1 *"),
            "Every minute past hour 0, in January."
        );
        assert_eq!(
            get_description("* 0 * * MON"),
            "Every minute past hour 0, on Monday."
        );
    }

    // Issue #62: all phrases and the time format must go through `Language`.
    #[test]
    fn test_issue_62_phrases_use_language() {
        let swedish = |p: &str| {
            get_description_lang_config(
                p,
                super::lang::swedish::Swedish,
                Seconds::Optional,
                Year::Optional,
                false,
            )
        };
        assert_eq!(swedish("* 0 * * *"), "Varje minut under timme 0.");
        assert_eq!(
            swedish("* * 0,12 * * *"),
            "Varje sekund under timme 0 och 12."
        );
        assert_eq!(
            swedish("0 0 1 */2 *"),
            "Klockan 00:00, på dag 1, i var 2:a månad."
        );
        assert_eq!(
            swedish("0 0 0 1 1 * */2"),
            "Klockan 00:00, på dag 1, i januari, i var 2:a år."
        );
        assert_eq!(
            swedish("0 0 0 1 1 * 2025-2031/2"),
            "Klockan 00:00, på dag 1, i januari, i var 2:a år från 2025 till 2031."
        );
        assert_eq!(
            swedish("0 0 0 1 1 * 2025-5000/2"),
            "Klockan 00:00, på dag 1, i januari, i var 2:a år från 2025."
        );
        // English output is unchanged
        assert_eq!(
            get_description("0 0 1 */2 *"),
            "At 00:00, on day 1, in every 2 months."
        );
    }

    // Swedish ordinals: numbers ending in 1 or 2 take ":a", except 11 and 12.
    #[test]
    fn test_swedish_step_ordinals() {
        let swedish = |p: &str| {
            get_description_lang_config(
                p,
                super::lang::swedish::Swedish,
                Seconds::Optional,
                Year::Optional,
                false,
            )
        };
        assert_eq!(swedish("0 */2 * * *"), "Vid minut 0, var 2:a timme.");
        assert_eq!(swedish("0 */3 * * *"), "Vid minut 0, var 3:e timme.");
        assert_eq!(swedish("*/12 * * * *"), "Vid var 12:e minut.");
        assert_eq!(swedish("*/30 * * * * *"), "Vid var 30:e sekund.");
        // Steps that do not divide minutes or seconds list their values, so
        // the ordinals 11, 21, 22 and 31 are checked on years, which do not wrap.
        assert_eq!(
            swedish("0 0 0 1 1 * */11"),
            "Klockan 00:00, på dag 1, i januari, i var 11:e år."
        );
        assert_eq!(
            swedish("0 0 0 1 1 * */21"),
            "Klockan 00:00, på dag 1, i januari, i var 21:a år."
        );
        assert_eq!(
            swedish("0 0 0 1 1 * */22"),
            "Klockan 00:00, på dag 1, i januari, i var 22:a år."
        );
        assert_eq!(
            swedish("0 0 0 1 1 * */31"),
            "Klockan 00:00, på dag 1, i januari, i var 31:a år."
        );
        assert_eq!(
            swedish("*/21 * * * *"),
            "Vid minut 0, 21 och 42 över varje heltimme."
        );
        assert_eq!(
            swedish("*/11 * * * *"),
            "Vid minut 0, 11, 22, 33, 44 och 55 över varje heltimme."
        );
        assert_eq!(
            swedish("*/7 * * * * *"),
            "Vid sekund 0, 7, 14, 21, 28, 35, 42, 49 och 56."
        );
        assert_eq!(
            swedish("0 */5 * * *"),
            "Vid minut 0, timme 0, 5, 10, 15 och 20."
        );
    }

    #[test]
    fn test_issue_62_custom_time_format() {
        // English with a 12-hour clock, delegating everything else.
        #[derive(Default)]
        struct TwelveHour;
        impl Language for TwelveHour {
            fn time_of_day(&self, hour: u16, minute: u16, second: Option<u16>) -> String {
                let suffix = if hour < 12 { "AM" } else { "PM" };
                let h = match hour % 12 {
                    0 => 12,
                    h => h,
                };
                match second {
                    Some(s) => format!("{h}:{minute:02}:{s:02} {suffix}"),
                    None => format!("{h}:{minute:02} {suffix}"),
                }
            }
            fn every_minute(&self) -> &'static str {
                English.every_minute()
            }
            fn every_second_phrase(&self) -> &'static str {
                English.every_second_phrase()
            }
            fn every_x_minutes(&self, s: u16) -> String {
                English.every_x_minutes(s)
            }
            fn every_x_seconds(&self, s: u16) -> String {
                English.every_x_seconds(s)
            }
            fn every_x_hours(&self, s: u16) -> String {
                English.every_x_hours(s)
            }
            fn every_minute_of_every_x_hours(&self, s: u16) -> String {
                English.every_minute_of_every_x_hours(s)
            }
            fn at_time(&self, t: &str) -> String {
                English.at_time(t)
            }
            fn at_time_and_every_x_seconds(&self, t: &str, s: u16) -> String {
                English.at_time_and_every_x_seconds(t, s)
            }
            fn at_time_at_second(&self, t: &str, s: &str) -> String {
                English.at_time_at_second(t, s)
            }
            fn at_phrase(&self, p: &str) -> String {
                English.at_phrase(p)
            }
            fn on_phrase(&self, p: &str) -> String {
                English.on_phrase(p)
            }
            fn in_phrase(&self, p: &str) -> String {
                English.in_phrase(p)
            }
            fn second_phrase(&self, s: &str) -> String {
                English.second_phrase(s)
            }
            fn minute_phrase(&self, s: &str) -> String {
                English.minute_phrase(s)
            }
            fn minute_past_every_hour_phrase(&self, s: &str) -> String {
                English.minute_past_every_hour_phrase(s)
            }
            fn hour_phrase(&self, s: &str) -> String {
                English.hour_phrase(s)
            }
            fn year_phrase(&self, s: &str) -> String {
                English.year_phrase(s)
            }
            fn day_phrase(&self, s: &str) -> String {
                English.day_phrase(s)
            }
            fn the_last_day_of_the_month(&self) -> &'static str {
                English.the_last_day_of_the_month()
            }
            fn the_weekday_nearest_day(&self, d: &str) -> String {
                English.the_weekday_nearest_day(d)
            }
            fn the_last_weekday_of_the_month(&self, d: &str) -> String {
                English.the_last_weekday_of_the_month(d)
            }
            fn the_nth_weekday_of_the_month(&self, n: u8, d: &str) -> String {
                English.the_nth_weekday_of_the_month(n, d)
            }
            fn dom_and_dow_if_also(&self, d: &str) -> String {
                English.dom_and_dow_if_also(d)
            }
            fn dom_and_dow_if_also_one_of(&self, d: &str) -> String {
                English.dom_and_dow_if_also_one_of(d)
            }
            fn list_conjunction_and(&self) -> &'static str {
                English.list_conjunction_and()
            }
            fn list_conjunction_or(&self) -> &'static str {
                English.list_conjunction_or()
            }
            fn list_conjunction_and_comma(&self) -> &'static str {
                English.list_conjunction_and_comma()
            }
            fn day_of_week_names(&self) -> [&'static str; 7] {
                English.day_of_week_names()
            }
            fn month_names(&self) -> [&'static str; 12] {
                English.month_names()
            }
        }
        let desc = |p: &str| {
            get_description_lang_config(p, TwelveHour, Seconds::Optional, Year::Optional, false)
        };
        assert_eq!(desc("0 14 * * *"), "At 2:00 PM.");
        assert_eq!(desc("30 0 0 * * *"), "At 12:00:30 AM.");
    }

    #[test]
    fn test_no_grammatical_errors() {
        // Ensure no grammatical errors like "At of", "At ,", etc.
        let patterns = vec![
            "* 0 * * *",
            "* * 0 * * *",
            "0 * 0 * * *",
            "* 0 * 1 *",
            "* 0 * * MON",
        ];

        for pattern in patterns {
            let desc = get_description(pattern);
            assert!(
                !desc.contains("At of") && !desc.contains("At ,") && !desc.starts_with("At ."),
                "Pattern '{}' produced grammatically incorrect description: '{}'",
                pattern,
                desc
            );
        }
    }
}
