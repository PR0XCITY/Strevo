use crate::body::{planned_lines, sets_by_exercise, weights_by_day};
use crate::food::{read_food_file, FOOD_LOG, FOOD_MEALS};
use crate::inbox::{check_line, IDEA};
use crate::planner::{due_text, plan_day, DayPlan, Input, Pour};
use crate::store::{
    Find, PlannedExercise, Proposal, Record, Store, Weight, WorkoutLog, WorkoutPlan,
};
use crate::view::{build_view, value_of, DueView, View, WorkoutView};
use crate::{Day, Error, Moment, Result, Weekday};
use serde::Serialize;

pub const WORKOUT_WEEK: &str = "workout_week";
pub const MOST_SESSIONS: usize = 7;
pub const MOST_PROPOSED_MEALS: usize = 7;
const MOST_NAME: usize = 200;
const WEEKS_OF_LOGS: i64 = 8;
const USUAL_DAYS: i64 = 3;
const USUAL_MINUTES: u32 = 120;
const LIFTING: [&str; 38] = [
    "strength",
    "strengthening",
    "weight",
    "weights",
    "weighted",
    "weightlifting",
    "weightlifter",
    "lift",
    "lifts",
    "lifting",
    "powerlifting",
    "deadlift",
    "deadlifts",
    "squat",
    "squats",
    "bench",
    "press",
    "presses",
    "dumbbell",
    "dumbbells",
    "barbell",
    "barbells",
    "kettlebell",
    "kettlebells",
    "pulldown",
    "pulldowns",
    "curl",
    "curls",
    "lunge",
    "lunges",
    "resistance",
    "hypertrophy",
    "bodybuilding",
    "crossfit",
    "kg",
    "lb",
    "lbs",
    "reps",
];
const LIFTING_DAYS: [&str; 5] = ["push", "pull", "leg", "legs", "core"];

pub fn read_week(json: &str) -> Result<Vec<WorkoutPlan>> {
    Ok(serde_json::from_str(json)?)
}

pub fn check_proposal(p: &Proposal) -> Result<()> {
    match p.kind.as_str() {
        WORKOUT_WEEK => {}
        FOOD_LOG | FOOD_MEALS => return check_food_proposal(&p.kind, &p.json),
        _ => return Err(refuse("That suggestion is of a kind Strevo does not know.")),
    }
    let l = read_week(&p.json)?;
    if l.is_empty() || l.len() > MOST_SESSIONS {
        return Err(refuse("Give between 1 and 7 sessions."));
    }
    let mut days: Vec<Weekday> = Vec::new();
    for r in &l {
        check_line(&r.name, 1, MOST_NAME, "session name")?;
        check_line(&r.detail, 0, MOST_NAME, "session detail")?;
        r.check()?;
        if days.contains(&r.weekday) {
            return Err(refuse("Give one session for each weekday."));
        }
        days.push(r.weekday);
    }
    Ok(())
}

pub fn check_food_proposal(kind: &str, json: &str) -> Result<()> {
    let f = read_food_file(json)?;
    if kind == FOOD_LOG && f.is_one_log() || kind == FOOD_MEALS && f.is_meals(MOST_PROPOSED_MEALS) {
        return Ok(());
    }
    Err(refuse("Give one meal of one day, or 1 to 7 meals to save."))
}

fn refuse(s: &str) -> Error {
    Error::Invalid(s.into())
}

pub fn find_lifting(l: &[WorkoutPlan]) -> Option<&str> {
    for r in l {
        if !r.exercises.is_empty() || is_lifting(&r.name) || is_lifting(&r.detail) {
            return Some(&r.name);
        }
    }
    None
}

fn is_lifting(s: &str) -> bool {
    let s = s.to_lowercase();
    let mut days = 0;
    for w in s.split(is_gap) {
        let w = w.trim_start_matches(is_digit);
        if LIFTING.contains(&w) {
            return true;
        }
        days += usize::from(LIFTING_DAYS.contains(&w));
    }
    days > 1 || s.contains("leg day") || s.contains("push day") || s.contains("pull day")
}

fn is_gap(c: char) -> bool {
    !c.is_alphanumeric()
}

