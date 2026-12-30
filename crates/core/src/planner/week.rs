use super::change::Known;
use super::input::{WeekSetup, WORKOUT_CHOICES};
use super::{custom_task, CustomTask, DayKind, DayPlan, Input, Override, Task, When};
use crate::{Clock, Day, Weekday};

const BEDTIME: i64 = 22 * 60 + 30;
const FREE_DAY_MINUTES: i64 = 570;
const LIGHT_DAY_MINUTES: i64 = 60;
const BUSY_REST: i64 = 90;
const HABIT_ORDER: u8 = 3;
pub const LEVELLED: &str = "Coding practice";
pub const WORKOUT: &str = "Work out";
pub const RESERVED: [&str; 7] = ["wrk", "deep", "late", "ppr", "rev", "lab", "fat"];
pub const FREE_TIMES: [Clock; 5] = [
    Clock::from_minutes(13 * 60),
    Clock::from_minutes(15 * 60),
    Clock::from_minutes(17 * 60),
    Clock::from_minutes(19 * 60),
    Clock::from_minutes(21 * 60),
];

struct Habit {
    name: &'static str,
    title: &'static str,
    detail: &'static str,
    ml: u32,
    minutes: u32,
    drop_rank: u8,
    cost: &'static str,
}

const HABITS: [Habit; 9] = [
    Habit {
        name: "Study",
        title: "Study, 1 hour",
        detail: "One topic, phone in another room",
        ml: 30,
        minutes: 60,
        drop_rank: 0,
        cost: "It piles up and turns into a night of cramming.",
    },
    Habit {
        name: LEVELLED,
        title: "One coding problem",
        detail: "Any difficulty counts",
        ml: 30,
        minutes: 45,
        drop_rank: 0,
        cost: "2 tomorrow. Interviews reward the boring daily habit.",
    },
    Habit {
        name: "Read",
        title: "Read 10 pages",
        detail: "Any book counts",
        ml: 10,
        minutes: 20,
        drop_rank: 4,
        cost: "Ten pages a day is a book or so a month. Zero is zero.",
    },
    Habit {
        name: "Job hunt",
        title: "One job application",
        detail: "Tailored, not copy paste",
        ml: 20,
        minutes: 30,
        drop_rank: 0,
        cost: "No application, no call.",
    },
    Habit {
        name: "Side project",
        title: "Side project, 30 minutes",
        detail: "Smallest next step only",
        ml: 20,
        minutes: 30,
        drop_rank: 3,
        cost: "It stays an idea for one more day.",
    },
    Habit {
        name: "Learn a language",
        title: "Language, 15 minutes",
        detail: "Say it out loud",
        ml: 10,
        minutes: 15,
        drop_rank: 0,
        cost: "Languages fade faster than they grow.",
    },
    Habit {
        name: "Meditate",
        title: "Breathe, 10 minutes",
        detail: "Sit, no phone",
        ml: 10,
        minutes: 10,
        drop_rank: 0,
        cost: "You carry today into tomorrow.",
    },
    Habit {
        name: "Write",
        title: "Journal, one page",
        detail: "Messy is fine",
        ml: 10,
        minutes: 15,
        drop_rank: 4,
        cost: "You will not remember today in a month.",
    },
    Habit {
        name: "Tidy up",
        title: "Tidy one thing",
        detail: "A desk, a drawer, a bag",
        ml: 10,
        minutes: 10,
        drop_rank: 3,
        cost: "Small mess becomes a weekend.",
    },
];

pub fn plan(i: &Input, w: &WeekSetup, d: Day) -> DayPlan {
    let usual = usual_kind(w, d);
    let k = match i.overrides.get(&d) {
        Some(Override::Kind(k)) => *k,
        _ => usual,
    };
    let mut t = match k {
        DayKind::Light => light_tasks(i, w, d),
        _ => chosen_tasks(i, w, d),
    };
    if k == DayKind::Free {
        t.extend(free_day_extras(i, w, d, usual == DayKind::Busy));
    }
    for c in &i.customs {
        if is_custom_on(c, d, k) {
            t.push(custom_task(c, HABIT_ORDER));
        }
    }
    let (f, h, m) = match k {
        DayKind::Busy => (
            format!("Free from {}", w.free_from),
            "Busy day. Small pours.",
            LIGHT_DAY_MINUTES.max(BEDTIME - w.free_from.minutes() - BUSY_REST),
        ),
        DayKind::Free => (
            "Free all day".into(),
            "Free day. Fill it up.",
            FREE_DAY_MINUTES,
        ),
        DayKind::Light => (
            "Light day".into(),
            "Hard day. Tiny is enough.",
            LIGHT_DAY_MINUTES,
        ),
    };
    DayPlan {
        date: d,
        free: f,
        kind: Some(k),
        busy_until: (k == DayKind::Busy).then_some(w.free_from),
        headline: h.into(),
        tasks: t,
        capacity: m,
        ..DayPlan::default()
    }
}

pub fn usual_kind(w: &WeekSetup, d: Day) -> DayKind {
    if w.busy.contains(&d.weekday()) {
        DayKind::Busy
    } else {
        DayKind::Free
    }
}

fn known_habit(s: &str) -> Option<&'static Habit> {
    for h in &HABITS {
        if h.name == s {
            return Some(h);
        }
    }
    None
}

