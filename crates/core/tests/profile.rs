mod common;

use common::root;
use serde_json::{json, Value};
use strevo_core::profile::{read_profile, MAX_BYTES};

fn sample() -> Value {
    let b = std::fs::read(root().join("tests/fixtures/profile.json")).unwrap();
    serde_json::from_slice(&b).unwrap()
}

fn problem_after(at: &str, x: Value) -> String {
    let mut v = sample();
    *v.pointer_mut(at).unwrap() = x;
    read_profile(v.to_string().as_bytes())
        .unwrap_err()
        .to_string()
}

#[test]
fn sample_profile_is_valid() {
    assert!(read_profile(sample().to_string().as_bytes()).is_ok());
}

#[test]
fn first_problem_is_named() {
    let l = [
        ("/schema", json!(2), "schema 1"),
        (
            "/semester/firstClassDay",
            json!("2030-02-30"),
            "semester.firstClassDay",
        ),
        (
            "/semester/lastClassDay",
            json!("2030-01-01"),
            "last class day",
        ),
        ("/timetable/mon/0/end", json!("08:00"), "ends before"),
        (
            "/timetable/mon/0/start",
            json!("9:00"),
            "timetable.mon[0].start",
        ),
        ("/timetable/mon/1/start", json!("09:30"), "overlaps"),
        ("/habits/1/id", json!("course"), "used twice"),
        ("/habits/4/from", json!("2030-12-01"), "same dates"),
        ("/habits/0/doneAtImport", json!(99), "more parts"),
        ("/habits/0/ml", json!(0), "ml"),
        ("/exams/0/papers/2/date", json!("2030-10-15"), "two papers"),
        ("/exams/0/papers/1/course", json!(null), "no course"),
        ("/calendar/runsAs/0/day", json!("sun"), "Monday to Friday"),
        ("/workout/title", json!("x".repeat(501)), "workout.title"),
        ("/settings/dayEndsAt", json!("04:00"), "03:00"),
        ("/settings/nudgeMinutes", json!(7), "nudge"),
        (
            "/rewards/day",
            json!({"name": "x", "extra": 1}),
            "rewards.day",
        ),
    ];
    for (at, x, want) in l {
        let m = problem_after(at, x);
        assert!(m.contains(want), "{at}: {m}");
    }
}

#[test]
fn hostile_files_are_refused() {
    assert!(read_profile(&vec![b' '; MAX_BYTES]).is_err());
    assert!(read_profile(b"not json").is_err());
    assert!(read_profile("[".repeat(100_000).as_bytes()).is_err());
    assert!(read_profile(&[0xff, 0xfe]).is_err());
}
