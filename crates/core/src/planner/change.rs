use super::words::count_of;
use super::{custom_task, timetable, week, DayPlan, Input, Pour, Setup, Task, When};
use crate::profile::Habit;
use crate::Day;
use serde::{Deserialize, Serialize};

pub const EXAM_REVISION: &str = "exam:revise";
pub const EXAM_PRACTICE: &str = "exam:practise";
const WORKOUT: &str = "wrk";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TaskSkip {
    pub date: Day,
    pub task_id: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TaskState {
    #[default]
    On,
    Off,
    Removed,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TaskChange {
    pub task_key: String,
    pub since: Day,
    pub state: TaskState,
    pub name: Option<String>,
    pub detail: Option<String>,
    pub ml: Option<u32>,
    pub minutes: Option<u32>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskEdit {
    pub name: Option<String>,
    pub detail: Option<String>,
    pub ml: Option<u32>,
    pub minutes: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskForm {
    pub key: String,
    pub title: String,
    pub name: String,
    pub tail: String,
    pub detail: String,
    pub writes_detail: bool,
    pub ml: u32,
    pub minutes: u32,
    pub removal: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnownKind {
    Habit,
    Extra,
    OneDay,
}

#[derive(Clone, Debug)]
pub struct Known {
    pub task: Task,
    pub kind: KnownKind,
    pub starts: Option<Day>,
    pub state: TaskState,
}

impl Known {
    pub fn habit(task: Task) -> Known {
        Known {
            task,
            kind: KnownKind::Habit,
            starts: None,
            state: TaskState::On,
        }
    }

    pub fn extra(task: Task) -> Known {
        Known {
            kind: KnownKind::Extra,
            ..Known::habit(task)
        }
    }
}

impl Task {
    pub fn can_skip(&self) -> bool {
        !self.key.is_empty()
    }

    pub fn can_change(&self) -> bool {
        self.can_skip() && self.key != WORKOUT
    }
}

impl Input {
    pub fn change_on(&self, d: Day, key: &str) -> Option<&TaskChange> {
        let mut b: Option<&TaskChange> = None;
        for c in &self.changes {
            let is_later = match b {
                Some(x) => c.since > x.since,
                None => true,
            };
            if c.task_key == key && c.since <= d && is_later {
                b = Some(c);
            }
        }
        b
    }

    pub(super) fn state_on(&self, d: Day, key: &str) -> TaskState {
        match self.change_on(d, key) {
            Some(c) => c.state,
            None => TaskState::On,
        }
    }

    pub(super) fn is_resting(&self, d: Day, habit: &str, key: &str, task: &str) -> bool {
        let stopped = self.is_paused(habit) || self.state_on(d, key) != TaskState::On;
        stopped && !self.is_touched(d, task)
    }

    pub(super) fn is_skipped(&self, d: Day, task: &str) -> bool {
        for s in &self.skips {
            if s.date == d && s.task_id == task {
                return !self.is_touched(d, task);
            }
        }
        false
    }
}

pub(super) fn apply_changes(i: &Input, p: &mut DayPlan) {
    let d = p.date;
    let mut l = Vec::new();
    for mut t in std::mem::take(&mut p.tasks) {
        apply_edit(i, d, &mut t);
        if i.is_resting(d, &t.id, &t.key, &t.id) {
            continue;
        }
        if t.can_skip() && i.is_skipped(d, &t.id) {
            p.skipped.push(t);
        } else {
            l.push(t);
        }
    }
    p.tasks = l;
    p.skipped = in_skip_order(i, d, std::mem::take(&mut p.skipped));
    for t in p.skipped.iter().skip(1) {
        p.skipped_ml += t.ml;
    }
}

fn in_skip_order(i: &Input, d: Day, l: Vec<Task>) -> Vec<Task> {
    let mut r = Vec::new();
    for s in &i.skips {
        for t in &l {
            if s.date == d && s.task_id == t.id {
                r.push(t.clone());
            }
        }
    }
    r
}

fn apply_edit(i: &Input, d: Day, t: &mut Task) {
    let Some(c) = i.change_on(d, &t.key) else {
        return;
    };
    if let Some(n) = &c.name {
        t.name = if t.tail.is_empty() {
            n.clone()
        } else {
            format!("{n} {}", t.tail)
        };
        t.head = n.clone();
    }
    match &c.detail {
        Some(s) if !(t.writes_detail && s.is_empty()) => t.detail = s.clone(),
        _ => {}
    }
    t.ml = c.ml.unwrap_or(t.ml);
    t.minutes = c.minutes.unwrap_or(t.minutes);
}

pub fn list_known(i: &Input) -> Vec<Known> {
    let d = i.today;
    let mut l = match &i.setup {
        Setup::Timetable(p) => timetable::known_tasks(i, p, d),
        Setup::Week(w) => week::known_tasks(w),
    };
    for c in &i.customs {
        let k = Known::habit(custom_task(c, 0));
        match (c.when, c.date) {
            (When::JustThisDay, Some(x)) if x >= d => l.push(Known {
                kind: KnownKind::OneDay,
                starts: Some(x),
                ..k
            }),
            (When::JustThisDay, _) => {}
            _ => l.push(k),
        }
    }
    for k in &mut l {
        apply_edit(i, d, &mut k.task);
        k.state = match i.state_on(d, &k.task.key) {
            TaskState::On if i.is_paused(&k.task.id) => TaskState::Off,
            s => s,
        };
    }
    l
}

pub fn task_form(i: &Input, t: &Task) -> TaskForm {
    let own = match i.change_on(i.today, &t.key) {
        Some(c) => c.detail.clone(),
        None => None,
    };
    TaskForm {
        key: t.key.clone(),
        title: t.name.clone(),
        name: if t.tail.is_empty() {
            t.name.clone()
        } else {
            t.head.clone()
        },
        tail: t.tail.clone(),
        detail: if t.writes_detail {
            own.unwrap_or_default()
        } else {
            t.detail.clone()
        },
        writes_detail: t.writes_detail,
        ml: t.ml,
        minutes: t.minutes,
        removal: removal_line(i, t),
    }
}

fn removal_line(i: &Input, t: &Task) -> String {
    let n = if t.writes_detail { &t.head } else { &t.name };
    for c in &i.customs {
        if let (true, When::JustThisDay, Some(d)) = (c.id == t.key, c.when, c.date) {
            return format!("{n} will leave {}.", d.label());
        }
    }
    let from = if i.is_touched(i.today, &t.id) {
        "tomorrow"
    } else {
        "today"
    };
    match parts_left(i, &t.key) {
        Some((k, due)) => format!(
            "{n} has {} left, due {}, and will stop from {from} on.",
            count_of(i64::from(k), "part"),
            due.short_label()
        ),
        None => format!("{n} will stop from {from} on, and past days stay as they are."),
    }
}

fn parts_left(i: &Input, key: &str) -> Option<(u32, Day)> {
    let Setup::Timetable(p) = &i.setup else {
        return None;
    };
    for h in &p.habits {
        if let Habit::Series {
            id,
            groups,
            per_group,
            done_at_import,
            done_as_of,
            due,
            ..
        } = h
        {
            if id == key {
                let n = groups * per_group;
                let first = (*done_at_import, *done_as_of);
                let k = i.parts_done_before(id, first, (n, *due), i.today)
                    + i.parts_logged(i.today, id);
                return Some((n.saturating_sub(k), *due));
            }
        }
    }
    None
}

impl TaskChange {
    pub fn next(i: &Input, key: &str) -> TaskChange {
        let c = i.change_on(i.today, key).cloned().unwrap_or_default();
        TaskChange {
            task_key: key.into(),
            since: i.today,
            ..c
        }
    }

    pub fn edited(self, e: &TaskEdit) -> TaskChange {
        TaskChange {
            name: trimmed(&e.name).or(self.name),
            detail: trimmed(&e.detail).or(self.detail),
            ml: e.ml.or(self.ml),
            minutes: e.minutes.or(self.minutes),
            ..self
        }
    }
}

fn trimmed(s: &Option<String>) -> Option<String> {
    Some(s.as_ref()?.trim().into())
}

pub fn is_open_on(i: &Input, d: Day, t: &Task) -> bool {
    match i.log(d, &t.id) {
        Some(l) => l.value == Pour::Nothing,
        None => true,
    }
}
