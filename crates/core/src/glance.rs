use crate::planner::{due_text, first_part, plan_day, DayPlan, Input, Pour, Task};
use crate::profile::Profile;
use crate::store::{Store, SETUP_DONE};
use crate::view::{focus_view, shown_fill, timer_view, value_of};
use crate::{Day, Moment, Result};
use serde::Serialize;

const LISTED_LINES: usize = 6;
const LISTED_NAMES: usize = 3;
const LEVEL_STEP: u32 = 25;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Glance {
    pub is_ready: bool,
    pub poured: u32,
    pub total: u32,
    pub is_full: bool,
    pub level: u32,
    pub lines: Vec<GlanceLine>,
    pub more: usize,
    pub first: Option<String>,
    pub title: String,
    pub text: String,
    pub classes_end: Option<i64>,
    pub alarms: Vec<Alarm>,
    pub inbox: Option<String>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct GlanceLine {
    pub name: String,
    pub due: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Alarm {
    pub id: String,
    pub ends: Moment,
    pub text: String,
}

pub fn build_glance(s: &Store, today: Day, now: Moment) -> Result<Glance> {
    let i = s.planner_input(today)?;
    let p = plan_day(&i, today);
    let f = shown_fill(&i, &p);
    let l = open_tasks(&i, &p);
    let mut lines = Vec::new();
    for t in l.iter().take(LISTED_LINES) {
        lines.push(GlanceLine {
            name: t.name.clone(),
            due: due_of(&i, today, t),
        });
    }
    let profile = s.profile()?;
    Ok(Glance {
        is_ready: profile.is_some() && s.flag(SETUP_DONE)?,
        poured: f.poured_halves / 2,
        total: f.total,
        is_full: f.is_full(),
        level: if f.is_full() {
            100
        } else {
            f.poured_halves * 50 / f.total.max(1) / LEVEL_STEP * LEVEL_STEP
        },
        more: l.len() - lines.len(),
        lines,
        first: l.first().map(task_id),
        title: greeting_title(profile.as_ref()),
        text: work_text(&l),
        classes_end: last_class_end(&p),
        alarms: list_alarms(s, &i, now)?,
        inbox: inbox_line(s.new_finds()?.len()),
    })
}

fn inbox_line(n: usize) -> Option<String> {
    match n {
        0 => None,
        1 => Some("1 find in your inbox".into()),
        n => Some(format!("{n} finds in your inbox")),
    }
}

pub(crate) fn greeting_title(p: Option<&Profile>) -> String {
    match p {
        Some(p) if !p.name.trim().is_empty() => {
            format!("Hi {}, we have work to do", p.name.trim())
        }
        _ => "Hi, we have work to do".into(),
    }
}

pub(crate) fn open_tasks<'a>(i: &Input, p: &'a DayPlan) -> Vec<&'a Task> {
    let mut l = Vec::new();
    for t in &p.tasks {
        if value_of(i, p.date, &t.id) != Pour::Full {
            l.push(t);
        }
    }
    l
}

fn task_id(t: &&Task) -> String {
    t.id.clone()
}

fn due_of(i: &Input, d: Day, t: &Task) -> Option<String> {
    for q in &i.deadlines {
        if t.is_deadline && q.task_id() == t.id {
            return Some(due_text(q.due, d));
        }
    }
    None
}

pub(crate) fn work_text(l: &[&Task]) -> String {
    let mut n = Vec::new();
    for t in l {
        n.push(first_part(&t.name));
    }
    match n.len() {
        0 => String::new(),
        1 => format!("{} is all that is left. Ready?", n[0]),
        k if k <= LISTED_NAMES => format!(
            "{} and {}. Ready for the first one?",
            n[..k - 1].join(", "),
            n[k - 1]
        ),
        k => format!(
            "{} and {} more. Ready for the first one?",
            n[..LISTED_NAMES - 1].join(", "),
            k - LISTED_NAMES + 1
        ),
    }
}

fn last_class_end(p: &DayPlan) -> Option<i64> {
    let mut e = None;
    for c in &p.classes {
        if !c.is_off {
            e = e.max(Some(c.end.minutes()));
        }
    }
    e
}

fn list_alarms(s: &Store, i: &Input, now: Moment) -> Result<Vec<Alarm>> {
    let mut r = Vec::new();
    if let Some(f) = focus_view(s, i, now)? {
        r.push(Alarm {
            id: f.id,
            ends: Moment::from_millis(f.ends),
            text: format!("{}. Stop here or keep going, both count.", f.name),
        });
    }
    if let Some(t) = timer_view(&s.all()?, now) {
        r.push(Alarm {
            id: format!("{:?} {}", t.tier, t.period),
            ends: Moment::from_millis(t.ends),
            text: format!(
                "{} is over. Stopping on time is what keeps it a reward.",
                t.name
            ),
        });
    }
    Ok(r)
}
