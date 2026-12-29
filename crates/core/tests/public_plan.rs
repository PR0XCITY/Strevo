mod common;

use common::{root, same_tasks, same_verdict, Row, VerdictRow};
use serde::Deserialize;
use strevo_core::planner::{plan_day, DayKind, Input, Override, Setup, WeekSetup};
use strevo_core::Day;

#[derive(Deserialize)]
struct Fixture {
    days: Vec<DayRow>,
    verdicts: Vec<VerdictRow>,
}

#[derive(Deserialize)]
struct DayRow {
    kind: String,
    date: Day,
    note: String,
    free: String,
    headline: String,
    tasks: Vec<Row>,
}

fn public_input(today: Day) -> Input {
    let mut w = WeekSetup::default();
    for h in ["Study", "Work out", "Read", "Side project"] {
        w.habits.push(h.into());
    }
    Input::new(today, Setup::Week(w))
}

fn read_fixture() -> Fixture {
    let s = std::fs::read_to_string(root().join("tests/fixtures/plan.json")).unwrap();
    serde_json::from_str(&s).unwrap()
}

#[test]
fn public_days_match() {
    let f = read_fixture();
    assert_eq!(f.days.len(), 21);
    for r in f.days {
        let mut i = public_input(r.date);
        let k = match r.kind.as_str() {
            "Busy" => DayKind::Busy,
            "Free" => DayKind::Free,
            _ => DayKind::Light,
        };
        i.overrides.insert(r.date, Override::Kind(k));
        let p = plan_day(&i, r.date);
        let at = format!("{} {}", r.kind, r.date);
        assert_eq!(
            (&p.note, &p.free, &p.headline),
            (&r.note, &r.free, &r.headline),
            "{at}"
        );
        same_tasks(&at, &p.tasks, &r.tasks);
    }
}

#[test]
fn public_verdicts_match() {
    let f = read_fixture();
    assert_eq!(f.verdicts.len(), 6);
    for r in f.verdicts {
        same_verdict(&public_input(r.today), &r);
    }
}
