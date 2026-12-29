mod common;

use common::{deadline, root, same_tasks, same_verdict, Row, VerdictRow};
use serde::Deserialize;
use std::time::Instant;
use strevo_core::planner::{
    plan_day, plan_days, Cancel, DayPlan, HabitState, Input, Override, Setup,
};
use strevo_core::profile::{read_profile, Habit, Profile};
use strevo_core::{Day, Weekday};

#[derive(Deserialize)]
struct Golden {
    days: Vec<DayRow>,
    overrides: Vec<ChangedDay>,
    verdicts: Vec<DeadlineCase>,
}

#[derive(Deserialize)]
struct DayRow {
    date: Day,
    note: String,
    free: String,
    headline: String,
    tasks: Vec<Row>,
}

#[derive(Deserialize)]
struct ChangedDay {
    case: String,
    #[serde(flatten)]
    row: DayRow,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum DeadlineCase {
    Verdict(VerdictRow),
    Plan {
        deadlines: Vec<GivenDeadline>,
        today: Day,
        plan: Vec<PlannedDay>,
    },
}

#[derive(Deserialize)]
struct GivenDeadline {
    name: String,
    due: Day,
    hours: u32,
    from: Day,
}

#[derive(Deserialize)]
struct PlannedDay {
    date: Day,
    tasks: Vec<(String, String, u32, u32)>,
}

fn read_personal() -> Option<(Profile, Golden)> {
    let d = root().join("personal");
    let (Ok(p), Ok(g)) = (
        std::fs::read(d.join("seed.json")),
        std::fs::read_to_string(d.join("golden.json")),
    ) else {
        println!("skipped, no personal data here");
        return None;
    };
    Some((read_profile(&p).unwrap(), serde_json::from_str(&g).unwrap()))
}

fn input_on(p: &Profile, today: Day) -> Input {
    let mut i = Input::new(today, Setup::Timetable(Box::new(p.clone())));
    for h in &p.habits {
        if let Habit::Series {
            id,
            groups,
            per_group,
            done_at_import,
            done_as_of,
            ..
        } = h
        {
            let n = done_at_import + (today.days_since(*done_as_of) - 1).max(0) as u32;
            let s = HabitState {
                done_count: n.min(groups * per_group),
                as_of: Some(today.plus(-1)),
                paused: false,
            };
            i.habits.insert(id.clone(), s);
        }
    }
    i
}

fn same_day(at: &str, p: &DayPlan, r: &DayRow) {
    assert_eq!(
        (&p.note, &p.free, &p.headline),
        (&r.note, &r.free, &r.headline),
        "{at}"
    );
    same_tasks(at, &p.tasks, &r.tasks);
}

fn apply_case(i: &mut Input, p: &Profile, c: &ChangedDay) {
    let d = c.row.date;
    if c.case.ends_with("is a holiday") {
        i.overrides.insert(d, Override::Off);
        return;
    }
    for w in Weekday::ALL {
        if c.case.ends_with(&format!("runs as {}", w.long_name())) {
            i.overrides.insert(d, Override::RunsAs(w));
            return;
        }
    }
    for x in &p.timetable[&d.weekday()] {
        if c.case.ends_with(&format!("{} cancelled", x.course)) {
            i.cancels.push(Cancel {
                date: d,
                start: x.start,
                course: x.course.clone(),
            });
            return;
        }
    }
    panic!("unknown case {}", c.case);
}

#[test]
fn golden_days_match() {
    let Some((p, g)) = read_personal() else {
        return;
    };
    assert_eq!(g.days.len(), 365);
    let i = input_on(&p, g.days[0].date);
    let l = plan_days(&i, g.days[0].date, g.days[364].date);
    for (x, r) in l.iter().zip(&g.days) {
        assert_eq!(x.date, r.date);
        same_day(&r.date.to_string(), x, r);
    }
    println!("{} golden days match", g.days.len());
}

#[test]
fn golden_changed_days_match() {
    let Some((p, g)) = read_personal() else {
        return;
    };
    assert_eq!(g.overrides.len(), 5);
    for c in &g.overrides {
        let mut i = input_on(&p, g.days[0].date);
        apply_case(&mut i, &p, c);
        same_day(&c.case, &plan_day(&i, c.row.date), &c.row);
    }
    println!("{} golden changed days match", g.overrides.len());
}

#[test]
fn golden_deadlines_match() {
    let Some((p, g)) = read_personal() else {
        return;
    };
    assert_eq!(g.verdicts.len(), 19);
    for c in &g.verdicts {
        match c {
            DeadlineCase::Verdict(r) => same_verdict(&input_on(&p, r.today), r),
            DeadlineCase::Plan {
                deadlines,
                today,
                plan,
            } => {
                let mut i = input_on(&p, *today);
                for q in deadlines {
                    let id = q.name.rsplit(' ').next().unwrap();
                    i.deadlines.push(deadline(id, q.from, q.due, q.hours));
                }
                for r in plan {
                    let mut l = Vec::new();
                    for t in plan_day(&i, r.date).tasks {
                        l.push((t.id, t.name, t.ml, t.minutes));
                    }
                    assert_eq!(l, r.tasks, "{}", r.date);
                }
            }
        }
    }
    println!("{} golden deadline cases match", g.verdicts.len());
}

#[test]
fn golden_year_is_fast() {
    let Some((p, g)) = read_personal() else {
        return;
    };
    let mut i = input_on(&p, g.days[0].date);
    i.deadlines
        .push(deadline("a", g.days[0].date, g.days[90].date, 60));
    let t = Instant::now();
    let l = plan_days(&i, g.days[0].date, g.days[364].date);
    let e = t.elapsed();
    assert_eq!(l.len(), 365);
    println!("a year took {e:?}");
    assert!(e.as_millis() < 100, "{e:?}");
}
