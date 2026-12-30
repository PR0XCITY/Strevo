mod common;

use common::{day, same_fixture, sample_file, sample_store, NOW, TODAY};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use strevo_core::full::{build_full_view, FullView};
use strevo_core::glance::build_glance;
use strevo_core::planner::{day_fill, plan_day, DayKind, Log, Pour, TaskState};
use strevo_core::profile::{describe, pack_of, read_pack, read_profile, timetable_prompt, Profile};
use strevo_core::store::*;
use strevo_core::{Clock, Day, Weekday};

const PUBLIC_WORDS: [&str; 12] = [
    "class",
    "exam",
    "paper",
    "slot",
    "semester",
    "college",
    "lecture",
    "course",
    "campus",
    "cat ",
    "fat ",
    "timetable",
];

fn draft(l: &[&str]) -> WeekDraft {
    let mut habits = Vec::new();
    for h in l {
        habits.push((*h).to_string());
    }
    WeekDraft {
        habits,
        busy: Weekday::ALL[..5].to_vec(),
        free_from: Clock::from_minutes(17 * 60),
    }
}

fn public_store(l: &[&str]) -> Store {
    let mut s = Store::open_in_memory().unwrap();
    s.save_week(day(TODAY), &draft(l)).unwrap();
    s.set_flag(SETUP_DONE, true, false).unwrap();
    s
}

fn see(s: &Store, d: &str) -> FullView {
    build_full_view(s, day(TODAY), Some(day(d)), NOW).unwrap()
}

fn names(v: &FullView) -> Vec<String> {
    let mut r = Vec::new();
    for t in &v.view.day.tasks {
        r.push(t.name.clone());
    }
    r
}

fn pour_all(s: &mut Store) {
    let d = day(TODAY);
    for t in see(s, TODAY).view.day.tasks {
        s.pour(d, d, &t.id, Pour::Full).unwrap();
    }
}

fn bring_in(s: &mut Store, v: &Value) -> strevo_core::Result<Profile> {
    s.import_profile(v.to_string().as_bytes(), &BTreeMap::new(), day(TODAY))
}

fn pack_value() -> Value {
    serde_json::to_value(pack_of(&read_profile(&sample_file()).unwrap())).unwrap()
}

fn import_pack(s: &mut Store, v: &Value) -> Profile {
    let k = read_pack(v.to_string().as_bytes()).unwrap().unwrap();
    bring_in(s, &serde_json::to_value(Profile::from(k)).unwrap()).unwrap()
}

fn fill_today(s: &Store) -> strevo_core::planner::Fill {
    day_fill(&s.planner_input(day(TODAY)).unwrap(), day(TODAY))
}

#[test]
fn setup_from_zero_makes_a_plan() {
    let mut s = Store::open_in_memory().unwrap();
    let v = see(&s, TODAY);
    assert!(!v.view.is_ready && v.setup.needs_habits && !v.view.has_profile);
    s.set_flag(SETUP_DONE, true, false).unwrap();
    assert!(!see(&s, TODAY).view.is_ready);
    assert!(s.save_week(day(TODAY), &draft(&[" "])).is_err());
    assert!(s.save_week(day(TODAY), &draft(&["wrk"])).is_err());
    assert!(s.save_week(day(TODAY), &draft(&["dl1"])).is_err());
    s.save_week(
        day(TODAY),
        &draft(&["Study", "study", "Work out", "Call home"]),
    )
    .unwrap();
    let v = see(&s, TODAY);
    assert!(v.view.is_ready && !v.setup.needs_habits);
    assert_eq!(
        names(&v),
        ["Study, 1 hour", "Call home", "Strength, 30 min"]
    );
    let w = v.view.workout.unwrap();
    assert_eq!(
        (w.title.as_str(), w.is_locked),
        ("Your training week", false)
    );
    assert_eq!(w.sessions[0].plan_name, "Rest");
    assert_eq!(
        v.setup.line,
        "Busy Mon, Tue, Wed, Thu, Fri, free from 17:00."
    );
}

