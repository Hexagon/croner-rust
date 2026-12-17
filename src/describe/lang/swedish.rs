use alloc::format;
use alloc::string::String;

use crate::describe::Language;

#[derive(Default, Clone, Copy)]
pub struct Swedish;

/// A Swedish ordinal number, "2:a" or "3:e". Numbers ending in 1 or 2 take ":a" (första, andra),
/// except 11 and 12 (elfte, tolfte).
fn ordinal(n: u16) -> String {
    let suffix = if matches!(n % 10, 1 | 2) && !matches!(n % 100, 11 | 12) {
        "a"
    } else {
        "e"
    };
    format!("{n}:{suffix}")
}

impl Language for Swedish {
    fn every_minute(&self) -> &'static str {
        "Varje minut"
    }
    fn every_second_phrase(&self) -> &'static str {
        "Varje sekund"
    }
    fn every_x_minutes(&self, s: u16) -> String {
        format!("var {} minut", ordinal(s))
    }
    fn every_x_seconds(&self, s: u16) -> String {
        format!("var {} sekund", ordinal(s))
    }
    fn every_x_hours(&self, s: u16) -> String {
        format!("var {} timme", ordinal(s))
    }
    fn every_minute_of_every_x_hours(&self, s: u16) -> String {
        format!("Varje minut, var {} timme", ordinal(s))
    }

    fn at_time(&self, time: &str) -> String {
        format!("Klockan {time}")
    }
    fn at_time_and_every_x_seconds(&self, time: &str, step: u16) -> String {
        format!("Klockan {time}, var {} sekund", ordinal(step))
    }
    fn at_time_at_second(&self, time: &str, second: &str) -> String {
        format!("Klockan {time}, på sekund {second}")
    }

    fn at_phrase(&self, phrase: &str) -> String {
        format!("Vid {phrase}")
    }
    fn on_phrase(&self, phrase: &str) -> String {
        format!("på {phrase}")
    }
    fn in_phrase(&self, phrase: &str) -> String {
        format!("i {phrase}")
    }

    fn second_phrase(&self, s: &str) -> String {
        format!("sekund {s}")
    }
    fn minute_phrase(&self, s: &str) -> String {
        format!("minut {s}")
    }
    fn minute_past_every_hour_phrase(&self, s: &str) -> String {
        format!("{s} över varje heltimme")
    }
    fn hour_phrase(&self, s: &str) -> String {
        format!("timme {s}")
    }
    fn year_phrase(&self, s: &str) -> String {
        format!("år {s}")
    }

    fn day_phrase(&self, s: &str) -> String {
        format!("dag {s}")
    }
    fn the_last_day_of_the_month(&self) -> &'static str {
        "sista dagen i månaden"
    }
    fn the_weekday_nearest_day(&self, day: &str) -> String {
        format!("veckodagen närmast dag {day}")
    }
    fn the_last_weekday_of_the_month(&self, day: &str) -> String {
        format!("sista {day} i månaden")
    }

    fn the_nth_weekday_of_the_month(&self, n: u8, day: &str) -> String {
        let ordinal = match n {
            1 => "första",
            2 => "andra",
            3 => "tredje",
            4 => "fjärde",
            5 => "femte",
            _ => "", // Should not happen with cron's # specifier
        };
        format!("den {ordinal} {day} i månaden")
    }

    fn dom_and_dow_if_also(&self, dow: &str) -> String {
        format!("(om det också är {dow})")
    }
    fn dom_and_dow_if_also_one_of(&self, dow: &str) -> String {
        format!("(om det också är en av: {dow})")
    }

    fn list_conjunction_and(&self) -> &'static str {
        "och"
    }
    fn list_conjunction_or(&self) -> &'static str {
        "eller"
    }
    fn list_conjunction_and_comma(&self) -> &'static str {
        "och"
    } // Oxford comma is not used in Swedish

    fn day_of_week_names(&self) -> [&'static str; 7] {
        [
            "söndag", "måndag", "tisdag", "onsdag", "torsdag", "fredag", "lördag",
        ]
    }
    fn every_past_phrase(&self, every: &str, hours: &str) -> String {
        format!("{every} under {hours}")
    }
    fn past_hour_phrase(&self, s: &str) -> String {
        format!("timme {s}")
    }
    fn every_past_every_x_hours_phrase(&self, every: &str, step: u16) -> String {
        self.every_past_phrase(every, &self.every_x_hours(step))
    }
    fn every_x_months(&self, step: u16) -> String {
        format!("var {} månad", ordinal(step))
    }
    fn every_x_years(&self, step: u16) -> String {
        format!("var {} år", ordinal(step))
    }
    fn every_x_years_from(&self, step: u16, from: u16, to: Option<u16>) -> String {
        match to {
            Some(to) => format!("{} från {from} till {to}", self.every_x_years(step)),
            None => format!("{} från {from}", self.every_x_years(step)),
        }
    }
    fn the_last_working_day_of_the_month(&self) -> &'static str {
        "sista vardagen i månaden"
    }

    fn month_names(&self) -> [&'static str; 12] {
        [
            "januari",
            "februari",
            "mars",
            "april",
            "maj",
            "juni",
            "juli",
            "augusti",
            "september",
            "oktober",
            "november",
            "december",
        ]
    }
}