fn is_digit(c: char) -> bool {
    c.is_ascii_digit()
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InboxView {
    pub is_shown: bool,
    pub finds: Vec<FindView>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FindView {
    pub id: String,
    pub label: String,
    pub title: String,
    pub detail: String,
    pub by: String,
    pub link: Option<String>,
    pub is_idea: bool,
    pub kind: String,
    pub due: Day,
    pub minutes: u32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SuggestionView {
    pub id: String,
    pub more: usize,
    pub rows: Vec<SuggestedDay>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SuggestedDay {
    pub short: &'static str,
    pub before: String,
    pub before_detail: String,
    pub after: String,
    pub after_detail: String,
    pub before_exercises: Vec<String>,
    pub after_exercises: Vec<String>,
    pub is_changed: bool,
}

pub fn inbox_view(s: &Store, today: Day) -> Result<InboxView> {
    let mut finds = Vec::new();
    for f in s.new_finds()? {
        finds.push(find_view(f, today));
    }
    Ok(InboxView {
        is_shown: !finds.is_empty() || s.is_claude_on()? || s.inbox_folder()?.is_some(),
        finds,
    })
}

fn find_view(f: Find, today: Day) -> FindView {
    let by = match f.due {
        Some(d) if d < today => format!("{}. The date has passed", f.source),
        Some(d) => format!("{}. {}", f.source, due_text(d, today)),
        None => f.source,
    };
    let kind = title_case(&f.kind);
    FindView {
        id: f.id,
        label: kind.clone(),
        title: f.title,
        detail: f.detail,
        by,
        link: f.link,
        is_idea: f.kind == IDEA,
        kind,
        due: f.due.unwrap_or(today.plus(USUAL_DAYS)).max(today),
        minutes: match f.hours {
            Some(h) => (h * 60.0).round() as u32,
            None => USUAL_MINUTES,
        },
    }
}

fn title_case(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(a) => a.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

pub fn suggestion_view(s: &Store, w: Option<&WorkoutView>) -> Result<Option<SuggestionView>> {
    let l = s.week_proposals()?;
    let (Some(p), Some(w)) = (l.first(), w) else {
        return Ok(None);
    };
    let new = read_week(&p.json)?;
    let own: Vec<WorkoutPlan> = s.all()?;
    let mut rows = Vec::new();
    for x in &w.sessions {
        let old = exercises_on(&own, x.weekday);
        let mut r = SuggestedDay {
            short: x.weekday.short_name(),
            before: x.plan_name.clone(),
            before_detail: x.plan_detail.clone(),
            after: x.plan_name.clone(),
            after_detail: x.plan_detail.clone(),
            before_exercises: old.clone(),
            after_exercises: old,
            is_changed: false,
        };
        for n in &new {
            if n.weekday == x.weekday {
                r.after = n.name.clone();
                r.after_detail = n.detail.clone();
                r.after_exercises = planned_lines(&n.exercises);
                r.is_changed = r.after != r.before
                    || r.after_detail != r.before_detail
                    || r.after_exercises != r.before_exercises;
            }
        }
        rows.push(r);
    }
    Ok(Some(SuggestionView {
        id: p.id.clone(),
        more: l.len() - 1,
        rows,
    }))
}

fn exercises_on(l: &[WorkoutPlan], d: Weekday) -> Vec<String> {
    for p in l {
        if p.weekday == d {
            return planned_lines(&p.exercises);
        }
    }
    Vec::new()
}

#[derive(Debug, Serialize)]
pub struct TodayReport {
    pub date: Day,
    pub weekday: &'static str,
    pub note: String,
    pub poured_ml: u32,
    pub total_ml: u32,
    pub is_full: bool,
    pub left: Vec<TaskLine>,
    pub done: Vec<TaskLine>,
    pub due: Vec<DueLine>,
}

#[derive(Debug, Serialize)]
pub struct TaskLine {
    pub name: String,
    pub detail: String,
    pub ml: u32,
    pub state: &'static str,
}

#[derive(Debug, Serialize)]
pub struct DueLine {
    pub name: String,
    pub due: Day,
    pub when: String,
    pub left: String,
}

#[derive(Debug, Serialize)]
pub struct WeekReport {
    pub days: Vec<WeekDayReport>,
}

#[derive(Debug, Serialize)]
pub struct WeekDayReport {
    pub date: Day,
    pub weekday: &'static str,
    pub note: String,
    pub percent: u32,
    pub workout: Option<String>,
    pub tasks: Vec<TaskLine>,
}

#[derive(Debug, Serialize)]
pub struct WorkoutReport {
    pub weights_locked: bool,
    pub rule: String,
    pub keep_off: Vec<String>,
    pub target: Option<String>,
    pub plan: Vec<PlanReport>,
    pub logs: Vec<WorkoutLog>,
    pub weight: Vec<Weight>,
    pub exercises: Vec<String>,
    pub gym: Vec<GymReport>,
}

#[derive(Debug, Serialize)]
pub struct PlanReport {
    pub weekday: Weekday,
    pub name: String,
    pub detail: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub exercises: Vec<PlannedExercise>,
}

#[derive(Debug, Serialize)]
pub struct GymReport {
    pub date: Day,
    pub exercise: String,
    pub sets: Vec<SetReport>,
}

#[derive(Debug, Serialize)]
pub struct SetReport {
    pub kg: f64,
    pub reps: u32,
}

pub fn report_today(s: &Store, today: Day, now: Moment) -> Result<TodayReport> {
    let v = build_view(s, today, None, now)?;
    let i = s.planner_input(today)?;
    let (left, done) = split_tasks(&i, &plan_day(&i, today));
    Ok(TodayReport {
        date: today,
        weekday: today.weekday().long_name(),
        note: v.day.note,
        poured_ml: v.day.poured,
        total_ml: v.day.total,
        is_full: v.day.is_full,
        left,
        done,
        due: v.day.due.into_iter().map(due_line).collect(),
    })
}

pub fn report_week(s: &Store, today: Day, now: Moment) -> Result<WeekReport> {
    let v = build_view(s, today, None, now)?;
    let i = s.planner_input(today)?;
    let mut days = Vec::new();
    for x in &v.week {
        let (mut tasks, done) = split_tasks(&i, &plan_day(&i, x.date));
        tasks.extend(done);
        days.push(WeekDayReport {
            date: x.date,
            weekday: x.date.weekday().long_name(),
            note: x.note.clone(),
            percent: x.percent,
            workout: workout_on(&v, x.date),
            tasks,
        });
    }
    Ok(WeekReport { days })
}

pub fn report_workouts(s: &Store, today: Day, now: Moment) -> Result<WorkoutReport> {
    let Some(w) = build_view(s, today, None, now)?.workout else {
        return Err(refuse("There is no workout plan in Strevo yet."));
    };
    let mut plan = Vec::new();
    for x in &w.sessions {
        let mut exercises = Vec::new();
        if let Some(p) = s.find::<WorkoutPlan>(&[&String::from(x.weekday)])? {
            exercises = p.exercises;
        }
        plan.push(PlanReport {
            weekday: x.weekday,
            name: x.plan_name.clone(),
            detail: x.plan_detail.clone(),
            exercises,
        });
    }
    let from = today.plus(-7 * WEEKS_OF_LOGS);
    let mut logs = Vec::new();
    for l in s.all::<WorkoutLog>()? {
        if l.date > from && l.date <= today {
            logs.push(l);
        }
    }
    logs.sort_by_key(log_date);
    let mut weight = Vec::new();
    for x in weights_by_day(s)? {
        if x.date > from && x.date <= today {
            weight.push(x);
        }
    }
    let mut exercises = Vec::new();
    for x in s.exercises()? {
        exercises.push(x.name);
    }
    Ok(WorkoutReport {
        weights_locked: w.is_locked,
        rule: if w.is_locked {
            "Weights are locked. A week with lifting in it will be refused. Only the user can unlock them, in Strevo.".into()
        } else {
            String::new()
        },
        keep_off: w.avoid,
        target: match w.target {
            Some(t) => Some(format!("{}, {}", t.title, t.left)),
            None => None,
        },
        plan,
        logs,
        weight,
        exercises,
        gym: gym_reports(s, from, today)?,
    })
}

fn gym_reports(s: &Store, from: Day, today: Day) -> Result<Vec<GymReport>> {
    let mut sets = sets_by_exercise(s)?;
    let mut r = Vec::new();
    for e in s.all_exercises()? {
        for (date, l) in sets.remove(&e.id).unwrap_or_default() {
            if date <= from || date > today {
                continue;
            }
            let mut sets = Vec::new();
            for x in l {
                sets.push(SetReport {
                    kg: x.kg,
                    reps: x.reps,
                });
            }
            r.push(GymReport {
                date,
                exercise: e.name.clone(),
                sets,
            });
        }
    }
    r.sort_by_key(gym_date);
    Ok(r)
}

fn gym_date(g: &GymReport) -> Day {
    g.date
}

fn log_date(l: &WorkoutLog) -> Day {
    l.date
}

fn workout_on(v: &View, d: Day) -> Option<String> {
    for x in &v.workout.as_ref()?.sessions {
        if x.date == d {
            return Some(x.name.clone());
        }
    }
    None
}

fn due_line(d: DueView) -> DueLine {
    DueLine {
        name: d.name,
        due: d.due,
        when: d.when,
        left: d.left,
    }
}

fn split_tasks(i: &Input, p: &DayPlan) -> (Vec<TaskLine>, Vec<TaskLine>) {
    let (mut left, mut done) = (Vec::new(), Vec::new());
    for t in &p.tasks {
        let v = value_of(i, p.date, &t.id);
        let x = TaskLine {
            name: t.name.clone(),
            detail: t.detail.clone(),
            ml: t.ml,
            state: match v {
                Pour::Full => "done",
                Pour::Half => "half done",
                Pour::Nothing => "not done",
            },
        };
        if v == Pour::Full {
            done.push(x);
        } else {
            left.push(x);
        }
    }
    (left, done)
}