#[test]
fn a_kind_of_day_changes_the_plan_and_back() {
    let mut s = public_store(&["Study", "Read", "Side project"]);
    let d = day(TODAY);
    let k = see(&s, TODAY).kinds.unwrap();
    assert_eq!((k.kind, k.week[5].kind), (DayKind::Busy, DayKind::Free));
    assert_eq!(
        (k.week[1].amount.as_str(), k.week[1].session.as_str()),
        ("3 things", "")
    );
    s.set_kind(d, d, DayKind::Free).unwrap();
    let v = see(&s, TODAY);
    assert_eq!(v.view.day.tasks.len(), 5);
    assert_eq!(
        v.view.day.new_line.as_deref(),
        Some("2 things added because you have the day off")
    );
    s.set_kind(d, d, DayKind::Light).unwrap();
    assert_eq!(see(&s, TODAY).view.day.tasks.len(), 3);
    s.set_kind(d, d, DayKind::Busy).unwrap();
    assert!(s.planner_input(d).unwrap().overrides.is_empty());
    assert!(s.set_kind(d, d.plus(-1), DayKind::Light).is_err());
    let mut t = sample_store();
    assert!(t.set_kind(d, d, DayKind::Light).is_err());
}

#[test]
fn what_is_poured_stays_when_the_day_gets_lighter() {
    let mut s = public_store(&["Study", "Read", "Side project"]);
    let d = day(TODAY);
    pour_all(&mut s);
    s.set_kind(d, d, DayKind::Light).unwrap();
    let v = see(&s, TODAY);
    assert!(names(&v).contains(&"Side project, 30 minutes".to_string()));
    assert_eq!(s.all::<Log>().unwrap().len(), 3);
    s.pour(d, d, "wrk", Pour::Full).unwrap();
    assert!(fill_today(&s).is_full());
    assert!(day_fill(&s.planner_input(d.plus(1)).unwrap(), d).is_full());
    s.set_kind(d, d, DayKind::Busy).unwrap();
    let mut n = 0;
    for t in names(&see(&s, TODAY)) {
        n += usize::from(t == "Side project, 30 minutes");
    }
    assert_eq!(n, 1);
    assert_eq!(s.all::<Log>().unwrap().len(), 4);
}

#[test]
fn a_removed_habit_comes_back_when_it_is_picked_again() {
    let mut s = public_store(&["Study", "Read"]);
    let d = day(TODAY);
    s.set_task_state(d, "Read", TaskState::Removed).unwrap();
    let v = see(&s, TODAY);
    assert_eq!(v.setup.habits, ["Study"]);
    s.save_week(d, &draft(&["Study", "Read"])).unwrap();
    assert_eq!(names(&see(&s, TODAY)), ["Study, 1 hour", "Read 10 pages"]);
}

#[test]
fn a_pack_holds_only_the_timetable() {
    let v = pack_value();
    let mut keys = Vec::new();
    for k in v.as_object().unwrap().keys() {
        keys.push(k.as_str());
    }
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "calendar",
            "exams",
            "format",
            "labExams",
            "semester",
            "timetable",
            "version"
        ]
    );
    let t = v.to_string();
    for w in [
        "Sam",
        "Online course",
        "Music",
        "One episode",
        "guitar",
        "Easy run",
        "Run 10 km",
        "Summer break",
        "Results week",
        "Last class day",
    ] {
        assert!(!t.contains(w), "{w}");
    }
    let k = read_pack(t.as_bytes()).unwrap().unwrap();
    let l = describe(&k);
    assert_eq!(l[0].title, "Autumn");
    let mut shown = String::new();
    for s in &l {
        for x in &s.lines {
            shown += &format!("{} {} {}\n", s.title, x.when, x.what);
        }
    }
    assert_eq!(l[0].lines[0].what, "2 September to 13 December 2030");
    for w in [
        "Monday 09:00 to 10:00 Maths, 101",
        "Founders Day",
        "Wednesday timetable",
        "Midterm Tue 15 Oct Maths, slot B",
        "No paper, slot A",
        "Lab test Tue 10 Dec Physics lab",
    ] {
        assert!(shown.contains(w), "{w} in {shown}");
    }
}

