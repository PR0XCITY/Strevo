use super::*;
use std::collections::BTreeMap;
use std::path::Path;
use strevo_core::planner::Log;
use strevo_core::store::*;
use strevo_core::today;

struct Desk {
    _dir: tempfile::TempDir,
    data: PathBuf,
}

impl Desk {
    fn new(on: bool) -> Desk {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("strevo.db");
        let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/profile.json");
        let mut s = Store::open(&data).unwrap();
        s.import_profile(&std::fs::read(p).unwrap(), &BTreeMap::new(), today())
            .unwrap();
        s.set_claude(on).unwrap();
        Desk { _dir: dir, data }
    }

    fn store(&self) -> Store {
        Store::open(&self.data).unwrap()
    }

    fn send(&self, m: &str, p: Value) -> Value {
        let q = json!({ "jsonrpc": "2.0", "id": 7, "method": m, "params": p });
        let a = Server::new(self.data.clone())
            .answer(q.to_string().as_bytes())
            .unwrap();
        assert_eq!(a["id"], 7);
        a
    }

    fn call(&self, n: &str, a: Value) -> (String, bool) {
        let r = &self.send("tools/call", json!({ "name": n, "arguments": a }))["result"];
        (
            r["content"][0]["text"].as_str().unwrap().into(),
            r["isError"].as_bool().unwrap(),
        )
    }

    fn mark(&self) -> String {
        self.store().export(today()).unwrap()
    }
}

fn meta(v: &str) -> Value {
    json!({ "_meta": { VERSION_KEY: v, ABILITIES_KEY: {} } })
}

fn names() -> Vec<String> {
    let mut r = Vec::new();
    for t in list_tools().as_array().unwrap() {
        r.push(t["name"].as_str().unwrap().to_string());
    }
    r
}

