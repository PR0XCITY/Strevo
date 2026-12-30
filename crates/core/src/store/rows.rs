use crate::planner::{Cancel, CustomTask, DayKind, Log, TaskChange, TaskSkip};
use crate::{Day, Error, Moment, Result, Weekday};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

const MAX_PARTS: u32 = 10_000;
const MAX_NAME: usize = 200;
const MAX_MINUTES: u32 = 60_000;
const MAX_ML: u32 = 100;
const MAX_TIMER_MINUTES: u32 = 720;
const MAX_TASK_MINUTES: u32 = 600;
const MAX_DEADLINE_DAYS: i64 = 730;
const LEAST_WEIGHT: f64 = 20.0;
const MOST_WEIGHT: f64 = 400.0;
pub const MOST_KG: f64 = 500.0;
pub const MOST_REPS: u32 = 200;
pub const MOST_SETS: u32 = 20;
pub const MOST_EXERCISES: usize = 12;
pub const MOST_EXERCISE_NAME: usize = 60;

pub trait Record: Serialize + DeserializeOwned {
    const TABLE: &'static str;
    const KEYS: &'static [&'static str];

    fn check(&self) -> Result<()> {
        Ok(())
    }

    fn is_shared(&self) -> bool {
        true
    }
}

pub(crate) mod flag {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(b: &bool, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_u8(u8::from(*b))
    }

    pub fn deserialize<'a, D: Deserializer<'a>>(d: D) -> Result<bool, D::Error> {
        Ok(u8::deserialize(d)? != 0)
    }
}

pub(crate) mod as_text {
    use serde::de::{DeserializeOwned, Error as _};
    use serde::{ser::Error as _, Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<T: Serialize, S: Serializer>(v: &T, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&serde_json::to_string(v).map_err(S::Error::custom)?)
    }

    pub fn deserialize<'a, T: DeserializeOwned, D: Deserializer<'a>>(d: D) -> Result<T, D::Error> {
        serde_json::from_str(&String::deserialize(d)?).map_err(D::Error::custom)
    }
}