#[test]
fn a_pack_with_personal_fields_is_refused() {
    for k in [
        "name", "goals", "habits", "rewards", "workout", "ideas", "log", "enjoy", "settings",
    ] {
        let mut v = pack_value();
        v[k] = json!([]);
        let m = read_pack(v.to_string().as_bytes()).unwrap_err().to_string();
        assert!(m.contains(k) && m.contains("may only hold classes"), "{m}");
    }
    let mut v = pack_value();
    v["semester"]["beforeStart"] = json!("Internship");
    let m = read_pack(v.to_string().as_bytes()).unwrap_err().to_string();
    assert!(m.contains("beforeStart"), "{m}");
    let mut v = pack_value();
    v["calendar"]["notes"] = json!([{"date": "2030-09-02", "text": "x"}]);
    assert!(read_pack(v.to_string().as_bytes()).is_err());
    let mut v = pack_value();
    v["timetable"]["mon"][0]["end"] = json!("08:00");
    assert!(read_pack(v.to_string().as_bytes()).is_err());
    let mut v = pack_value();
    v["version"] = json!(2);
    assert!(read_pack(v.to_string().as_bytes()).is_err());
    assert!(read_pack(&sample_file()).unwrap().is_none());
    assert!(read_pack(b"[]").unwrap().is_none());
}

#[test]
fn a_pack_over_a_profile_keeps_everything_else() {
    let mut s = sample_store();
    let d = day(TODAY);
    s.import_profile(&sample_file(), &BTreeMap::from([("course".into(), 7)]), d)
        .unwrap();
    s.pour(d, d, "course", Pour::Full).unwrap();
    let old = s.profile().unwrap().unwrap();
    let goals = see(&s, TODAY).view.goals.len();
    let mut v = pack_value();
    v["semester"]["name"] = json!("Spring");
    v["timetable"]["tue"] = json!([{"start": "12:00", "end": "13:00", "course": "Art"}]);
    import_pack(&mut s, &v);
    let p = s.profile().unwrap().unwrap();
    assert_eq!(
        (p.semester.name.as_str(), p.name.as_str()),
        ("Spring", "Sam")
    );
    assert_eq!(p.habits.len(), old.habits.len());
    assert!(p.workout.is_some() && p.rewards.day.is_some());
    assert_eq!(p.semester.before_start, old.semester.before_start);
    assert_eq!(p.calendar.notes.len(), 1);
    let v = see(&s, TODAY);
    assert_eq!(v.view.day.classes[0].course, "Art");
    assert_eq!(v.view.goals.len(), goals);
    assert_eq!(v.view.goals[0].value, "8 of 12");
    assert_eq!(s.all::<Log>().unwrap().len(), 1);
    assert!(v.view.is_ready && v.setup.has_file_habits);
}

#[test]
fn a_public_user_adds_a_timetable_and_removes_it() {
    let mut s = public_store(&["Study", "Work out"]);
    let d = day(TODAY);
    pour_all(&mut s);
    let logs = s.all::<Log>().unwrap();
    import_pack(&mut s, &pack_value());
    let v = see(&s, TODAY);
    assert!(v.view.is_ready && v.view.has_profile && v.kinds.is_none());
    assert_eq!(names(&v), ["Study, 1 hour", "Strength, 30 min"]);
    assert!(v.view.day.is_full);
    assert_eq!(v.view.day.classes[0].course, "Physics lab");
    assert_eq!(see(&s, "2030-09-07").view.day.tasks.len(), 4);
    let v = see(&s, "2030-10-15");
    assert_eq!(names(&v)[..2], ["Maths paper", "Revise Physics"]);
    assert_eq!(v.view.day.tasks.len(), 4);
    s.remove_timetable(d, &draft(&["Study", "Work out"]))
        .unwrap();
    let v = see(&s, TODAY);
    assert!(v.view.is_ready && !v.view.has_profile && v.view.day.is_full);
    assert_eq!(s.all::<Log>().unwrap(), logs);
}

