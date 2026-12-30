use crate::planner::{
    count_streak, day_fill, done_label, full_days_in_month, full_days_in_week, full_days_line,
    has_pour, list_due, list_known, plan_day, plan_days, plan_focus, skipped_line, ClassSlot,
    DayPlan, ExamSlot, Fill, Fit, FocusPlan, Input, KnownKind, Level, Pour, Setup, TaskState,
    Verdict, WHYS,
};
use crate::profile::{Habit, Profile, Target, Workout};
use crate::store::{
    find_claim, find_wish, has_own_workouts, has_places, named_reward, DeadlineRow, GoalRow, Idea,
    Review, RewardClaim, Store, Tier, Wish, WishPick,
};
use crate::{Day, Moment, Result, Weekday};
use serde::Serialize;
use std::collections::BTreeMap;

const WEEK_GOAL: u32 = 5;
const MONTH_GOAL: u32 = 20;
const STALE_MINUTES: u32 = 720;
const USUAL_DAYS: i64 = 3;
pub const NO_WISH: &str = "Add something worth filling this for";
const STUDY_KINDS: [&str; 4] = ["DA", "Lab report", "Project", "Quiz"];
const USUAL_KINDS: [&str; 4] = ["Assignment", "Work", "Errand", "Test"];

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub today: Day,
    pub is_ready: bool,
    pub has_profile: bool,
    pub semester: String,
    pub day: DayView,
    pub week_title: String,
    pub previous_week: Day,
    pub next_week: Day,
    pub week: Vec<WeekDay>,
    pub months: Vec<MonthView>,
    pub lab_label: String,
    pub year: YearView,
    pub goals: Vec<GoalView>,
    pub streak: u32,
    pub streak_line: String,
    pub focus: Option<FocusView>,
    pub timer: Option<TimerView>,
    pub review: ReviewView,
    pub deadline_form: DeadlineForm,
    pub workout: Option<WorkoutView>,
    pub shelf: Vec<BottleView>,
    pub rewards: BTreeMap<String, String>,
    pub at_home: bool,
    pub enjoy: Vec<String>,
    pub ideas: Vec<Idea>,
    pub ideas_line: String,
    pub added: Vec<AddedItem>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DayView {
    pub date: Day,
    pub label: String,
    pub weekday: String,
    pub previous: Day,
    pub next: Day,
    pub is_open: bool,
    pub note: String,
    pub reminder: Option<String>,
    pub free: String,
    pub headline: String,
    pub is_off: bool,
    pub can_clear: bool,
    pub runs_as: Option<Weekday>,
    pub exam: Option<ExamSlot>,
    pub classes: Vec<ClassSlot>,
    pub tasks: Vec<TaskView>,
    pub poured: u32,
    pub total: u32,
    pub percent: u32,
    pub is_full: bool,
    pub new_line: Option<String>,
    pub drop_line: Option<String>,
    pub due: Vec<DueView>,
    pub cost: String,
    pub next_task: Option<NextTask>,
    pub reward_line: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskView {
    pub id: String,
    pub name: String,
    pub detail: String,
    pub cost: String,
    pub ml: u32,
    pub value: Pour,
    pub status: String,
    pub is_new: bool,
    pub focus: Option<FocusPlan>,
}

#[derive(Debug, Serialize)]
pub struct NextTask {
    pub id: String,
    pub label: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeekDay {
    pub date: Day,
    pub name: String,
    pub short: String,
    pub is_picked: bool,
    pub note: String,
    pub is_off: bool,
    pub can_clear: bool,
    pub exam: Option<ExamSlot>,
    pub classes: Vec<ClassSlot>,
    pub percent: u32,
}

#[derive(Debug, Serialize)]
pub struct MonthView {
    pub name: String,
    pub pad: usize,
    pub days: Vec<MonthDay>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonthDay {
    pub date: Day,
    pub label: String,
    pub number: u32,
    pub tag: String,
    pub kind: MonthKind,
    pub is_picked: bool,
    pub is_changed: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MonthKind {
    Free,
    Classes,
    Paper,
    Lab,
}

#[derive(Debug, Serialize)]
pub struct YearView {
    pub title: String,
    pub pad: usize,
    pub months: Vec<YearMonth>,
    pub days: Vec<YearDay>,
}

#[derive(Debug, Serialize)]
pub struct YearMonth {
    pub name: String,
    pub column: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct YearDay {
    pub label: String,
    pub percent: u32,
    pub mark: Mark,
    pub is_picked: bool,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mark {
    None,
    Paper,
    Deadline,
}

#[derive(Debug, Serialize)]
pub struct GoalView {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkoutView {
    pub title: String,
    pub is_locked: bool,
    pub lock_note: String,
    pub avoid: Vec<String>,
    pub sessions: Vec<SessionView>,
    pub target: Option<TargetView>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionView {
    pub date: Day,
    pub weekday: Weekday,
    pub short: String,
    pub name: String,
    pub detail: String,
    pub plan_name: String,
    pub plan_detail: String,
    pub value: Pour,
    pub is_rest: bool,
    pub is_open: bool,
    pub is_picked: bool,
}

#[derive(Debug, Serialize)]
pub struct TargetView {
    pub title: String,
    pub from: String,
    pub to: String,
    pub left: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BottleView {
    pub tier: Tier,
    pub name: String,
    pub when: String,
    pub percent: u32,
    pub is_full: bool,
    pub is_open: bool,
    pub is_timed: bool,
    pub ends: Option<i64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FocusView {
    pub id: String,
    pub date: Day,
    pub task: String,
    pub name: String,
    pub done_label: &'static str,
    pub started: i64,
    pub half_at: i64,
    pub ends: i64,
}

#[derive(Debug, Serialize)]
pub struct TimerView {
    pub tier: Tier,
    pub period: String,
    pub name: String,
    pub ends: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewView {
    pub is_due: bool,
    pub line: String,
    pub skipped: String,
    pub why: Option<String>,
    pub whys: Vec<WhyView>,
}

#[derive(Debug, Serialize)]
pub struct WhyView {
    pub name: &'static str,
    pub fix: &'static str,
}

#[derive(Debug, Serialize)]
pub struct DeadlineForm {
    pub kinds: [&'static str; 4],
    pub hint: &'static str,
    pub first: Day,
    pub due: Day,
}

#[derive(Debug, Serialize)]
pub struct DueView {
    pub id: String,
    pub name: String,
    pub when: String,
    pub left: String,
    pub logged: String,
    pub short: Option<String>,
    pub tone: DueTone,
    pub kind: String,
    pub title: String,
    pub due: Day,
    pub minutes: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DueTone {
    Calm,
    Near,
    Late,
}

#[derive(Debug, Serialize)]
pub struct VerdictView {
    pub fit: Fit,
    pub title: &'static str,
    pub detail: String,
    pub already: Option<String>,
}

impl From<Verdict> for VerdictView {
    fn from(v: Verdict) -> VerdictView {
        VerdictView {
            title: v.fit.title(),
            fit: v.fit,
            detail: v.detail,
            already: v.already,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct AddedItem {
    pub id: String,
    pub kind: AddedKind,
    pub name: String,
    pub detail: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AddedKind {
    Task,
    Goal,
}

type Plans = BTreeMap<Day, DayPlan>;

pub fn build_view(s: &Store, today: Day, date: Option<Day>, now: Moment) -> Result<View> {
    let i = s.planner_input(today)?;
    let d = date.unwrap_or(today);
    let p = match &i.setup {
        Setup::Timetable(p) => Some(p.as_ref()),
        Setup::Week(_) => None,
    };
    let y = shown_year(p, d);
    let l = plan_range(&i, p, y, d);
    let rows = s.all()?;
    let picks = s.all()?;
    let rewards = reward_names(&rows, &picks, d);
    let day_tier = s.day_tier()?;
    let claims = s.all()?;
    let f = shown_fill(&i, &l[&d]);
    let shelf = shelf_view(&i, d, f, (&rows, &picks), &claims, day_tier);
    let mut day = day_view(&i, &l[&d], f, reward_line(f, &shelf[0]), s.last_level()?);
    day.due = due_views(&i, d, &s.all()?);
    let lab = p.and_then(lab_label).unwrap_or_default();
    let goals = goal_views(p, &i, &l, d, &s.all()?);
    Ok(View {
        today,
        is_ready: s.is_ready()?,
        has_profile: p.is_some(),
        semester: p.map(semester_name).unwrap_or_default(),
        week_title: format!("Week of {}", d.week_start().short_label()),
        previous_week: d.plus(-7),
        next_week: d.plus(7),
        week: week_view(&i, &l, d),
        months: match p {
            Some(p) => month_views(&i, &l, d, semester_months(p), &lab),
            None => Vec::new(),
        },
        lab_label: lab,
        year: year_view(&i, p, &l, y, d),
        goals,
        streak: count_streak(&i),
        streak_line: streak_line(&i),
        focus: focus_view(s, &i, now)?,
        timer: timer_view(&claims, now),
        review: review_view(&i, d, &s.all()?),
        deadline_form: DeadlineForm {
            kinds: if p.is_some() {
                STUDY_KINDS
            } else {
                USUAL_KINDS
            },
            hint: if p.is_some() {
                "Which subject, which one?"
            } else {
                "What needs to be done?"
            },
            first: today,
            due: today.plus(USUAL_DAYS),
        },
        workout: workout_view(&i, p, &l, d, s.are_weights_locked()?),
        shelf,
        rewards,
        at_home: day_tier == Tier::DayHome,
        enjoy: s.enjoyed()?,
        ideas: newest_first(s.all()?),
        ideas_line: ideas_line(p),
        added: added_items(s, &i)?,
        day,
    })
}

fn semester_name(p: &Profile) -> String {
    p.semester.name.clone()
}

fn lab_label(p: &Profile) -> Option<String> {
    Some(p.lab_exams.as_ref()?.label.clone())
}

fn shown_year(p: Option<&Profile>, d: Day) -> i32 {
    match p.and_then(profile_year) {
        Some(y) if y > d.year() => y,
        _ => d.year(),
    }
}

fn profile_year(p: &Profile) -> Option<i32> {
    p.year.map(i32::from)
}

fn year_bounds(y: i32) -> (Day, Day) {
    let a = Day::from_parts(y, 1, 1).unwrap_or_default();
    let b = Day::from_parts(y, 12, 31).unwrap_or(a);
    (a, b)
}

fn plan_range(i: &Input, p: Option<&Profile>, y: i32, d: Day) -> Plans {
    let (mut a, mut b) = year_bounds(y);
    a = a.min(d.week_start());
    b = b.max(d.week_start().plus(6));
    let mut m = Plans::new();
    for x in plan_days(i, a, b) {
        m.insert(x.date, x);
    }
    if let Some((f, t)) = p.map(semester_months) {
        for (from, to) in [(f, t.min(a.plus(-1))), (f.max(b.plus(1)), t)] {
            for x in plan_days(i, from, to) {
                m.insert(x.date, x);
            }
        }
    }
    m
}

fn semester_months(p: &Profile) -> (Day, Day) {
    let s = &p.semester;
    (
        s.first_class_day.month_start(),
        s.last_class_day.next_month().plus(-1),
    )
}

fn percent_of(f: Fill) -> u32 {
    (f.ratio() * 100.0).round() as u32
}

fn fill_on(i: &Input, d: Day) -> Fill {
    if i.logs.contains_key(&d) {
        day_fill(i, d)
    } else {
        Fill::default()
    }
}

pub(crate) fn value_of(i: &Input, d: Day, id: &str) -> Pour {
    match i.log(d, id) {
        Some(l) => l.value,
        None => Pour::Nothing,
    }
}

fn day_view(i: &Input, p: &DayPlan, f: Fill, reward_line: String, last: Level) -> DayView {
    let d = p.date;
    let mut tasks = Vec::new();
    let mut new = 0;
    let mut next = None;
    let mut cost = "Nothing left to leave. Go enjoy it.".to_string();
    for t in &p.tasks {
        let v = value_of(i, d, &t.id);
        new += u32::from(t.is_new);
        if v != Pour::Full && next.is_none() {
            let w = match (v, plan_focus(i, d, t, last)) {
                (Pour::Half, _) => "Finish",
                (_, Some(_)) => "Start",
                _ => "Done",
            };
            next = Some(NextTask {
                id: t.id.clone(),
                label: format!("{w}: {}", t.name),
            });
            cost = t.cost.clone();
        }
        tasks.push(TaskView {
            id: t.id.clone(),
            name: t.name.clone(),
            detail: t.detail.clone(),
            cost: t.cost.clone(),
            ml: t.ml,
            value: v,
            status: match v {
                Pour::Full => "Poured".into(),
                Pour::Half => "Half".into(),
                Pour::Nothing => format!("{} ml", t.ml),
            },
            is_new: t.is_new,
            focus: plan_focus(i, d, t, last),
        });
    }
    if next.is_none() && !p.skipped.is_empty() && !f.is_full() {
        cost = "Nothing else is open on this day.".into();
    }
    DayView {
        date: d,
        label: d.label(),
        weekday: d.weekday().short_name().into(),
        previous: d.plus(-1),
        next: d.plus(1),
        is_open: d <= i.today,
        note: p.note.clone(),
        reminder: p.reminder.clone(),
        free: p.free.clone(),
        headline: headline(f, &p.headline),
        is_off: is_turned_off(p),
        can_clear: p.exam.is_none() && !p.classes.is_empty(),
        runs_as: p.runs_as,
        exam: p.exam.clone(),
        classes: p.classes.clone(),
        tasks,
        poured: f.poured_halves / 2,
        total: f.total,
        percent: percent_of(f),
        is_full: f.is_full(),
        new_line: new_line(new, p),
        drop_line: if p.dropped.is_empty() || d < i.today {
            None
        } else {
            Some(format!(
                "Off this day to make room: {}",
                p.dropped.join(", ")
            ))
        },
        due: Vec::new(),
        cost,
        next_task: next,
        reward_line,
    }
}

fn reward_line(f: Fill, b: &BottleView) -> String {
    if b.is_open {
        "Enjoy it, you earned this.".into()
    } else if b.name == NO_WISH {
        NO_WISH.into()
    } else if !f.is_full() {
        format!("Fill it for: {}", b.name)
    } else if b.is_timed {
        "Strevo calls time, so it stays a reward".into()
    } else {
        format!("{} unlocked", b.name)
    }
}

fn due_views(i: &Input, d: Day, l: &[DeadlineRow]) -> Vec<DueView> {
    let mut r = Vec::new();
    for x in list_due(i, d) {
        for q in l {
            if q.id == x.id {
                r.push(DueView {
                    tone: match x.days {
                        _ if x.short.is_some() => DueTone::Late,
                        i64::MIN..=-1 => DueTone::Late,
                        0..=1 => DueTone::Near,
                        _ => DueTone::Calm,
                    },
                    id: x.id.clone(),
                    name: x.name.clone(),
                    when: x.when.clone(),
                    left: x.left.clone(),
                    logged: x.logged.clone(),
                    short: x.short.clone(),
                    kind: q.kind.clone(),
                    title: q.name.clone(),
                    due: q.due,
                    minutes: q.minutes_needed,
                });
            }
        }
    }
    r
}

fn streak_line(i: &Input) -> String {
    let n = count_streak(i);
    let s = match n {
        0 => return String::new(),
        1 => "Your streak is 1 day.".into(),
        n => format!("Your streak is {n} days."),
    };
    if has_pour(i, i.today) || has_pour(i, i.today.plus(-1)) {
        return s;
    }
    format!("{s} Yesterday was dry, so pour something today to keep it.")
}

fn is_recent(ends: Moment, now: Moment) -> bool {
    now < ends.plus_minutes(STALE_MINUTES)
}

pub(crate) fn focus_view(s: &Store, i: &Input, now: Moment) -> Result<Option<FocusView>> {
    let Some(f) = s.open_sessions()?.pop() else {
        return Ok(None);
    };
    if !is_recent(f.ends, now) {
        return Ok(None);
    }
    for t in plan_day(i, f.date).tasks {
        if t.id == f.task_id {
            return Ok(Some(FocusView {
                half_at: f.half_at().millis(),
                started: f.started.millis(),
                ends: f.ends.millis(),
                id: f.id,
                date: f.date,
                task: f.task_id,
                done_label: done_label(&t),
                name: t.name,
            }));
        }
    }
    Ok(None)
}

pub(crate) fn timer_view(l: &[RewardClaim], now: Moment) -> Option<TimerView> {
    for c in l.iter().rev() {
        let Some(e) = c.ends else {
            continue;
        };
        if is_recent(e, now) {
            return Some(TimerView {
                tier: c.tier,
                period: c.period.clone(),
                name: c.name.clone(),
                ends: e.millis(),
            });
        }
    }
    None
}

fn review_view(i: &Input, d: Day, l: &[Review]) -> ReviewView {
    let mut why = None;
    for r in l {
        if r.week == d.week_start() {
            why = Some(r.why.clone());
        }
    }
    let mut whys = Vec::new();
    for (name, fix) in WHYS {
        whys.push(WhyView { name, fix });
    }
    ReviewView {
        is_due: d.weekday() == Weekday::Sun && d <= i.today && why.is_none(),
        line: full_days_line(i, d),
        skipped: skipped_line(i, d),
        why,
        whys,
    }
}

pub(crate) fn shown_fill(i: &Input, p: &DayPlan) -> Fill {
    let f = fill_on(i, p.date);
    if f.total > 0 {
        return f;
    }
    let mut n = p.skipped_ml;
    for t in &p.tasks {
        n += t.ml;
    }
    Fill {
        poured_halves: 0,
        total: n,
    }
}

fn headline(f: Fill, usual: &str) -> String {
    if f.is_full() {
        "Full. Tonight is yours.".into()
    } else if f.ratio() >= 0.5 {
        "Past halfway. Finish it.".into()
    } else if f.poured_halves > 0 {
        "Good start. Keep pouring.".into()
    } else {
        usual.into()
    }
}

fn is_turned_off(p: &DayPlan) -> bool {
    p.runs_as.is_none() && p.usual.is_some()
}

fn new_line(n: u32, p: &DayPlan) -> Option<String> {
    if n == 0 {
        return None;
    }
    let mut live = false;
    for c in &p.classes {
        live |= !c.is_off;
    }
    let w = if p.kind.is_some() {
        "you have the day off"
    } else if live {
        "a class got cancelled"
    } else {
        "classes are off"
    };
    Some(format!("{} added because {w}", things(n)))
}

pub(crate) fn things(n: u32) -> String {
    format!("{n} {}", if n == 1 { "thing" } else { "things" })
}

fn week_view(i: &Input, l: &Plans, d: Day) -> Vec<WeekDay> {
    let mut r = Vec::new();
    for k in 0..7 {
        let x = d.week_start().plus(k);
        let p = &l[&x];
        r.push(WeekDay {
            date: x,
            name: x.weekday().short_name().into(),
            short: x.short_label(),
            is_picked: x == d,
            note: p.note.clone(),
            is_off: is_turned_off(p),
            can_clear: p.exam.is_none() && !p.classes.is_empty(),
            exam: p.exam.clone(),
            classes: p.classes.clone(),
            percent: percent_of(fill_on(i, x)),
        });
    }
    r
}

fn month_views(i: &Input, l: &Plans, d: Day, m: (Day, Day), lab: &str) -> Vec<MonthView> {
    let mut r = Vec::new();
    let mut a = m.0;
    while a <= m.1 {
        let mut v = MonthView {
            name: a.month_name(),
            pad: a.weekday().index(),
            days: Vec::new(),
        };
        let e = a.next_month();
        while a < e {
            v.days.push(month_day(i, &l[&a], d, lab));
            a = a.plus(1);
        }
        r.push(v);
    }
    r
}

fn month_day(i: &Input, p: &DayPlan, picked: Day, lab: &str) -> MonthDay {
    let (kind, tag) = match (&p.exam, p.runs_as, &p.lab) {
        (Some(x), _, _) if x.has_paper => (MonthKind::Paper, x.slot.clone()),
        (_, Some(w), l) => {
            let k = if l.is_some() {
                MonthKind::Lab
            } else {
                MonthKind::Classes
            };
            let t = match (w == p.date.weekday(), l) {
                (false, _) => w.short_name().to_string(),
                (true, Some(_)) => lab.strip_prefix("Lab ").unwrap_or(lab).to_string(),
                (true, None) => String::new(),
            };
            (k, t)
        }
        _ => (MonthKind::Free, String::new()),
    };
    MonthDay {
        date: p.date,
        label: p.date.label(),
        number: p.date.number(),
        tag,
        kind,
        is_picked: p.date == picked,
        is_changed: i.overrides.contains_key(&p.date),
    }
}

fn year_view(i: &Input, p: Option<&Profile>, l: &Plans, y: i32, d: Day) -> YearView {
    let (a, b) = year_bounds(y);
    let mut v = YearView {
        title: year_title(y, d, a, b),
        pad: a.weekday().index(),
        months: Vec::new(),
        days: Vec::new(),
    };
    let mut x = a;
    while x <= b {
        if x.number() == 1 {
            v.months.push(YearMonth {
                name: x.month_name().chars().take(3).collect(),
                column: (v.pad + v.days.len()).div_ceil(7),
            });
        }
        v.days.push(YearDay {
            label: x.label(),
            percent: percent_of(fill_on(i, x)),
            mark: mark_on(p, &l[&x]),
            is_picked: x == d,
        });
        x = x.plus(1);
    }
    v
}

fn year_title(y: i32, d: Day, a: Day, b: Day) -> String {
    match a.days_since(d) {
        1 => format!("{y} starts tomorrow"),
        n if n > 1 => format!("{y} starts in {n} days"),
        n => format!("{y}, day {} of {}", 1 - n, b.days_since(a) + 1),
    }
}

fn mark_on(p: Option<&Profile>, x: &DayPlan) -> Mark {
    if let Some(p) = p {
        if p.marks.contains(&x.date) {
            return Mark::Deadline;
        }
    }
    match &x.exam {
        Some(e) if e.has_paper => Mark::Paper,
        _ => Mark::None,
    }
}

fn goal_views(p: Option<&Profile>, i: &Input, l: &Plans, d: Day, own: &[GoalRow]) -> Vec<GoalView> {
    let mut r = Vec::new();
    for g in p.map(profile_goals).unwrap_or_default() {
        let v = match g.track.as_deref() {
            Some("exams") => {
                if let Some(p) = p {
                    r.extend(exam_goal(p, l, d));
                }
                continue;
            }
            Some(t) => match (p, t.strip_prefix("habit:")) {
                (Some(p), Some(h)) => habit_goal(p, i, h, d),
                _ => None,
            },
            None => None,
        };
        r.push(GoalView {
            name: g.name.clone(),
            value: v.or(g.value.clone()).unwrap_or_default(),
        });
    }
    for g in own {
        r.push(GoalView {
            name: g.name.clone(),
            value: g.value.clone().unwrap_or("In progress".into()),
        });
    }
    r
}

fn profile_goals(p: &Profile) -> &[crate::profile::Goal] {
    &p.goals
}

fn habit_goal(p: &Profile, i: &Input, id: &str, d: Day) -> Option<String> {
    for h in &p.habits {
        let Habit::Series {
            id: k,
            groups,
            per_group,
            done_at_import,
            done_as_of,
            due,
            ..
        } = h
        else {
            continue;
        };
        if k == id {
            let n = groups * per_group;
            let x = i.parts_done_before(id, (*done_at_import, *done_as_of), (n, *due), d)
                + i.parts_logged(d, id);
            return Some(format!("{} of {n}", x.min(n)));
        }
    }
    None
}

fn exam_goal(p: &Profile, l: &Plans, d: Day) -> Option<GoalView> {
    for x in &p.exams {
        let mut first = None;
        let mut last = None;
        for q in &x.papers {
            let real = match l.get(&q.date).and_then(exam_of) {
                Some(e) => e.has_paper,
                None => q.has_paper,
            };
            if real {
                first = first.or(Some(q.date));
                last = Some(q.date);
            }
        }
        let (Some(a), Some(b)) = (first, last) else {
            continue;
        };
        if b < d {
            continue;
        }
        let n = a.days_since(d);
        return Some(GoalView {
            name: format!("{}, {}", x.name, a.short_label()),
            value: match n {
                1 => "1 day".into(),
                n if n > 1 => format!("{n} days"),
                _ => "On now".into(),
            },
        });
    }
    None
}

fn exam_of(p: &DayPlan) -> Option<&ExamSlot> {
    p.exam.as_ref()
}

fn workout_view(
    i: &Input,
    p: Option<&Profile>,
    l: &Plans,
    d: Day,
    is_locked: bool,
) -> Option<WorkoutView> {
    let w = p.and_then(profile_workout);
    let own = i.own_week();
    if w.is_none() && !own.is_some_and(has_own_workouts) {
        return None;
    }
    let mut r = Vec::new();
    for k in 0..7 {
        let x = d.week_start().plus(k);
        let changed = i.workouts.get(&x.weekday());
        let (n, t) = match (changed, w, own) {
            (Some((n, t)), _, _) => (n.clone(), t.clone()),
            (None, Some(w), _) => {
                let s = &w.week[k as usize];
                (s.name.clone(), s.detail.clone())
            }
            (None, None, Some(o)) => {
                let (n, t) = o.session_on(x.weekday());
                (n.into(), t.into())
            }
            (None, None, None) => return None,
        };
        let mut task = None;
        for t in &l[&x].tasks {
            if t.id == "wrk" {
                task = Some(t);
            }
        }
        let shown = match task {
            Some(t) => (t.name.clone(), t.detail.clone()),
            None => (n.clone(), t.clone()),
        };
        r.push(SessionView {
            date: x,
            weekday: x.weekday(),
            short: x.weekday().short_name().into(),
            name: shown.0,
            detail: shown.1,
            plan_name: n,
            plan_detail: t,
            value: value_of(i, x, "wrk"),
            is_rest: task.is_none(),
            is_open: x <= i.today,
            is_picked: x == d,
        });
    }
    Some(WorkoutView {
        title: match w {
            Some(w) if !w.title.is_empty() => w.title.clone(),
            Some(_) => "Your week of workouts".into(),
            None => "Your training week".into(),
        },
        is_locked,
        lock_note: w.map(lock_note).unwrap_or_default(),
        avoid: w.map(kept_off).unwrap_or_default(),
        sessions: r,
        target: target_view(w.and_then(workout_target), d),
    })
}

fn profile_workout(p: &Profile) -> Option<&Workout> {
    p.workout.as_ref()
}

fn lock_note(w: &Workout) -> String {
    w.lock_note.clone()
}

fn kept_off(w: &Workout) -> Vec<String> {
    w.after_unlock_avoid.clone()
}

fn workout_target(w: &Workout) -> Option<&Target> {
    w.target.as_ref()
}

fn target_view(t: Option<&Target>, d: Day) -> Option<TargetView> {
    let t = t?;
    let n = t.by.days_since(d).max(0);
    let s = if n == 1 { "day" } else { "days" };
    Some(TargetView {
        title: format!(
            "{} to {} {} by {}",
            t.from,
            t.to,
            t.unit,
            t.by.short_label()
        ),
        from: format!("{} {}, start", t.from, t.unit),
        to: format!("{} {}", t.to, t.unit),
        left: format!("{n} {s} left"),
    })
}

fn tier_key(t: Tier) -> &'static str {
    match t {
        Tier::Day => "day",
        Tier::DayHome => "day_home",
        Tier::Week => "week",
        Tier::Month => "month",
    }
}

fn reward_names(l: &[Wish], p: &[WishPick], d: Day) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    for t in [Tier::Day, Tier::DayHome, Tier::Week, Tier::Month] {
        if let Some(w) = named_reward(l, p, t, d) {
            m.insert(tier_key(t).to_string(), w.name.clone());
        }
    }
    m
}

fn shelf_view(
    i: &Input,
    d: Day,
    f: Fill,
    l: (&[Wish], &[WishPick]),
    c: &[RewardClaim],
    day: Tier,
) -> Vec<BottleView> {
    let w = full_days_in_week(i, d);
    let n = full_days_in_month(i, d);
    let when = match (has_places(l.0), day) {
        (false, _) => "After a full day",
        (true, Tier::DayHome) => "After a full day, at home",
        (true, _) => "After a full day, away from home",
    };
    let mut r = Vec::new();
    for (t, key, when, percent, full) in [
        (day, Tier::Day, when.into(), percent_of(f), f.is_full()),
        (
            Tier::Week,
            Tier::Week,
            format!("{w} of {WEEK_GOAL} full days this week"),
            (w * 100 / WEEK_GOAL).min(100),
            w >= WEEK_GOAL,
        ),
        (
            Tier::Month,
            Tier::Month,
            format!("{n} of {MONTH_GOAL} full days this month"),
            (n * 100 / MONTH_GOAL).min(100),
            n >= MONTH_GOAL,
        ),
    ] {
        let x = find_wish(l.0, l.1, t, d);
        let c = find_claim(c, t, d);
        r.push(BottleView {
            tier: key,
            name: match (c, x) {
                (Some(c), _) => c.name.clone(),
                (None, Some(w)) => w.name.clone(),
                (None, None) => NO_WISH.into(),
            },
            when,
            percent,
            is_full: full,
            is_open: c.is_some(),
            is_timed: x.is_some_and(has_timer),
            ends: c.and_then(claim_end),
        });
    }
    r
}

fn has_timer(w: &Wish) -> bool {
    w.timer_minutes.is_some()
}

fn claim_end(c: &RewardClaim) -> Option<i64> {
    Some(c.ends?.millis())
}

fn newest_first(mut l: Vec<Idea>) -> Vec<Idea> {
    l.reverse();
    l
}

fn ideas_line(p: Option<&Profile>) -> String {
    match p.and_then(ideas_until) {
        Some(d) => format!(
            "They're safe here until {}. You can bring one back early, but only by swapping out something active.",
            d.long_label()
        ),
        None => "They're safe here, so they do not eat the current plan.".into(),
    }
}

fn ideas_until(p: &Profile) -> Option<Day> {
    p.ideas_until
}

fn added_items(s: &Store, i: &Input) -> Result<Vec<AddedItem>> {
    let mut r = Vec::new();
    for k in list_known(i) {
        if let (KnownKind::OneDay, TaskState::On, Some(d)) = (k.kind, k.state, k.starts) {
            r.push(AddedItem {
                id: k.task.key,
                kind: AddedKind::Task,
                name: k.task.name,
                detail: format!("Task, {}, {} ml", d.label(), k.task.ml),
            });
        }
    }
    for g in s.all::<GoalRow>()? {
        r.push(AddedItem {
            id: g.id,
            kind: AddedKind::Goal,
            name: g.name,
            detail: "Goal".into(),
        });
    }
    Ok(r)
}