macro_rules! record {
    ($t:ty, $n:literal, $k:expr) => {
        impl Record for $t {
            const TABLE: &'static str = $n;
            const KEYS: &'static [&'static str] = &$k;
        }
    };
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProfileDoc {
    pub id: String,
    pub json: String,
    pub imported_at: Day,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RunsAsDay {
    Off,
    #[serde(untagged)]
    Weekday(Weekday),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DayOverride {
    pub date: Day,
    pub runs_as: Option<RunsAsDay>,
    pub kind: Option<DayKind>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PaperOverride {
    pub date: Day,
    #[serde(with = "flag")]
    pub has_paper: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HabitRow {
    pub habit_id: String,
    pub done_count: u32,
    pub as_of: Option<Day>,
    #[serde(with = "flag")]
    pub paused: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeadlineStatus {
    Open,
    Done,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DeadlineRow {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub start: Day,
    pub due: Day,
    pub minutes_needed: u32,
    pub status: DeadlineStatus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FocusResult {
    Full,
    Half,
    Left,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FocusSession {
    pub id: String,
    pub date: Day,
    pub task_id: String,
    pub minutes: u32,
    pub started: Moment,
    pub ends: Moment,
    pub result: Option<FocusResult>,
}

impl FocusSession {
    pub fn half_at(&self) -> Moment {
        let (a, b) = (self.started.millis(), self.ends.millis());
        Moment::from_millis(a + (b - a) / 2)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkoutPlan {
    pub weekday: Weekday,
    pub name: String,
    pub detail: String,
    #[serde(default, with = "as_text")]
    pub exercises: Vec<PlannedExercise>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlannedExercise {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kg: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sets: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reps: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Weight {
    pub date: Day,
    pub kg: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Exercise {
    pub id: String,
    pub name: String,
    pub position: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GymSet {
    pub id: String,
    pub date: Day,
    pub exercise_id: String,
    pub position: u32,
    pub kg: f64,
    pub reps: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkoutLog {
    pub date: Day,
    pub name: String,
    pub value: crate::planner::Pour,
    pub km: Option<f64>,
    pub minutes: Option<u32>,
    pub note: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tier {
    Day,
    DayHome,
    Week,
    Month,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RewardRow {
    pub tier: Tier,
    pub name: String,
    pub timer_minutes: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    Any,
    Away,
    Home,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wish {
    pub id: String,
    pub tier: Tier,
    pub name: String,
    pub place: Place,
    pub timer_minutes: Option<u32>,
    #[serde(with = "flag")]
    pub once: bool,
    pub position: u32,
    pub enjoyed: Option<Day>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WishPick {
    pub slot: Tier,
    pub since: Day,
    pub wish_id: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RewardClaim {
    pub tier: Tier,
    pub period: String,
    pub claimed_at: Moment,
    #[serde(default)]
    pub name: String,
    pub ends: Option<Moment>,
    pub wish_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GoalRow {
    pub id: String,
    pub name: String,
    pub value: Option<String>,
    pub track: Option<String>,
    pub due: Option<Day>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Idea {
    pub id: String,
    pub name: String,
    pub detail: String,
    pub parked_at: Day,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FindState {
    New,
    Added,
    Hidden,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Find {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub detail: String,
    pub source: String,
    pub link: Option<String>,
    pub due: Option<Day>,
    pub hours: Option<f64>,
    pub state: FindState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProposalState {
    Open,
    Accepted,
    Rejected,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Proposal {
    pub id: String,
    pub kind: String,
    pub json: String,
    pub state: ProposalState,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Review {
    pub week: Day,
    pub why: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Setting {
    pub key: String,
    pub value: String,
    #[serde(with = "flag")]
    pub local: bool,
}

record!(DayOverride, "day_override", ["date"]);
record!(TaskSkip, "task_skip", ["date", "task_id"]);
record!(Cancel, "class_cancel", ["date", "start", "course"]);
record!(PaperOverride, "paper_override", ["date"]);
record!(HabitRow, "habit_state", ["habit_id"]);
record!(WorkoutLog, "workout_log", ["date", "name"]);
record!(WishPick, "wish_pick", ["slot", "since"]);
record!(RewardClaim, "reward_claim", ["tier", "period"]);
record!(Review, "review", ["week"]);

impl Record for FocusSession {
    const TABLE: &'static str = "focus_session";
    const KEYS: &'static [&'static str] = &["id"];

    fn check(&self) -> Result<()> {
        if self.ends != self.started.plus_minutes(self.minutes) {
            return Err(Error::Invalid("That focus has a wrong end.".into()));
        }
        check_amounts(0, self.minutes)
    }
}

impl Record for WorkoutPlan {
    const TABLE: &'static str = "workout_plan";
    const KEYS: &'static [&'static str] = &["weekday"];

    fn check(&self) -> Result<()> {
        if is_long(&self.detail) {
            return Err(Error::Invalid("That detail is too long.".into()));
        }
        if self.exercises.len() > MOST_EXERCISES {
            return Err(Error::Invalid(format!(
                "Give at most {MOST_EXERCISES} exercises for a day."
            )));
        }
        for x in &self.exercises {
            check_exercise_name(&x.name)?;
            check_lift(x.kg.unwrap_or_default(), x.reps.unwrap_or(1))?;
            if !(1..=MOST_SETS).contains(&x.sets.unwrap_or(1)) {
                return Err(Error::Invalid(format!("Give 1 to {MOST_SETS} sets.")));
            }
        }
        check_name(&self.name)
    }
}

impl Record for Weight {
    const TABLE: &'static str = "weight";
    const KEYS: &'static [&'static str] = &["date"];

    fn check(&self) -> Result<()> {
        if !(LEAST_WEIGHT..=MOST_WEIGHT).contains(&self.kg) {
            return Err(Error::Invalid(
                "Give a weight between 20 and 400 kg.".into(),
            ));
        }
        if !is_step_of(self.kg, 10.0) {
            return Err(Error::Invalid("One decimal is enough.".into()));
        }
        Ok(())
    }
}

impl Record for Exercise {
    const TABLE: &'static str = "exercise";
    const KEYS: &'static [&'static str] = &["id"];

    fn check(&self) -> Result<()> {
        check_exercise_name(&self.name)
    }
}

impl Record for GymSet {
    const TABLE: &'static str = "gym_set";
    const KEYS: &'static [&'static str] = &["id"];

    fn check(&self) -> Result<()> {
        check_lift(self.kg, self.reps)
    }
}

impl Record for Find {
    const TABLE: &'static str = "find";
    const KEYS: &'static [&'static str] = &["id"];

    fn check(&self) -> Result<()> {
        crate::inbox::check_find(self)
    }
}

impl Record for Proposal {
    const TABLE: &'static str = "proposal";
    const KEYS: &'static [&'static str] = &["id"];

    fn check(&self) -> Result<()> {
        crate::claude::check_proposal(self)
    }
}

impl Record for ProfileDoc {
    const TABLE: &'static str = "profile_doc";
    const KEYS: &'static [&'static str] = &["id"];

    fn check(&self) -> Result<()> {
        crate::profile::read_profile(self.json.as_bytes())?;
        Ok(())
    }
}

impl Record for GoalRow {
    const TABLE: &'static str = "goal";
    const KEYS: &'static [&'static str] = &["id"];

    fn check(&self) -> Result<()> {
        check_name(&self.name)
    }
}

impl Record for Idea {
    const TABLE: &'static str = "idea";
    const KEYS: &'static [&'static str] = &["id"];

    fn check(&self) -> Result<()> {
        check_name(&self.name)
    }
}

impl Record for RewardRow {
    const TABLE: &'static str = "reward";
    const KEYS: &'static [&'static str] = &["tier"];

    fn check(&self) -> Result<()> {
        check_name(&self.name)
    }
}

impl Record for Wish {
    const TABLE: &'static str = "wish";
    const KEYS: &'static [&'static str] = &["id"];

    fn check(&self) -> Result<()> {
        if self.tier == Tier::DayHome {
            return Err(Error::Invalid("A wish needs one of the bottles.".into()));
        }
        if !(1..=MAX_TIMER_MINUTES).contains(&self.timer_minutes.unwrap_or(1)) {
            return Err(Error::Invalid(
                "Pick a timer between 1 minute and 12 hours.".into(),
            ));
        }
        check_name(&self.name)
    }
}

impl Record for Setting {
    const TABLE: &'static str = "setting";
    const KEYS: &'static [&'static str] = &["key"];

    fn check(&self) -> Result<()> {
        if self.key == super::setup::WEEK {
            super::setup::read_week_setup(&self.value)?;
        }
        crate::food::check_setting(&self.key, &self.value)?;
        Ok(())
    }

    fn is_shared(&self) -> bool {
        !self.local
    }
}

impl Record for CustomTask {
    const TABLE: &'static str = "task_custom";
    const KEYS: &'static [&'static str] = &["id"];

    fn check(&self) -> Result<()> {
        check_name(&self.name)?;
        check_amounts(self.ml, self.minutes)
    }
}

impl Record for Log {
    const TABLE: &'static str = "log";
    const KEYS: &'static [&'static str] = &["date", "task_id"];

    fn check(&self) -> Result<()> {
        if self.parts > MAX_PARTS {
            return Err(Error::Invalid("That is too many parts.".into()));
        }
        check_amounts(self.ml, self.minutes)
    }
}

impl Record for TaskChange {
    const TABLE: &'static str = "task_change";
    const KEYS: &'static [&'static str] = &["task_key", "since"];

    fn check(&self) -> Result<()> {
        if let Some(s) = &self.name {
            check_name(s)?;
        }
        if self.detail.as_deref().is_some_and(is_long) {
            return Err(Error::Invalid("That detail is too long.".into()));
        }
        if !(1..=MAX_ML).contains(&self.ml.unwrap_or(1)) {
            return Err(Error::Invalid("Pick between 1 and 100 ml.".into()));
        }
        if !(1..=MAX_TASK_MINUTES).contains(&self.minutes.unwrap_or(1)) {
            return Err(Error::Invalid("Pick between 1 minute and 10 hours.".into()));
        }
        Ok(())
    }
}

impl Record for DeadlineRow {
    const TABLE: &'static str = "deadline";
    const KEYS: &'static [&'static str] = &["id"];

    fn check(&self) -> Result<()> {
        check_name(&self.name)?;
        check_name(&self.kind)?;
        check_amounts(0, self.minutes_needed)?;
        if self.minutes_needed == 0 {
            return Err(Error::Invalid("Say how long it will take.".into()));
        }
        if self.due < self.start {
            return Err(Error::Invalid("The due date is before the start.".into()));
        }
        if self.due.days_since(self.start) > MAX_DEADLINE_DAYS {
            return Err(Error::Invalid(
                "The due date is over two years away.".into(),
            ));
        }
        Ok(())
    }
}

fn check_name(s: &str) -> Result<()> {
    if s.trim().is_empty() {
        return Err(Error::Invalid("Give it a name first.".into()));
    }
    if is_long(s) {
        return Err(Error::Invalid("That name is too long.".into()));
    }
    Ok(())
}

fn check_exercise_name(s: &str) -> Result<()> {
    if s.trim().is_empty() {
        return Err(Error::Invalid("Give it a name first.".into()));
    }
    crate::inbox::check_line(s, 1, MOST_EXERCISE_NAME, "exercise name")
}

fn check_lift(kg: f64, reps: u32) -> Result<()> {
    if !(0.0..=MOST_KG).contains(&kg) || !is_step_of(kg, 100.0) {
        return Err(Error::Invalid(
            "Give the weight in kg, from 0 to 500.".into(),
        ));
    }
    if !(1..=MOST_REPS).contains(&reps) {
        return Err(Error::Invalid(format!("Give 1 to {MOST_REPS} reps.")));
    }
    Ok(())
}

fn is_step_of(x: f64, parts: f64) -> bool {
    (x * parts - (x * parts).round()).abs() < 1e-6
}

fn is_long(s: &str) -> bool {
    s.chars().count() > MAX_NAME
}

fn check_amounts(ml: u32, m: u32) -> Result<()> {
    if ml > MAX_ML || m > MAX_MINUTES {
        return Err(Error::Invalid("That amount is too large.".into()));
    }
    Ok(())
}
