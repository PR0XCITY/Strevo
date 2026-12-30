use crate::profile::Target;
use crate::store::{
    is_same_exercise, Exercise, GymSet, PlannedExercise, Store, Weight, WorkoutPlan,
};
use crate::view::WorkoutView;
use crate::{Day, Result};
use serde::Serialize;
use std::collections::BTreeMap;

const PACE_DAYS: i64 = 56;
const LEAST_PACE_DAYS: i64 = 7;
const STEADY_GRAMS: f64 = 50.0;
const FAST_GRAMS: f64 = 1000.0;
const LOCKED: &str = "Locked until your doctor clears you";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeightView {
    pub now: Option<String>,
    pub goal: Option<String>,
    pub quiet: Option<&'static str>,
    pub pace: Option<String>,
    pub chart: Option<ChartView>,
    pub entries: Vec<WeightEntry>,
    pub first: Day,
}

#[derive(Debug, Serialize)]
pub struct WeightEntry {
    pub date: Day,
    pub label: String,
    pub kg: f64,
    pub text: String,
}

#[derive(Debug, Serialize)]
pub struct ChartView {
    pub points: Vec<ChartPoint>,
    pub goal: Vec<(f64, f64)>,
}

#[derive(Debug, Serialize)]
pub struct ChartPoint {
    pub x: f64,
    pub y: f64,
    pub label: String,
    pub text: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GymView {
    pub is_locked: bool,
    pub is_open: bool,
    pub note: Option<String>,
    pub day: String,
    pub exercises: Vec<ExerciseView>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseView {
    pub id: String,
    pub name: String,
    pub line: String,
    pub plan: Option<String>,
    pub last: Option<GymDay>,
    pub sets: Vec<SetView>,
    pub next_kg: Option<f64>,
    pub next_reps: Option<u32>,
    pub history: Vec<GymDay>,
}

#[derive(Clone, Debug, Serialize)]
pub struct GymDay {
    pub label: String,
    pub text: String,
}

#[derive(Debug, Serialize)]
pub struct SetView {
    pub id: String,
    pub kg: f64,
    pub reps: u32,
    pub text: String,
}

struct Goal {
    from: f64,
    to: f64,
    by: Day,
}

pub type SetsByDay = BTreeMap<Day, Vec<GymSet>>;

fn date_of(w: &Weight) -> Day {
    w.date
}

fn set_order(x: &GymSet) -> (u32, String) {
    (x.position, x.id.clone())
}

pub fn weights_by_day(s: &Store) -> Result<Vec<Weight>> {
    let mut l: Vec<Weight> = s.all()?;
    l.sort_by_key(date_of);
    Ok(l)
}

pub fn sets_by_exercise(s: &Store) -> Result<BTreeMap<String, SetsByDay>> {
    let mut l: Vec<GymSet> = s.all()?;
    l.sort_by_key(set_order);
    let mut m: BTreeMap<String, SetsByDay> = BTreeMap::new();
    for x in l {
        m.entry(x.exercise_id.clone())
            .or_default()
            .entry(x.date)
            .or_default()
            .push(x);
    }
    Ok(m)
}

fn dated(d: Day, near: Day) -> String {
    if d.year() == near.year() {
        d.label()
    } else {
        format!("{} {}", d.short_label(), d.year())
    }
}

fn weight_goal(t: Option<&Target>) -> Option<Goal> {
    let t = t?;
    t.unit.trim().eq_ignore_ascii_case("kg").then_some(Goal {
        from: t.from,
        to: t.to,
        by: t.by,
    })
}

pub fn weight_view(s: &Store, today: Day, d: Day) -> Result<WeightView> {
    let l = weights_by_day(s)?;
    let p = s.profile()?;
    let t = match &p {
        Some(p) => p.workout.as_ref(),
        None => None,
    };
    let g = match t {
        Some(w) => weight_goal(w.target.as_ref()),
        None => None,
    };
    let mut entries = Vec::new();
    for w in l.iter().rev() {
        entries.push(WeightEntry {
            date: w.date,
            label: dated(w.date, today),
            kg: w.kg,
            text: format!("{} kg", w.kg),
        });
    }
    Ok(WeightView {
        now: l.last().map(weight_text),
        goal: g.as_ref().map(goal_text),
        quiet: match l.len() {
            0 => Some("Log it now and then. Your line starts with the second one."),
            1 => Some("One more on another day, and your line starts here."),
            _ => None,
        },
        pace: pace_line(&l, g.as_ref()),
        chart: draw_chart(&l, g.as_ref(), today),
        entries,
        first: d.min(today),
    })
}

fn weight_text(w: &Weight) -> String {
    format!("{} kg", w.kg)
}

fn goal_text(g: &Goal) -> String {
    format!("{} by {}", g.to, g.by.short_label())
}

fn pace_line(l: &[Weight], g: Option<&Goal>) -> Option<String> {
    let last = l.last()?;
    let mut first = last;
    for w in l.iter().rev() {
        if last.date.days_since(w.date) <= PACE_DAYS {
            first = w;
        }
    }
    let n = last.date.days_since(first.date);
    if n < LEAST_PACE_DAYS {
        return None;
    }
    let grams = (last.kg - first.kg) * 7000.0 / n as f64;
    let size = (grams.abs() / 10.0).round() * 10.0;
    if size < STEADY_GRAMS {
        return Some("Holding steady.".into());
    }
    let amount = if size >= FAST_GRAMS {
        format!("{:.1} kg", size / 1000.0)
    } else {
        format!("{size} g")
    };
    let way = if grams < 0.0 { "Down" } else { "Up" };
    let is_wanted = match g {
        Some(g) => (g.to - last.kg) * grams > 0.0,
        None => false,
    };
    Some(if size > FAST_GRAMS {
        format!("{way} about {amount} a week. That is fast, go gently.")
    } else if is_wanted {
        format!("About {amount} a week. Steady is the point.")
    } else {
        format!("{way} about {amount} a week.")
    })
}

fn goal_at(g: &Goal, start: Day, d: Day) -> f64 {
    let n = g.by.days_since(start);
    if n <= 0 || d >= g.by {
        return g.to;
    }
    g.from + (g.to - g.from) * d.days_since(start) as f64 / n as f64
}

fn goal_corners(g: &Goal, start: Day, end: Day) -> Vec<(Day, f64)> {
    let mut r = vec![(start, goal_at(g, start, start))];
    if g.by > start && g.by < end {
        r.push((g.by, g.to));
    }
    r.push((end, goal_at(g, start, end)));
    r
}

fn draw_chart(l: &[Weight], g: Option<&Goal>, today: Day) -> Option<ChartView> {
    let (a, b) = (l.first()?.date, l.last()?.date);
    let span = b.days_since(a);
    if span == 0 {
        return None;
    }
    let (end, line) = match g {
        Some(g) => {
            let e = b.plus((span / 5).max(1));
            (e, goal_corners(g, a, e))
        }
        None => (b, Vec::new()),
    };
    let (mut low, mut high) = (f64::MAX, f64::MIN);
    for w in l {
        low = low.min(w.kg);
        high = high.max(w.kg);
    }
    for (_, kg) in &line {
        low = low.min(*kg);
        high = high.max(*kg);
    }
    if high - low < 1.0 {
        let m = (high + low) / 2.0;
        (low, high) = (m - 0.5, m + 0.5);
    }
    let days = end.days_since(a);
    let mut points = Vec::new();
    for w in l {
        points.push(ChartPoint {
            x: share(w.date.days_since(a) as f64, days as f64),
            y: share(high - w.kg, high - low),
            label: dated(w.date, today),
            text: weight_text(w),
        });
    }
    let mut goal = Vec::new();
    for (d, kg) in line {
        goal.push((
            share(d.days_since(a) as f64, days as f64),
            share(high - kg, high - low),
        ));
    }
    Some(ChartView { points, goal })
}

fn share(x: f64, of: f64) -> f64 {
    ((x / of).clamp(0.0, 1.0) * 10_000.0).round() / 10_000.0
}

pub fn set_text(x: &GymSet) -> String {
    if x.kg == 0.0 {
        format!("{} reps", x.reps)
    } else {
        format!("{} kg x {}", x.kg, x.reps)
    }
}

pub fn sets_text(l: &[GymSet]) -> String {
    let mut r: Vec<(f64, Vec<String>)> = Vec::new();
    for x in l {
        match r.last_mut() {
            Some((kg, n)) if *kg == x.kg => n.push(x.reps.to_string()),
            _ => r.push((x.kg, vec![x.reps.to_string()])),
        }
    }
    let mut o = Vec::new();
    for (kg, n) in r {
        let n = n.join(", ");
        o.push(if kg == 0.0 {
            format!("{n} reps")
        } else {
            format!("{kg} kg x {n}")
        });
    }
    o.join("; ")
}

pub fn planned_text(x: &PlannedExercise) -> String {
    let n = match (x.sets, x.reps) {
        (Some(a), Some(b)) => format!("{a} x {b}"),
        (Some(1), None) => "1 set".into(),
        (Some(a), None) => format!("{a} sets"),
        (None, Some(b)) => format!("{b} reps"),
        (None, None) => String::new(),
    };
    match (n.is_empty(), x.kg) {
        (true, Some(kg)) => format!("{kg} kg"),
        (false, Some(kg)) if kg > 0.0 => format!("{n} at {kg} kg"),
        _ => n,
    }
}

pub fn planned_lines(l: &[PlannedExercise]) -> Vec<String> {
    let mut r = Vec::new();
    for x in l {
        let t = planned_text(x);
        r.push(if t.is_empty() {
            x.name.clone()
        } else {
            format!("{}, {t}", x.name)
        });
    }
    r
}

fn planned_on(s: &Store, w: Option<&WorkoutView>, d: Day) -> Result<Vec<PlannedExercise>> {
    let Some(w) = w else {
        return Ok(Vec::new());
    };
    for x in &w.sessions {
        if x.date != d || x.is_rest || x.name != x.plan_name {
            continue;
        }
        if let Some(p) = s.find::<WorkoutPlan>(&[&String::from(x.weekday)])? {
            return Ok(p.exercises);
        }
    }
    Ok(Vec::new())
}

pub fn gym_view(s: &Store, w: Option<&WorkoutView>, today: Day, d: Day) -> Result<GymView> {
    let is_locked = s.are_weights_locked()?;
    let plan = if is_locked {
        Vec::new()
    } else {
        planned_on(s, w, d)?
    };
    let mut sets = sets_by_exercise(s)?;
    let mut exercises = Vec::new();
    for e in s.exercises()? {
        let l = sets.remove(&e.id).unwrap_or_default();
        exercises.push(exercise_view(e, l, &plan, d));
    }
    let avoid = match w {
        Some(w) => w.avoid.join(", "),
        None => String::new(),
    };
    Ok(GymView {
        is_locked,
        is_open: !is_locked && d <= today,
        note: if is_locked {
            Some(LOCKED.into())
        } else if avoid.is_empty() {
            None
        } else {
            Some(format!("Start light. Still off the list: {avoid}."))
        },
        day: d.label(),
        exercises,
    })
}

fn exercise_view(e: Exercise, mut l: SetsByDay, plan: &[PlannedExercise], d: Day) -> ExerciseView {
    let own = l.remove(&d).unwrap_or_default();
    let before = l.range(..d).next_back();
    let mut last = None;
    if let Some((k, x)) = before {
        last = Some(GymDay {
            label: dated(*k, d),
            text: sets_text(x),
        });
    }
    let mut planned = None;
    for x in plan {
        if is_same_exercise(&x.name, &e.name) {
            planned = Some(x);
        }
    }
    let guide = match before {
        Some((_, x)) => own.last().or(x.first()),
        None => own.last(),
    };
    let (mut next_kg, mut next_reps) = match guide {
        Some(x) => (Some(x.kg), Some(x.reps)),
        None => (None, None),
    };
    if let (Some(p), true) = (planned, own.is_empty()) {
        next_kg = p.kg.or(next_kg);
        next_reps = p.reps.or(next_reps);
    }
    let mut history = Vec::new();
    for (k, x) in l.iter().rev() {
        history.push(GymDay {
            label: dated(*k, d),
            text: sets_text(x),
        });
    }
    let mut sets = Vec::new();
    for x in &own {
        sets.push(SetView {
            id: x.id.clone(),
            kg: x.kg,
            reps: x.reps,
            text: set_text(x),
        });
    }
    ExerciseView {
        id: e.id,
        name: e.name,
        line: match (own.is_empty(), &last) {
            (false, _) => sets_text(&own),
            (true, Some(x)) => x.text.clone(),
            (true, None) => "no sets yet".into(),
        },
        plan: match planned.map(planned_text) {
            Some(t) if !t.is_empty() => Some(t),
            _ => None,
        },
        last,
        sets,
        next_kg,
        next_reps,
        history,
    }
}
