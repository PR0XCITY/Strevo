mod check;
mod pack;
mod plain;
mod prompt;

pub use pack::{describe, describe_dates, pack_of, read_pack, ClassPack, Section};
pub use prompt::timetable_prompt;

use crate::{Clock, Day, Error, Result, Weekday};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCHEMA: u32 = 1;
pub const MAX_BYTES: usize = 1_000_000;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Profile {
    pub schema: u32,
    #[serde(default)]
    pub name: String,
    pub year: Option<u16>,
    pub semester: Semester,
    pub timetable: BTreeMap<Weekday, Vec<Class>>,
    #[serde(default)]
    pub calendar: Calendar,
    #[serde(default)]
    pub exams: Vec<Exam>,
    pub lab_exams: Option<LabExams>,
    #[serde(default)]
    pub habits: Vec<Habit>,
    pub workout: Option<Workout>,
    #[serde(default)]
    pub goals: Vec<Goal>,
    #[serde(default)]
    pub marks: Vec<Day>,
    #[serde(default)]
    pub enjoy: Vec<String>,
    #[serde(default)]
    pub rewards: Rewards,
    pub ideas_until: Option<Day>,
    #[serde(default)]
    pub ideas: Vec<(String, String)>,
    #[serde(default)]
    pub settings: Settings,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Semester {
    pub name: String,
    pub first_class_day: Day,
    pub last_class_day: Day,
    pub before_start: Option<String>,
    pub after_end: Option<AfterEnd>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AfterEnd {
    pub until: Day,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Class {
    pub start: Clock,
    pub end: Clock,
    pub course: String,
    #[serde(default)]
    pub room: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Calendar {
    #[serde(default)]
    pub off: Vec<DayOff>,
    #[serde(default)]
    pub runs_as: Vec<RunsAs>,
    #[serde(default)]
    pub notes: Vec<Note>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DayOff {
    pub date: Day,
    pub name: String,
    pub kind: OffKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OffKind {
    Holiday,
    Event,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunsAs {
    pub date: Day,
    pub day: Weekday,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Note {
    pub date: Day,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exam {
    pub name: String,
    pub papers: Vec<Paper>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Paper {
    pub date: Day,
    #[serde(default)]
    pub slot: String,
    pub course: Option<String>,
    pub has_paper: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LabExams {
    pub label: String,
    #[serde(default)]
    pub assumed: bool,
    pub days: Vec<LabExam>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LabExam {
    pub date: Day,
    pub course: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum Habit {
    Series {
        id: String,
        name: String,
        groups: u32,
        per_group: u32,
        done_at_import: u32,
        done_as_of: Day,
        due: Day,
        ml: u32,
        minutes: u32,
        order: u8,
        why: Option<String>,
    },
    Daily {
        id: String,
        name: String,
        #[serde(default)]
        detail: String,
        ml: u32,
        minutes: u32,
        order: u8,
        source: Option<Source>,
        focus: Option<FocusStyle>,
        goal_date: Option<Day>,
        exam_version: Option<ExamVersion>,
    },
    Review {
        id: String,
        name: String,
        #[serde(default)]
        detail: String,
        ml: u32,
        minutes: u32,
        order: u8,
        #[serde(default)]
        drop_rank: u8,
        #[serde(default)]
        cost: String,
    },
    FreeDay {
        id: String,
        name: String,
        #[serde(default)]
        detail: String,
        ml: u32,
        minutes: u32,
        order: u8,
        #[serde(default)]
        drop_rank: u8,
        from: Option<Day>,
        to: Option<Day>,
        #[serde(default)]
        cost: String,
        cancelled_class_version: Option<ShortVersion>,
    },
}

impl Habit {
    pub fn id(&self) -> &str {
        match self {
            Habit::Series { id, .. }
            | Habit::Daily { id, .. }
            | Habit::Review { id, .. }
            | Habit::FreeDay { id, .. } => id,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Leetcode,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FocusStyle {
    Levels,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExamVersion {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub detail: String,
    pub ml: u32,
    pub minutes: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShortVersion {
    pub name: String,
    #[serde(default)]
    pub detail: String,
    pub ml: u32,
    pub minutes: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Workout {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub weights_locked: bool,
    #[serde(default)]
    pub lock_note: String,
    #[serde(default)]
    pub after_unlock_avoid: Vec<String>,
    pub order: u8,
    pub ml: u32,
    pub minutes: u32,
    pub week: [Session; 7],
    pub exam_day: ShortVersion,
    pub target: Option<Target>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Session {
    pub name: String,
    #[serde(default)]
    pub detail: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    pub from: f64,
    pub to: f64,
    pub unit: String,
    pub by: Day,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Goal {
    pub name: String,
    pub value: Option<String>,
    pub track: Option<String>,
    pub by: Option<Day>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Rewards {
    pub day: Option<Reward>,
    pub day_at_home: Option<Reward>,
    pub week: Option<Reward>,
    pub month: Option<Reward>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Reward {
    pub name: String,
    pub timer_minutes: Option<u32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct Settings {
    pub nudge_minutes: u32,
    pub day_ends_at: Clock,
    pub bedtime: Clock,
    pub greeting_name: String,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            nudge_minutes: 10,
            day_ends_at: Clock::from_minutes(3 * 60),
            bedtime: Clock::from_minutes(22 * 60 + 30),
            greeting_name: String::new(),
        }
    }
}

pub fn read_profile(b: &[u8]) -> Result<Profile> {
    if b.len() >= MAX_BYTES {
        return Err(Error::Profile("The file is larger than 1 MB.".into()));
    }
    let v: serde_json::Value = match serde_json::from_slice(b) {
        Ok(v) => v,
        Err(e) => {
            let m = format!(
                "The file is not valid JSON. It breaks off or has a typo at line {}.",
                e.line()
            );
            return Err(Error::Profile(m));
        }
    };
    if v.get("schema").and_then(serde_json::Value::as_u64) != Some(u64::from(SCHEMA)) {
        return Err(Error::Profile(
            "This is not a Strevo file. It has to start with \"schema\": 1, a schema 1 profile."
                .into(),
        ));
    }
    let p: Profile = match serde_path_to_error::deserialize(&v) {
        Ok(p) => p,
        Err(e) => {
            let at = e.path().to_string();
            return Err(Error::Profile(plain::explain(&at, &e.inner().to_string())));
        }
    };
    match check::find_first_problem(&p, &v) {
        Some(m) => Err(Error::Profile(m)),
        None => Ok(p),
    }
}
