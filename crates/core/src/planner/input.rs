use super::change::{TaskChange, TaskSkip};
use crate::profile::Profile;
use crate::{Clock, Day, Weekday};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const HABIT_NAMES: [&str; 10] = [
    "Study",
    "Coding practice",
    "Work out",
    "Read",
    "Job hunt",
    "Side project",
    "Learn a language",
    "Meditate",
    "Write",
    "Tidy up",
];

pub const WORKOUT_CHOICES: [(&str, &str); 7] = [
    ("Rest", "Recovery is part of the plan"),
    ("Walk, 30 min", "Any pace"),
    ("Easy run, 20 min", "You should be able to talk"),
    ("Strength, 30 min", "Push, pull, legs, core"),
    ("Cycle, 30 min", "Easy pace"),
    ("Stretch or yoga, 20 min", "Slow is the point"),
    ("A sport you like", "Counts as much as the gym"),
];

#[derive(Clone, Debug)]
pub struct Input {
    pub today: Day,
    pub setup: Setup,
    pub own: Option<WeekSetup>,
    pub overrides: BTreeMap<Day, Override>,
    pub cancels: Vec<Cancel>,
    pub papers: BTreeMap<Day, bool>,
    pub customs: Vec<CustomTask>,
    pub habits: BTreeMap<String, HabitState>,
    pub workouts: BTreeMap<Weekday, (String, String)>,
    pub deadlines: Vec<Deadline>,
    pub logs: BTreeMap<Day, Vec<Log>>,
    pub skips: Vec<TaskSkip>,
    pub changes: Vec<TaskChange>,
}

