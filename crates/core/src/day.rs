use chrono::{
    DateTime, Datelike, NaiveDate, NaiveDateTime, NaiveTime, SecondsFormat, TimeDelta, Utc,
};
use serde::{Deserialize, Serialize};
use std::fmt;

const ROLLOVER_HOURS: i64 = 3;
const FIRST_YEAR: i32 = 2000;
const LAST_YEAR: i32 = 2100;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum Weekday {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
}

impl Weekday {
    pub const ALL: [Weekday; 7] = [
        Weekday::Mon,
        Weekday::Tue,
        Weekday::Wed,
        Weekday::Thu,
        Weekday::Fri,
        Weekday::Sat,
        Weekday::Sun,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn is_weekend(self) -> bool {
        self >= Weekday::Sat
    }

    pub fn short_name(self) -> &'static str {
        ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][self.index()]
    }

    pub fn long_name(self) -> &'static str {
        [
            "Monday",
            "Tuesday",
            "Wednesday",
            "Thursday",
            "Friday",
            "Saturday",
            "Sunday",
        ][self.index()]
    }
}

impl Day {
    pub fn moment_at(self, minute: u32) -> Moment {
        let t = self.0.and_time(NaiveTime::MIN) + TimeDelta::minutes(i64::from(minute));
        match t.and_local_timezone(chrono::Local).earliest() {
            Some(x) => Moment(x.timestamp_millis()),
            None => Moment(t.and_utc().timestamp_millis()),
        }
    }
}

impl TryFrom<String> for Weekday {
    type Error = String;

    fn try_from(s: String) -> Result<Weekday, String> {
        for w in Weekday::ALL {
            if String::from(w) == s {
                return Ok(w);
            }
        }
        Err(format!("{s:?} is not a day like mon"))
    }
}

impl From<Weekday> for String {
    fn from(w: Weekday) -> String {
        w.short_name().to_lowercase()
    }
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(try_from = "String", into = "String")]
pub struct Day(NaiveDate);

impl Day {
    pub fn from_parts(y: i32, m: u32, d: u32) -> Option<Day> {
        if !(FIRST_YEAR..=LAST_YEAR).contains(&y) {
            return None;
        }
        NaiveDate::from_ymd_opt(y, m, d).map(Day)
    }

    pub fn plus(self, n: i64) -> Day {
        Day(self.0 + TimeDelta::days(n))
    }

    pub fn days_since(self, o: Day) -> i64 {
        self.0.signed_duration_since(o.0).num_days()
    }

    pub fn weekday(self) -> Weekday {
        Weekday::ALL[self.0.weekday().num_days_from_monday() as usize]
    }

    pub fn week_start(self) -> Day {
        self.plus(-(self.weekday().index() as i64))
    }

    pub fn is_same_month(self, o: Day) -> bool {
        self.0.year() == o.0.year() && self.0.month() == o.0.month()
    }

    pub fn year(self) -> i32 {
        self.0.year()
    }

    pub fn month_start(self) -> Day {
        self.plus(-i64::from(self.0.day0()))
    }

    pub fn next_month(self) -> Day {
        self.month_start().plus(31).month_start()
    }

    pub fn number(self) -> u32 {
        self.0.day()
    }

    pub fn month_name(self) -> String {
        self.0.format("%B").to_string()
    }

    pub fn long_label(self) -> String {
        self.0.format("%-d %B").to_string()
    }

    pub fn short_label(self) -> String {
        self.0.format("%-d %b").to_string()
    }

    pub fn label(self) -> String {
        format!("{} {}", self.weekday().short_name(), self.short_label())
    }
}

impl fmt::Display for Day {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.format("%Y-%m-%d"))
    }
}

impl TryFrom<String> for Day {
    type Error = String;

    fn try_from(s: String) -> Result<Day, String> {
        let e = format!("{s:?} is not a real date");
        let Ok(n) = NaiveDate::parse_from_str(&s, "%Y-%m-%d") else {
            return Err(e);
        };
        match Day::from_parts(n.year(), n.month(), n.day()) {
            Some(d) if d.to_string() == s => Ok(d),
            _ => Err(e),
        }
    }
}

impl From<Day> for String {
    fn from(d: Day) -> String {
        d.to_string()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Clock(u16);

impl Clock {
    pub const fn from_minutes(m: u16) -> Clock {
        Clock(m)
    }

    pub fn minutes(self) -> i64 {
        i64::from(self.0)
    }
}

impl fmt::Display for Clock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.0 / 60, self.0 % 60)
    }
}

impl TryFrom<String> for Clock {
    type Error = String;

    fn try_from(s: String) -> Result<Clock, String> {
        if let Some((h, m)) = s.split_once(':') {
            if let (Ok(h), Ok(m)) = (h.parse::<u16>(), m.parse::<u16>()) {
                if h < 24 && m < 60 {
                    let c = Clock(h * 60 + m);
                    if c.to_string() == s {
                        return Ok(c);
                    }
                }
            }
        }
        Err(format!("{s:?} is not a time like 08:55"))
    }
}

impl From<Clock> for String {
    fn from(c: Clock) -> String {
        c.to_string()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Moment(i64);

impl Moment {
    pub fn now() -> Moment {
        Moment(Utc::now().timestamp_millis())
    }

    pub const fn from_millis(n: i64) -> Moment {
        Moment(n)
    }

    pub fn millis(self) -> i64 {
        self.0
    }

    pub fn plus_minutes(self, m: u32) -> Moment {
        Moment(self.0 + i64::from(m) * 60_000)
    }
}

impl TryFrom<String> for Moment {
    type Error = String;

    fn try_from(s: String) -> Result<Moment, String> {
        match DateTime::parse_from_rfc3339(&s) {
            Ok(t) => Ok(Moment(t.timestamp_millis())),
            Err(_) => Err(format!("{s:?} is not a time")),
        }
    }
}

impl From<Moment> for String {
    fn from(m: Moment) -> String {
        DateTime::from_timestamp_millis(m.0)
            .unwrap_or_default()
            .to_rfc3339_opts(SecondsFormat::Millis, true)
    }
}

pub fn current_day(t: NaiveDateTime) -> Day {
    Day((t - TimeDelta::hours(ROLLOVER_HOURS)).date())
}

pub fn current_day_at(t: Moment) -> Day {
    match DateTime::from_timestamp_millis(t.0) {
        Some(x) => current_day(x.with_timezone(&chrono::Local).naive_local()),
        None => Day::default(),
    }
}

pub fn minute_of_day(t: NaiveDateTime) -> i64 {
    (t - current_day(t).0.and_time(NaiveTime::MIN)).num_minutes()
}

pub fn minute_now() -> i64 {
    minute_of_day(chrono::Local::now().naive_local())
}

pub fn today() -> Day {
    current_day(chrono::Local::now().naive_local())
}

pub fn now_label() -> String {
    chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}
