use crate::planner::{
    is_open_on, list_known, plan_day, task_form, DayPlan, Input, Known, KnownKind, TaskForm,
    TaskState,
};
use crate::store::Store;
use crate::view::{build_view, View};
use crate::{Day, Moment, Result};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Serialize)]
pub struct FullView {
    #[serde(flatten)]
    pub view: View,
    pub plan: PlanView,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanView {
    pub menus: BTreeMap<String, TaskMenu>,
    pub skipped: Vec<SkippedView>,
    pub skip_note: Option<String>,
    pub can_bring_back: bool,
    pub habits: Vec<HabitView>,
    pub removed: Vec<HabitView>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskMenu {
    pub can_skip: bool,
    pub form: Option<TaskForm>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct SkippedView {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HabitView {
    pub name: String,
    pub detail: String,
    pub is_on: bool,
    pub form: TaskForm,
}

pub fn build_full_view(s: &Store, today: Day, date: Option<Day>, now: Moment) -> Result<FullView> {
    let i = s.planner_input(today)?;
    Ok(FullView {
        view: build_view(s, today, date, now)?,
        plan: plan_view(&i, &plan_day(&i, date.unwrap_or(today))),
    })
}

fn plan_view(i: &Input, p: &DayPlan) -> PlanView {
    let is_ahead = p.date >= i.today;
    let mut menus = BTreeMap::new();
    for t in &p.tasks {
        if is_ahead && t.can_skip() {
            let m = TaskMenu {
                can_skip: is_open_on(i, p.date, t),
                form: if t.can_change() {
                    Some(task_form(i, t))
                } else {
                    None
                },
            };
            menus.insert(t.id.clone(), m);
        }
    }
    let mut skipped = Vec::new();
    for t in &p.skipped {
        skipped.push(SkippedView {
            id: t.id.clone(),
            name: t.name.clone(),
        });
    }
    let (mut habits, mut removed) = (Vec::new(), Vec::new());
    for k in list_known(i) {
        if k.state == TaskState::Removed {
            removed.push(habit_view(i, &k));
        } else if k.kind == KnownKind::Habit {
            habits.push(habit_view(i, &k));
        }
    }
    PlanView {
        menus,
        skipped,
        skip_note: match p.skipped_ml {
            0 => None,
            n => Some(format!(
                "The first one is free. The other {n} ml still count."
            )),
        },
        can_bring_back: is_ahead,
        habits,
        removed,
    }
}

fn habit_view(i: &Input, k: &Known) -> HabitView {
    let t = &k.task;
    let mut detail = format!("{} ml, {} min", t.ml, t.minutes);
    if let Some(d) = k.starts {
        if k.kind == KnownKind::OneDay {
            detail = format!("{}, {detail}", d.label());
        } else if d > i.today {
            detail = format!("{detail}, from {}", d.short_label());
        }
    }
    HabitView {
        name: if t.parts > 0 {
            t.head.clone()
        } else {
            t.name.clone()
        },
        detail,
        is_on: k.state == TaskState::On,
        form: task_form(i, t),
    }
}
