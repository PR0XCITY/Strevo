#![allow(dead_code)]

use serde::Deserialize;
use std::path::PathBuf;
use strevo_core::planner::{Deadline, Input, Task, Verdict};
use strevo_core::Day;

#[derive(Deserialize)]
pub struct Row(pub String, pub String, pub u32, pub u32, pub u8);

#[derive(Deserialize)]
pub struct VerdictText {
    pub result: String,
    pub detail: String,
}

#[derive(Deserialize)]
pub struct VerdictRow {
    pub today: Day,
    pub due: Day,
    pub hours: u32,
    pub verdict: VerdictText,
}

pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn day(s: &str) -> Day {
    Day::try_from(s.to_string()).unwrap()
}

pub fn deadline(id: &str, start: Day, due: Day, hours: u32) -> Deadline {
    Deadline {
        id: id.into(),
        name: format!("Deadline {id}"),
        start,
        due,
        minutes_needed: hours * 60,
        is_closed: false,
    }
}

pub fn same_tasks(at: &str, got: &[Task], want: &[Row]) {
    assert_eq!(got.len(), want.len(), "{at}: task count, got {got:?}");
    for (g, w) in got.iter().zip(want) {
        assert_eq!(
            (&g.id, &g.name, g.ml, g.minutes, u8::from(g.is_new)),
            (&w.0, &w.1, w.2, w.3, w.4),
            "{at}"
        );
    }
}

pub fn same_verdict(i: &Input, r: &VerdictRow) {
    let q = deadline("new", r.today, r.due, r.hours);
    let v: Verdict = strevo_core::planner::judge_deadline(i, &q);
    let at = format!("{} to {}, {} h", r.today, r.due, r.hours);
    assert_eq!(v.fit.title(), r.verdict.result, "{at}");
    assert_eq!(v.detail, r.verdict.detail, "{at}");
}