fn active_habits<'a>(i: &Input, w: &'a WeekSetup, d: Day) -> Vec<&'a str> {
    let mut r = Vec::new();
    for h in &w.habits {
        if !i.is_resting(d, h, h, h) {
            r.push(h.as_str());
        }
    }
    r
}

pub fn light_tasks(i: &Input, w: &WeekSetup, d: Day) -> Vec<Task> {
    let mut r = Vec::new();
    for h in active_habits(i, w, d) {
        if h == WORKOUT || r.len() == 2 {
            continue;
        }
        r.push(light_task(h));
    }
    r.push(Task {
        id: "wrk".into(),
        key: "wrk".into(),
        name: "Walk, 10 minutes".into(),
        detail: "Only if you feel up to it".into(),
        ml: 10,
        minutes: 10,
        order: 5,
        cost: "Fresh air helps on days like this.".into(),
        ..Task::default()
    });
    r
}

fn light_task(h: &str) -> Task {
    Task {
        key: format!("{h}:light"),
        name: format!("{h}, 10 minutes"),
        detail: "Tiny version, still counts".into(),
        ml: 10,
        minutes: 10,
        cost: "Ten minutes keeps the habit alive on a hard day.".into(),
        ..habit_task(h)
    }
}

pub fn chosen_tasks(i: &Input, w: &WeekSetup, d: Day) -> Vec<Task> {
    let mut r = Vec::new();
    for h in active_habits(i, w, d) {
        if h == WORKOUT {
            r.extend(workout_task(i, w, d));
        } else {
            r.push(habit_task(h));
        }
    }
    r
}

fn habit_task(s: &str) -> Task {
    let Some(h) = known_habit(s) else {
        return Task {
            id: s.into(),
            key: s.into(),
            name: s.into(),
            detail: "Added by you".into(),
            ml: 20,
            minutes: 30,
            order: HABIT_ORDER,
            cost: "You said this one matters.".into(),
            ..Task::default()
        };
    };
    Task {
        id: h.name.into(),
        key: h.name.into(),
        name: h.title.into(),
        detail: h.detail.into(),
        ml: h.ml,
        minutes: h.minutes,
        order: HABIT_ORDER,
        drop_rank: h.drop_rank,
        cost: h.cost.into(),
        has_levels: h.name == LEVELLED,
        ..Task::default()
    }
}

impl WeekSetup {
    pub fn session_on(&self, d: Weekday) -> (&'static str, &'static str) {
        let n = self.sessions[d.index()] as usize;
        let k = if self.gentle && n != 0 { 1 } else { n };
        *WORKOUT_CHOICES.get(k).unwrap_or(&WORKOUT_CHOICES[0])
    }
}

fn workout_task(i: &Input, w: &WeekSetup, d: Day) -> Option<Task> {
    let (mut a, mut b) = w.session_on(d.weekday());
    if let Some((x, y)) = i.workouts.get(&d.weekday()) {
        (a, b) = (x, y);
    }
    if a == "Rest" {
        return None;
    }
    Some(Task {
        id: "wrk".into(),
        key: "wrk".into(),
        name: a.into(),
        detail: b.into(),
        ml: 20,
        minutes: 30,
        order: 5,
        cost: "One missed session is fine. A missed week is not.".into(),
        ..Task::default()
    })
}

pub fn free_day_extras(i: &Input, w: &WeekSetup, d: Day, freed: bool) -> Vec<Task> {
    let mut r = Vec::new();
    for h in active_habits(i, w, d) {
        if h == WORKOUT {
            continue;
        }
        r.push(long_session_task(&h.to_lowercase(), freed));
        break;
    }
    r.push(put_off_task(freed));
    r
}

fn long_session_task(habit: &str, freed: bool) -> Task {
    Task {
        id: "deep".into(),
        key: "deep".into(),
        name: format!("A longer session: {habit}"),
        head: "A longer session:".into(),
        tail: habit.into(),
        detail: "2 hours, no rush".into(),
        ml: 30,
        minutes: 120,
        order: 6,
        drop_rank: 2,
        cost: "Free days are where the big jumps happen.".into(),
        is_new: freed,
        ..Task::default()
    }
}

fn put_off_task(freed: bool) -> Task {
    Task {
        id: "late".into(),
        key: "late".into(),
        name: "One thing you keep putting off".into(),
        detail: "You know which one".into(),
        ml: 20,
        minutes: 45,
        order: 7,
        drop_rank: 1,
        cost: "It gets heavier every week you carry it.".into(),
        is_new: freed,
        ..Task::default()
    }
}

pub fn known_tasks(w: &WeekSetup) -> Vec<Known> {
    let mut r = Vec::new();
    let mut e = vec![
        Known::extra(long_session_task("your first habit", false)),
        Known::extra(put_off_task(false)),
    ];
    for h in &w.habits {
        if h != WORKOUT {
            r.push(Known::habit(habit_task(h)));
            e.push(Known::extra(light_task(h)));
        }
    }
    r.append(&mut e);
    r
}

fn is_custom_on(c: &CustomTask, d: Day, k: DayKind) -> bool {
    match c.when {
        When::JustThisDay => c.date == Some(d),
        When::EveryDay => k != DayKind::Light,
        When::WorkDays => k == DayKind::Busy,
        When::FreeDays => k == DayKind::Free,
    }
}