#[test]
fn a_profile_can_be_removed_without_losing_a_log() {
    let mut s = sample_store();
    let d = day(TODAY);
    s.set_task_state(d, "rev", TaskState::On).unwrap();
    for x in ["2030-09-01", "2030-09-02"] {
        for t in see(&s, x).view.day.tasks {
            s.pour(d, day(x), &t.id, Pour::Full).unwrap();
        }
    }
    pour_all(&mut s);
    let ids = log_keys(&s);
    let streak = see(&s, TODAY).view.streak;
    let v = see(&s, TODAY);
    assert_eq!(
        v.setup.habits,
        ["Coding practice", "Review classes", "Work out"].map(String::from)
    );
    assert_eq!(v.setup.free_from.to_string(), "15:00");
    s.remove_timetable(d, &draft(&["Read", "Work out"]))
        .unwrap();
    assert_eq!(log_keys(&s), ids);
    let v = see(&s, TODAY);
    assert!(v.view.is_ready && !v.view.has_profile);
    assert_eq!(v.view.streak, streak);
    assert!(names(&v).contains(&"One coding problem".to_string()));
    assert!(names(&v).contains(&"Read 10 pages".to_string()));
    assert_eq!(
        v.view.workout.as_ref().unwrap().sessions[1].plan_name,
        "Easy run"
    );
    assert!(v.gym.is_locked && s.are_weights_locked().unwrap());
    assert_eq!(s.user_name().unwrap(), "Sam");
    assert_eq!(v.view.goals.len(), 2);
    for x in ["2030-09-01", "2030-09-02"] {
        assert!(day_fill(&s.planner_input(d).unwrap(), day(x)).is_full());
    }
    assert!(s.remove_timetable(d, &draft(&["Read"])).is_err());
    s.put_back_timetable(d).unwrap();
    let v = see(&s, TODAY);
    assert!(v.view.has_profile && v.view.day.is_full);
    assert_eq!((v.view.goals.len(), v.view.day.tasks.len()), (2, 4));
    assert_eq!(log_keys(&s), ids);
}

fn log_keys(s: &Store) -> Vec<(Day, String)> {
    let mut r = Vec::new();
    for l in s.all::<Log>().unwrap() {
        r.push((l.date, l.task_id));
    }
    r.sort();
    r
}

#[test]
fn a_broken_file_from_an_ai_is_named_in_plain_words() {
    let good = json!({
        "schema": 1,
        "semester": {"name": "Autumn", "firstClassDay": "2030-09-02", "lastClassDay": "2030-12-13"},
        "timetable": {"mon": [{"start": "09:00", "end": "10:00", "course": "Maths"}]},
        "exams": [{"name": "Midterm", "papers": [{"date": "2030-10-15", "course": "Maths", "hasPaper": true}]}]
    });
    assert!(read_profile(good.to_string().as_bytes()).is_ok());
    for (at, x, want) in [
        (
            "/timetable/mon/0/start",
            json!("9 am"),
            "In the timetable, Monday, number 1, the start time, \"9 am\" is not a time like 08:55 (timetable.mon[0].start).",
        ),
        (
            "/timetable/mon/0",
            json!({"start": "09:00", "end": "10:00"}),
            "\"course\" is missing in the timetable, Monday, number 1 (timetable.mon[0]).",
        ),
        (
            "/timetable/mon/0",
            json!({"start": "09:00", "end": "10:00", "course": "Maths", "teacher": "x"}),
            "Strevo does not know \"teacher\" in the timetable, Monday, number 1. Take it out (timetable.mon[0].teacher).",
        ),
        (
            "/exams/0/papers/0/hasPaper",
            json!("yes"),
            "In the exams, number 1, papers, number 1, has a paper, this should be a boolean, but it is string \"yes\" (exams[0].papers[0].hasPaper).",
        ),
    ] {
        let mut v = good.clone();
        *v.pointer_mut(at).unwrap() = x;
        assert_eq!(
            read_profile(v.to_string().as_bytes()).unwrap_err().to_string(),
            want
        );
        let mut s = public_store(&["Read"]);
        assert!(bring_in(&mut s, &v).is_err());
        assert!(s.profile().unwrap().is_none());
    }
    let m = read_profile(b"Here is your file:\n{")
        .unwrap_err()
        .to_string();
    assert!(m.contains("line 1"), "{m}");
}