#[derive(Clone, Debug)]
pub enum Setup {
    Timetable(Box<Profile>),
    Week(WeekSetup),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct WeekSetup {
    pub habits: Vec<String>,
    pub busy: Vec<Weekday>,
    pub free_from: Clock,
    pub sessions: [u8; 7],
    pub gentle: bool,
}

impl Default for WeekSetup {
    fn default() -> WeekSetup {
        WeekSetup {
            habits: Vec::new(),
            busy: Weekday::ALL[..5].to_vec(),
            free_from: Clock::from_minutes(17 * 60),
            sessions: [0, 3, 1, 3, 1, 4, 5],
            gentle: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Override {
    Off,
    RunsAs(Weekday),
    Kind(DayKind),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DayKind {
    Busy,
    Free,
    Light,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cancel {
    pub date: Day,
    pub start: Clock,
    pub course: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CustomTask {
    pub id: String,
    pub name: String,
    pub ml: u32,
    pub minutes: u32,
    pub when: When,
    pub date: Option<Day>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum When {
    EveryDay,
    WorkDays,
    FreeDays,
    JustThisDay,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HabitState {
    pub done_count: u32,
    pub as_of: Option<Day>,
    pub paused: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Deadline {
    pub id: String,
    pub name: String,
    pub start: Day,
    pub due: Day,
    pub minutes_needed: u32,
    pub is_closed: bool,
}

impl Deadline {
    pub fn task_id(&self) -> String {
        format!("dl{}", self.id)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "f64", into = "f64")]
pub enum Pour {
    Nothing,
    Half,
    Full,
}

impl Pour {
    pub fn halves(self) -> u32 {
        self as u32
    }
}

impl TryFrom<f64> for Pour {
    type Error = String;

    fn try_from(v: f64) -> Result<Pour, String> {
        for p in [Pour::Nothing, Pour::Half, Pour::Full] {
            if f64::from(p) == v {
                return Ok(p);
            }
        }
        Err("a pour is 0, 0.5 or 1".into())
    }
}

impl From<Pour> for f64 {
    fn from(p: Pour) -> f64 {
        f64::from(p.halves()) / 2.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogSource {
    User,
    Focus,
    Leetcode,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "SavedLog")]
pub struct Log {
    pub date: Day,
    pub task_id: String,
    pub value: Pour,
    pub ml: u32,
    pub minutes: u32,
    pub day_total: u32,
    pub source: LogSource,
    pub parts: u32,
}

#[derive(Deserialize)]
struct SavedLog {
    date: Day,
    task_id: String,
    value: Pour,
    ml: u32,
    minutes: u32,
    day_total: u32,
    source: LogSource,
    parts: Option<u32>,
}

impl From<SavedLog> for Log {
    fn from(l: SavedLog) -> Log {
        Log {
            date: l.date,
            task_id: l.task_id,
            value: l.value,
            ml: l.ml,
            minutes: l.minutes,
            day_total: l.day_total,
            source: l.source,
            parts: l.parts.unwrap_or(u32::from(l.value == Pour::Full)),
        }
    }
}

impl Input {
    pub fn new(today: Day, setup: Setup) -> Input {
        Input {
            today,
            setup,
            own: None,
            overrides: BTreeMap::new(),
            cancels: Vec::new(),
            papers: BTreeMap::new(),
            customs: Vec::new(),
            habits: BTreeMap::new(),
            workouts: BTreeMap::new(),
            deadlines: Vec::new(),
            logs: BTreeMap::new(),
            skips: Vec::new(),
            changes: Vec::new(),
        }
    }

    pub fn own_week(&self) -> Option<&WeekSetup> {
        match &self.setup {
            Setup::Week(w) => Some(w),
            Setup::Timetable(_) => self.own.as_ref(),
        }
    }

    pub fn log(&self, d: Day, id: &str) -> Option<&Log> {
        for l in self.logs.get(&d)? {
            if l.task_id == id {
                return Some(l);
            }
        }
        None
    }

    pub(super) fn is_touched(&self, d: Day, id: &str) -> bool {
        match self.log(d, id) {
            Some(l) => l.value != Pour::Nothing,
            None => false,
        }
    }

    pub(super) fn is_paused(&self, id: &str) -> bool {
        match self.habits.get(id) {
            Some(h) => h.paused,
            None => false,
        }
    }

    pub(super) fn deadline(&self, id: &str) -> Option<&Deadline> {
        for q in &self.deadlines {
            if q.id == id {
                return Some(q);
            }
        }
        None
    }

    pub(super) fn minutes_left(&self, q: &Deadline, before: Day) -> u32 {
        let k = q.task_id();
        let mut n = 0;
        for (_, l) in self.logs.range(..before) {
            for x in l {
                if x.task_id == k {
                    n += x.minutes * x.value.halves();
                }
            }
        }
        q.minutes_needed.saturating_sub(n / 2)
    }

    pub fn parts_done_before(&self, id: &str, first: (u32, Day), end: (u32, Day), d: Day) -> u32 {
        let (mut n, mut e) = first;
        let (total, due) = end;
        if let Some(h) = self.habits.get(id) {
            if let Some(a) = h.as_of {
                (n, e) = (h.done_count, a);
            }
        }
        let mut x = d;
        while x <= e && n > 0 {
            n = n.saturating_sub(self.parts_logged(x, id));
            x = x.plus(1);
        }
        x = e.plus(1);
        while x < d && n < total {
            n += match self.log(x, id) {
                Some(l) if x < self.today || l.value == Pour::Full => l.parts,
                None if x < self.today => 0,
                _ if self.is_skipped(x, id) || self.is_resting(x, id, id, id) => 0,
                _ => parts_asked(total - n, due, x),
            };
            x = x.plus(1);
        }
        n
    }

    pub fn parts_logged(&self, d: Day, id: &str) -> u32 {
        match self.log(d, id) {
            Some(l) => l.parts,
            None => 0,
        }
    }
}

pub(super) fn parts_asked(left: u32, due: Day, d: Day) -> u32 {
    match u32::try_from(due.days_since(d) + 1) {
        Ok(n) if n > 0 => left.div_ceil(n),
        _ => left.min(1),
    }
}
