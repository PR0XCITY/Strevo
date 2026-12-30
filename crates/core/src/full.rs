use crate::body::{gym_view, weight_view, GymView, WeightView};
use crate::claude::{inbox_view, suggestion_view, InboxView, SuggestionView};
use crate::food::{food_view, FoodView, FoundView, FOOD_LOG};
use crate::planner::{
    is_open_on, list_known, plan_day, task_form, DayKind, DayPlan, Input, Known, KnownKind, Setup,
    TaskForm, TaskState, WeekSetup, FREE_TIMES, HABIT_NAMES,
};
use crate::store::{
    find_wish, has_habits, has_own_workouts, has_places, live_wishes, Place, Store, Tier, Wish,
    WishPick,
};
use crate::view::{build_view, things, View};
use crate::{Clock, Day, Moment, Result, Weekday};
use serde::Serialize;
use std::collections::BTreeMap;

const EXAM_DAYS_AHEAD: i64 = 60;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FullView {
    #[serde(flatten)]
    pub view: View,
    pub plan: PlanView,
    pub ahead: Option<String>,
    pub has_places: bool,
    pub wishes: Vec<WishList>,
    pub inbox: InboxView,
    pub suggestion: Option<SuggestionView>,
    pub weight: WeightView,
    pub gym: GymView,
    pub setup: SetupView,
    pub kinds: Option<KindsView>,
    pub food: Option<FoodView>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SetupView {
    pub needs_habits: bool,
    pub has_file_habits: bool,
    pub has_lock: bool,
    pub habits: Vec<String>,
    pub busy: Vec<Weekday>,
    pub free_from: Clock,
    pub line: String,
    pub choices: [&'static str; 10],
    pub times: [Clock; 5],
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KindsView {
    pub kind: DayKind,
    pub line: String,
    pub can_change: bool,
    pub week: Vec<KindDay>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KindDay {
    pub date: Day,
    pub kind: DayKind,
    pub amount: String,
    pub session: String,
    pub can_change: bool,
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

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WishList {
    pub tier: Tier,
    pub title: &'static str,
    pub is_empty: bool,
    pub lock_note: Option<&'static str>,
    pub wishes: Vec<WishView>,
    pub enjoyed: Vec<EnjoyedView>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WishView {
    pub id: String,
    pub name: String,
    pub detail: String,
    pub place: Place,
    pub timer_minutes: Option<u32>,
    pub once: bool,
    pub picked: Option<&'static str>,
    pub is_held: bool,
}

#[derive(Debug, Serialize)]
pub struct EnjoyedView {
    pub id: String,
    pub name: String,
    pub date: String,
}

fn next_exam(i: &Input, from: Day) -> Option<String> {
    for n in 1..=EXAM_DAYS_AHEAD {
        if let Some(x) = plan_day(i, from.plus(n)).exam {
            if x.has_paper {
                return Some(match n {
                    1 => format!("{} tomorrow", x.exam),
                    n => format!("{} in {n} days", x.exam),
                });
            }
        }
    }
    None
}

pub fn build_full_view(s: &Store, today: Day, date: Option<Day>, now: Moment) -> Result<FullView> {
    let i = s.planner_input(today)?;
    let view = build_view(s, today, date, now)?;
    Ok(FullView {
        inbox: inbox_view(s, today)?,
        suggestion: suggestion_view(s, view.workout.as_ref())?,
        weight: weight_view(s, today, date.unwrap_or(today))?,
        gym: gym_view(s, view.workout.as_ref(), today, date.unwrap_or(today))?,
        food: food_part(s, today, date.unwrap_or(today))?,
        view,
        plan: plan_view(&i, &plan_day(&i, date.unwrap_or(today))),
        ahead: next_exam(&i, date.unwrap_or(today)),
        has_places: has_places(&s.all()?),
        setup: setup_view(s, today)?,
        kinds: kinds_view(&i, date.unwrap_or(today)),
        wishes: wish_lists(s, today, date.unwrap_or(today))?,
    })
}

fn food_part(s: &Store, today: Day, d: Day) -> Result<Option<FoodView>> {
    if !s.is_food_on()? {
        return Ok(None);
    }
    let p = s.pantry_at(d)?;
    let l = s.food_proposals()?;
    let found = match l.first() {
        Some(x) => {
            let (changes, problem) = match s.plan_food(&x.json, today) {
                Ok(u) => (u.changes, None),
                Err(e) => (Vec::new(), Some(e.to_string())),
            };
            Some(FoundView {
                id: x.id.clone(),
                title: if x.kind == FOOD_LOG {
                    "A meal from Claude".into()
                } else {
                    "Meals from Claude".into()
                },
                changes,
                problem,
                more: l.len() - 1,
            })
        }
        None => None,
    };
    Ok(Some(food_view(
        &p,
        today,
        d,
        s.are_weights_locked()?,
        found,
    )))
}

fn setup_view(s: &Store, today: Day) -> Result<SetupView> {
    let w = s.suggested_week(today)?;
    Ok(SetupView {
        needs_habits: s.needs_habits()?,
        has_file_habits: s.profile()?.as_ref().is_some_and(has_habits),
        has_lock: s.has_weight_lock()?,
        line: week_line(&w),
        habits: w.habits,
        busy: w.busy,
        free_from: w.free_from,
        choices: HABIT_NAMES,
        times: FREE_TIMES,
    })
}

fn week_line(w: &WeekSetup) -> String {
    if w.busy.is_empty() {
        return "No busy days.".into();
    }
    let mut l = Vec::new();
    for d in &w.busy {
        l.push(d.short_name());
    }
    format!("Busy {}, free from {}.", l.join(", "), w.free_from)
}

fn kinds_view(i: &Input, d: Day) -> Option<KindsView> {
    let Setup::Week(w) = &i.setup else {
        return None;
    };
    let p = plan_day(i, d);
    let kind = p.kind?;
    let mut week = Vec::new();
    for n in 0..7 {
        let x = d.week_start().plus(n);
        let q = plan_day(i, x);
        week.push(KindDay {
            date: x,
            kind: q.kind?,
            amount: things(u32::try_from(q.tasks.len()).unwrap_or_default()),
            session: session_name(&q, w),
            can_change: x >= i.today,
        });
    }
    Some(KindsView {
        kind,
        line: match kind {
            DayKind::Busy => format!("Your plan starts after {}.", w.free_from),
            DayKind::Free => {
                "The whole day is yours, so there is room for something bigger.".into()
            }
            DayKind::Light => {
                "Ill, travelling or just a bad day. Only tiny versions, and the streak stays safe."
                    .into()
            }
        },
        can_change: d >= i.today,
        week,
    })
}

fn session_name(p: &DayPlan, w: &WeekSetup) -> String {
    for t in &p.tasks {
        if t.id == "wrk" {
            return t.name.clone();
        }
    }
    if has_own_workouts(w) {
        "Rest".into()
    } else {
        String::new()
    }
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

fn wish_lists(s: &Store, today: Day, d: Day) -> Result<Vec<WishList>> {
    let l: Vec<Wish> = s.all()?;
    let p: Vec<WishPick> = s.all()?;
    let mut r = Vec::new();
    for (tier, title) in [
        (Tier::Day, "After a full day"),
        (Tier::Week, "After 5 full days"),
        (Tier::Month, "After 20 full days"),
    ] {
        let slot = if tier == Tier::Day {
            s.day_tier()?
        } else {
            tier
        };
        let is_locked = s.is_locked(today, tier)?;
        let mut wishes = Vec::new();
        for w in live_wishes(&l, tier) {
            let picked = picked_text(&l, &p, w, today);
            wishes.push(WishView {
                id: w.id.clone(),
                name: w.name.clone(),
                detail: wish_detail(w),
                place: w.place,
                timer_minutes: w.timer_minutes,
                once: w.once,
                is_held: is_locked && picked.is_some(),
                picked,
            });
        }
        r.push(WishList {
            tier,
            title,
            is_empty: find_wish(&l, &p, slot, d).is_none(),
            lock_note: if is_locked {
                Some("This bottle is full. Open it, then you can pick another.")
            } else {
                None
            },
            wishes,
            enjoyed: enjoyed_views(&l, tier),
        });
    }
    Ok(r)
}

fn is_picked(l: &[Wish], p: &[WishPick], w: &Wish, slot: Tier, d: Day) -> bool {
    match find_wish(l, p, slot, d) {
        Some(x) => x.id == w.id,
        None => false,
    }
}

fn picked_text(l: &[Wish], p: &[WishPick], w: &Wish, d: Day) -> Option<&'static str> {
    if w.tier != Tier::Day || !has_places(l) {
        return is_picked(l, p, w, w.tier, d).then_some("Filling for this");
    }
    let away = is_picked(l, p, w, Tier::Day, d);
    match (away, is_picked(l, p, w, Tier::DayHome, d)) {
        (false, false) => None,
        (true, true) => Some("Filling for this"),
        _ if w.place != Place::Any => Some("Filling for this"),
        (true, false) => Some("Filling for this away from home"),
        (false, true) => Some("Filling for this at home"),
    }
}

fn wish_detail(w: &Wish) -> String {
    let mut s = String::from(if w.once { "Just once" } else { "Every time" });
    if let Some(m) = w.timer_minutes {
        s += &format!(", {m} min");
    }
    s + match w.place {
        Place::Any => "",
        Place::Away => ", away from home",
        Place::Home => ", at home",
    }
}

fn enjoyed_date(w: &(Day, EnjoyedView)) -> std::cmp::Reverse<Day> {
    std::cmp::Reverse(w.0)
}

fn enjoyed_views(l: &[Wish], t: Tier) -> Vec<EnjoyedView> {
    let mut r = Vec::new();
    for w in l {
        if let (true, Some(d)) = (w.tier == t, w.enjoyed) {
            let v = EnjoyedView {
                id: w.id.clone(),
                name: w.name.clone(),
                date: d.long_label(),
            };
            r.push((d, v));
        }
    }
    r.sort_by_key(enjoyed_date);
    let mut o = Vec::new();
    for x in r {
        o.push(x.1);
    }
    o
}
