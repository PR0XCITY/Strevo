mod change;
mod deadline;
mod focus;
mod input;
mod pour;
mod review;
mod timetable;
mod week;
mod words;

pub use change::{
    is_open_on, list_known, task_form, Known, KnownKind, TaskChange, TaskEdit, TaskForm, TaskSkip,
    TaskState,
};
pub(crate) use deadline::due_text;
pub use deadline::{judge_deadline, list_due, DueLine, Fit, Verdict};
pub use focus::{
    done_label, plan_focus, FocusOption, FocusPlan, Level, LEAST_MINUTES, MOST_MINUTES,
};
pub use input::{
    Cancel, CustomTask, DayKind, Deadline, HabitState, Input, Log, LogSource, Override, Pour,
    Setup, WeekSetup, When, HABIT_NAMES, WORKOUT_CHOICES,
};
pub use pour::{
    count_streak, day_fill, full_days_in_month, full_days_in_week, has_pour, is_month_reward_ready,
    is_week_reward_ready, Fill,
};

pub use review::{full_days_line, skipped_line, WHYS};
pub(crate) use week::{usual_kind, FREE_TIMES, RESERVED, WORKOUT};

use crate::{Clock, Day, Weekday};
use deadline::{allocate, deadline_task, Allocation};
use serde::Serialize;
use std::collections::btree_map::{BTreeMap, Entry};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: String,
    pub name: String,
    pub detail: String,
    pub ml: u32,
    pub minutes: u32,
    pub parts: u32,
    pub order: u8,
    pub drop_rank: u8,
    pub cost: String,
    pub is_new: bool,
    pub is_deadline: bool,
    pub has_levels: bool,
    pub key: String,
    pub head: String,
    pub tail: String,
    pub writes_detail: bool,
}

pub fn leetcode_task(i: &Input, p: &DayPlan) -> Option<String> {
    let l = match &i.setup {
        Setup::Timetable(x) if i.own.is_none() => timetable::leetcode_keys(x),
        _ => vec![week::LEVELLED.into()],
    };
    for t in &p.tasks {
        if l.contains(&t.key) {
            return Some(t.id.clone());
        }
    }
    None
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassSlot {
    pub start: Clock,
    pub end: Clock,
    pub course: String,
    pub room: String,
    pub is_off: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExamSlot {
    pub exam: String,
    pub slot: String,
    pub name: String,
    pub has_paper: bool,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DayPlan {
    pub date: Day,
    pub note: String,
    pub free: String,
    pub kind: Option<DayKind>,
    pub busy_until: Option<Clock>,
    pub headline: String,
    pub classes: Vec<ClassSlot>,
    pub usual: Option<Weekday>,
    pub runs_as: Option<Weekday>,
    pub exam: Option<ExamSlot>,
    pub lab: Option<String>,
    pub reminder: Option<String>,
    pub tasks: Vec<Task>,
    pub dropped: Vec<String>,
    pub skipped: Vec<Task>,
    pub skipped_ml: u32,
    pub capacity: i64,
    pub spare: i64,
}

type BaseDays = BTreeMap<Day, DayPlan>;

pub fn plan_day(i: &Input, d: Day) -> DayPlan {
    let mut b = BaseDays::new();
    let a = allocate(i, &i.deadlines, &mut b);
    finish_day(i, &a, &mut b, d)
}

pub fn plan_days(i: &Input, from: Day, to: Day) -> Vec<DayPlan> {
    let mut b = BaseDays::new();
    let a = allocate(i, &i.deadlines, &mut b);
    let mut r = Vec::new();
    let mut d = from;
    while d <= to {
        r.push(finish_day(i, &a, &mut b, d));
        d = d.plus(1);
    }
    r
}

fn finish_day(i: &Input, a: &Allocation, b: &mut BaseDays, d: Day) -> DayPlan {
    let mut p = base_day(i, b, d).clone();
    let mut l = Vec::new();
    for t in p.tasks {
        if a.has_dropped(d, &t.id) {
            p.dropped.push(first_part(&t.name).into());
        } else {
            l.push(t);
        }
    }
    let g = a.given_on(d);
    for x in g {
        if let Some(q) = i.deadline(&x.0) {
            l.push(deadline_task(i, q, d, x.1));
        }
    }
    for q in &i.deadlines {
        let Some(m) = logged_deadline_minutes(i, q, d) else {
            continue;
        };
        if d <= i.today && !a.gives(d, &q.id) {
            l.push(deadline_task(i, q, d, m));
        }
    }
    p.tasks = sort_tasks(l);
    p.spare = p.capacity - total_minutes(&p.tasks);
    p
}

fn logged_deadline_minutes(i: &Input, q: &Deadline, d: Day) -> Option<u32> {
    let l = i.log(d, &q.task_id())?;
    (l.minutes > 0 && (l.value != Pour::Nothing || d < i.today)).then_some(l.minutes)
}

fn base_day<'a>(i: &Input, b: &'a mut BaseDays, d: Day) -> &'a DayPlan {
    match b.entry(d) {
        Entry::Occupied(e) => e.into_mut(),
        Entry::Vacant(e) => e.insert(build_base_day(i, d)),
    }
}

fn build_base_day(i: &Input, d: Day) -> DayPlan {
    let mut p = match &i.setup {
        Setup::Timetable(f) => timetable::plan(i, f, d),
        Setup::Week(w) => week::plan(i, w, d),
    };
    change::apply_changes(i, &mut p);
    p.tasks = sort_tasks(p.tasks);
    p.spare = p.capacity - total_minutes(&p.tasks);
    p
}

pub(crate) fn first_part(s: &str) -> &str {
    s.split(',').next().unwrap_or(s)
}

fn total_minutes(l: &[Task]) -> i64 {
    let mut n = 0;
    for t in l {
        n += i64::from(t.minutes);
    }
    n
}

fn task_order(t: &Task) -> u8 {
    t.order
}

fn sort_tasks(mut l: Vec<Task>) -> Vec<Task> {
    l.sort_by_key(task_order);
    l
}

fn custom_task(c: &CustomTask, o: u8) -> Task {
    Task {
        id: c.id.clone(),
        key: c.id.clone(),
        name: c.name.clone(),
        ml: c.ml,
        minutes: c.minutes,
        order: o,
        cost: "You added this yourself, so it mattered to you.".into(),
        ..Task::default()
    }
}