#[test]
fn both_ways_of_greeting_work() {
    let d = Desk::new(true);
    let a = d.send(
        "initialize",
        json!({ "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "c", "version": "1" } }),
    );
    assert_eq!(a["result"]["protocolVersion"], "2025-06-18");
    let a = d.send("initialize", json!({ "protocolVersion": "1999-01-01" }));
    assert_eq!(a["result"]["protocolVersion"], "2025-11-25");
    assert_eq!(d.send("ping", Value::Null)["error"], Value::Null);

    let a = d.send("server/discover", meta(NEWEST));
    assert_eq!(a["result"]["supportedVersions"][0], NEWEST);
    assert_eq!(
        d.send("tools/list", meta("2031-01-01"))["error"]["code"],
        WRONG_VERSION
    );
    assert_eq!(
        d.send("tools/list", json!({ "_meta": { VERSION_KEY: NEWEST } }))["error"]["code"],
        WRONG_PARAMS
    );
    let l = d.send("tools/list", meta(NEWEST));
    assert_eq!(l["result"]["tools"].as_array().unwrap().len(), 6);
}

#[test]
fn off_means_off_for_every_tool() {
    let d = Desk::new(false);
    let before = d.mark();
    for n in names() {
        assert_eq!(d.call(&n, json!({})), ("Turned off in Strevo".into(), true));
    }
    assert_eq!(d.mark(), before);
}

#[test]
fn reading_changes_nothing() {
    let d = Desk::new(true);
    let before = d.mark();
    for n in ["get_today", "get_week", "get_workouts"] {
        let (t, e) = d.call(n, json!({}));
        assert!(!e, "{t}");
        assert!(serde_json::from_str::<Value>(&t).unwrap().is_object());
        assert!(d.call(n, json!({ "sql": "delete" })).1);
    }
    assert_eq!(d.mark(), before);
}

#[test]
fn there_is_no_way_to_write_directly() {
    let d = Desk::new(true);
    let before = d.mark();
    for n in [
        "pour_task",
        "tick_task",
        "set_weights_open",
        "save_weight",
        "save_set",
        "add_exercise",
        "claim_reward",
        "delete_deadline",
        "set_setting",
        "accept_proposal",
        "",
        "../get_today",
    ] {
        let a = d.send(
            "tools/call",
            json!({ "name": n, "arguments": { "id": "code", "on": true } }),
        );
        assert_eq!(a["error"]["code"], WRONG_PARAMS, "{n}");
    }
    for m in [
        "resources/read",
        "tools/run",
        "pour_task",
        "sampling/createMessage",
    ] {
        assert_eq!(d.send(m, json!({}))["error"]["code"], NO_METHOD, "{m}");
    }
    let walk = json!({ "weekday": "mon", "name": "Walk" });
    for a in [
        json!({ "sessions": [walk], "accept": true }),
        json!({ "sessions": [{ "weekday": "mon", "name": "Walk", "state": "accepted" }] }),
        json!({ "sessions": [] }),
        json!({ "sessions": vec![walk.clone(); 8] }),
        json!({ "sessions": [{ "weekday": "someday", "name": "Walk" }] }),
        json!({ "sessions": "mon" }),
        json!({ "sessions": [{ "weekday": "mon", "name": "Walk", "exercises": [{ "name": "Row", "unlock": true }] }] }),
        json!([]),
    ] {
        assert!(d.call("propose_workout_week", a.clone()).1, "{a}");
    }
    for a in [
        json!({ "kind": "job", "title": "A", "state": "added" }),
        json!({ "kind": "idea", "title": "A" }),
        json!({ "kind": "job", "title": "x".repeat(121) }),
        json!({ "kind": "job", "title": "A", "link": "file:///c:/a" }),
        json!({ "kind": "job", "title": "A", "due": "2001-01-01" }),
        json!({ "kind": "job", "title": "A", "hours": 21 }),
    ] {
        assert!(d.call("propose_deadline", a.clone()).1, "{a}");
    }
    assert_eq!(d.mark(), before);
}

#[test]
fn proposals_wait_for_the_user() {
    let d = Desk::new(true);
    let l = json!({ "sessions": [{ "weekday": "mon", "name": "Easy swim", "detail": "20 min" }] });
    assert!(!d.call("propose_workout_week", l).1);
    let due = today().plus(5);
    let a = json!({ "kind": "job", "title": "Junior role", "due": due, "hours": 1.5 });
    assert!(!d.call("propose_deadline", a.clone()).1);
    assert!(d.call("propose_deadline", a).0.contains("already waiting"));
    assert!(
        !d.call("propose_idea", json!({ "title": "Learn to whittle" }))
            .1
    );
    let s = d.store();
    assert_eq!(s.open_proposals().unwrap().len(), 1);
    assert_eq!(s.new_finds().unwrap().len(), 2);
    assert!(s.all::<DeadlineRow>().unwrap().is_empty());
    assert!(s.all::<WorkoutPlan>().unwrap().is_empty());
    assert!(s.all::<Log>().unwrap().is_empty());
}

#[test]
fn lifting_comes_back_with_the_reason() {
    let d = Desk::new(true);
    let l = json!({ "sessions": [{ "weekday": "mon", "name": "Bench press", "detail": "" }] });
    let (t, e) = d.call("propose_workout_week", l);
    assert!(e && t.starts_with("Weights are locked"), "{t}");
    assert!(d.store().open_proposals().unwrap().is_empty());
}

#[test]
fn exercises_need_open_weights_and_then_only_wait() {
    let d = Desk::new(true);
    let l = json!({ "sessions": [{ "weekday": "mon", "name": "Upper body", "exercises": [
        { "name": "Row", "kg": 40, "sets": 3, "reps": 10 }, { "name": "Stretch" }
    ] }] });
    let (t, e) = d.call("propose_workout_week", l.clone());
    assert!(e && t.starts_with("Weights are locked"), "{t}");
    d.store().set_flag(WEIGHTS_OPEN, true, false).unwrap();
    let (t, e) = d.call("propose_workout_week", l);
    assert!(!e, "{t}");
    let s = d.store();
    assert_eq!(s.open_proposals().unwrap().len(), 1);
    assert!(s.exercises().unwrap().is_empty());
    assert!(s.all::<WorkoutPlan>().unwrap().is_empty());
}

#[test]
fn get_workouts_has_weight_and_sets() {
    let d = Desk::new(true);
    let mut s = d.store();
    s.save_weight(today(), today(), 73.6).unwrap();
    drop(s);
    let (t, e) = d.call("get_workouts", json!({}));
    let v: Value = serde_json::from_str(&t).unwrap();
    assert!(!e);
    assert_eq!(v["weight"][0]["kg"], 73.6);
    assert!(v["gym"].is_array() && v["exercises"].is_array());
    assert!(!d.call("get_today", json!({})).0.contains("73.6"));
}

#[test]
fn a_missing_database_is_not_made() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("strevo.db");
    let q = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "get_today" } });
    let a = Server::new(p.clone())
        .answer(q.to_string().as_bytes())
        .unwrap();
    assert_eq!(a["result"]["isError"], true);
    assert!(!p.exists());
}

#[test]
fn a_bad_line_does_not_stop_the_next_one() {
    let d = Desk::new(true);
    let long = format!("{{\"a\":\"{}\"}}", "x".repeat(200_000));
    let ping = r#"{"jsonrpc":"2.0","id":"p","method":"ping"}"#;
    let note = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
    let text = format!("nope\n\n[{ping}]\n{long}\n{note}\n{{\"id\":{{}}}}\r\n{ping}");
    let mut out = Vec::new();
    Server::new(d.data.clone())
        .serve(text.as_bytes(), &mut out)
        .unwrap();
    let mut codes = Vec::new();
    let out = String::from_utf8(out).unwrap();
    for l in out.lines() {
        let v: Value = serde_json::from_str(l).unwrap();
        codes.push(v["error"]["code"].as_i64().unwrap_or(0));
    }
    assert_eq!(codes, [-32700, -32600, -32600, -32600, 0]);
}