#[test]
fn an_exam_without_slots_never_says_slot() {
    let mut v = pack_value();
    for p in v["exams"][0]["papers"].as_array_mut().unwrap() {
        p.as_object_mut().unwrap().remove("slot");
    }
    let mut s = public_store(&["Read"]);
    import_pack(&mut s, &v);
    let mut d = day("2030-10-10");
    while d <= day("2030-10-18") {
        let p = plan_day(&s.planner_input(d).unwrap(), d);
        let mut t = format!("{} {} {}", p.note, p.headline, p.free);
        for x in &p.tasks {
            t += &format!(" {} {} {}", x.name, x.detail, x.cost);
        }
        assert!(!t.to_lowercase().contains("slot"), "{d}: {t}");
        d = d.plus(1);
    }
}

#[test]
fn a_public_user_sees_no_college_words() {
    let s = public_store(&[
        "Study",
        "Coding practice",
        "Work out",
        "Read",
        "Job hunt",
        "Side project",
        "Learn a language",
        "Meditate",
        "Write",
        "Tidy up",
    ]);
    let d = day(TODAY);
    for n in 0..7 {
        for k in [DayKind::Busy, DayKind::Free, DayKind::Light] {
            let mut i = s.planner_input(d).unwrap();
            let x = d.plus(n);
            i.overrides
                .insert(x, strevo_core::planner::Override::Kind(k));
            check_words(&format!("{:?}", plan_day(&i, x).tasks));
        }
    }
    check_words(&said(&serde_json::to_value(see(&s, TODAY)).unwrap()));
    check_words(&said(&serde_json::to_value(see(&s, "2030-09-08")).unwrap()));
}

fn said(v: &Value) -> String {
    match v {
        Value::String(s) => format!("{s}\n"),
        Value::Array(l) => l.iter().map(said).collect(),
        Value::Object(m) => m.values().map(said).collect(),
        _ => String::new(),
    }
}

fn check_words(t: &str) {
    let t = t.to_lowercase();
    for w in PUBLIC_WORDS {
        assert!(!t.contains(w), "{w} in {t}");
    }
}

#[test]
fn the_evening_nudge_waits_until_the_user_is_free() {
    let mut s = public_store(&["Read"]);
    let d = day(TODAY);
    let g = build_glance(&s, d, NOW).unwrap();
    assert!(g.is_ready);
    assert_eq!(g.classes_end, Some(17 * 60));
    s.set_kind(d, d, DayKind::Free).unwrap();
    assert_eq!(build_glance(&s, d, NOW).unwrap().classes_end, None);
}

#[test]
fn the_request_for_an_ai_holds_an_example_that_works() {
    let t = timetable_prompt();
    let a = t.find("{\n  \"schema\"").unwrap();
    let b = t.find("\n\nThe exact shape").unwrap();
    assert!(read_profile(&t.as_bytes()[a..b]).is_ok());
    let k = t.find("JSON Schema:\n").unwrap() + "JSON Schema:\n".len();
    let v: Value = serde_json::from_str(&t[k..]).unwrap();
    for w in ["habits", "rewards", "goals", "workout", "name", "ideas"] {
        assert!(v["properties"].get(w).is_none(), "{w}");
    }
    assert!(!v["properties"]["timetable"].is_null() && !v["$defs"]["class"].is_null());
}

#[test]
fn the_web_tests_use_what_the_core_says() {
    let v = build_full_view(&sample_store(), day(TODAY), None, NOW).unwrap();
    same_fixture("setup.json", &json!({"setup": v.setup, "kinds": v.kinds}));
    let mut s = public_store(&["Study", "Work out", "Read", "Side project"]);
    s.set_kind(day(TODAY), day("2030-09-05"), DayKind::Light)
        .unwrap();
    same_fixture("public.json", &see(&s, TODAY));
}
