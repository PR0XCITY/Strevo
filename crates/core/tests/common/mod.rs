#![allow(dead_code)]

use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::PathBuf;
use strevo_core::planner::{Deadline, Input, Task, Verdict};
use strevo_core::store::{Store, SETUP_DONE};
use strevo_core::{Day, Moment};

pub const TODAY: &str = "2030-09-03";
pub const NOW: Moment = Moment::from_millis(1_900_000_000_000);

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

pub fn same_fixture(name: &str, v: &impl serde::Serialize) {
    let p = root().join("tests/fixtures").join(name);
    let t = serde_json::to_string_pretty(v).unwrap() + "\n";
    if std::env::var_os("STREVO_WRITE_FIXTURE").is_some() {
        std::fs::write(&p, &t).unwrap();
    }
    assert!(
        std::fs::read_to_string(&p).unwrap() == t,
        "run with STREVO_WRITE_FIXTURE=1"
    );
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

pub fn sample_file() -> Vec<u8> {
    std::fs::read(root().join("tests/fixtures/profile.json")).unwrap()
}

pub fn sample_store() -> Store {
    let mut s = Store::open_in_memory().unwrap();
    s.import_profile(&sample_file(), &BTreeMap::new(), day(TODAY))
        .unwrap();
    s.set_flag(SETUP_DONE, true, false).unwrap();
    s
}
