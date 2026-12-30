mod common;

use common::{day, same_fixture, sample_file, sample_store, NOW, TODAY};
use proptest::prelude::*;
use serde_json::json;
use std::collections::BTreeMap;
use strevo_core::claude::report_workouts;
use strevo_core::full::{build_full_view, FullView};
use strevo_core::glance::build_glance;
use strevo_core::store::*;
use strevo_core::{Day, Weekday};

fn see(s: &Store, d: Day) -> FullView {
    build_full_view(s, day(TODAY), Some(d), NOW).unwrap()
}

fn with_goal(from: f64, to: f64, by: &str) -> Store {
    let mut p: serde_json::Value = serde_json::from_slice(&sample_file()).unwrap();
    p["workout"]["target"] = json!({ "from": from, "to": to, "unit": "kg", "by": by });
    let mut s = Store::open_in_memory().unwrap();
    s.import_profile(p.to_string().as_bytes(), &BTreeMap::new(), day(TODAY))
        .unwrap();
    s.set_flag(SETUP_DONE, true, false).unwrap();
    s
}

fn open_store() -> Store {
    let mut s = with_goal(82.0, 76.0, "2030-12-01");
    s.set_flag(WEIGHTS_OPEN, true, false).unwrap();
    s
}

fn weigh(s: &mut Store, back: i64, kg: f64) {
    let t = day(TODAY);
    s.save_weight(t, t.plus(-back), kg).unwrap();
}

fn draft(back: i64, exercise: &str, kg: f64, reps: u32) -> SetDraft {
    SetDraft {
        id: None,
        date: day(TODAY).plus(-back),
        exercise: exercise.into(),
        kg,
        reps,
    }
}

fn lift(s: &mut Store, back: i64, exercise: &str, kg: f64, reps: u32) {
    s.save_set(day(TODAY), &draft(back, exercise, kg, reps))
        .unwrap();
}

fn plan(exercises: Vec<PlannedExercise>) -> WorkoutPlan {
    WorkoutPlan {
        weekday: day(TODAY).weekday(),
        name: "Upper body".into(),
        detail: String::new(),
        exercises,
    }
}

fn planned(name: &str) -> PlannedExercise {
    PlannedExercise {
        name: name.into(),
        kg: Some(45.0),
        sets: Some(3),
        reps: Some(8),
    }
}

#[test]
fn one_weight_a_day_that_can_change_and_go() {
    let mut s = sample_store();
    let t = day(TODAY);
    weigh(&mut s, 0, 73.6);
    weigh(&mut s, 0, 73.4);
    assert_eq!(s.all::<Weight>().unwrap(), [Weight { date: t, kg: 73.4 }]);
    for kg in [0.0, 19.9, 400.1, 73.65, -70.0, f64::NAN, f64::INFINITY] {
        assert!(s.save_weight(t, t, kg).is_err(), "{kg}");
    }
    assert!(s.save_weight(t, t.plus(1), 73.0).is_err());
    s.delete_weight(t).unwrap();
    assert!(s.delete_weight(t).is_err());
    assert!(s.all::<Weight>().unwrap().is_empty());
}

#[test]
fn a_chart_needs_two_days() {
    let mut s = with_goal(82.0, 76.0, "2030-12-01");
    let v = see(&s, day(TODAY)).weight;
    assert!(v.chart.is_none() && v.quiet.is_some() && v.now.is_none());
    weigh(&mut s, 14, 80.0);
    let v = see(&s, day(TODAY)).weight;
    assert!(v.chart.is_none() && v.quiet.is_some() && v.pace.is_none());
    weigh(&mut s, 0, 79.5);
    let v = see(&s, day(TODAY)).weight;
    let c = v.chart.unwrap();
    assert!(v.quiet.is_none());
    assert_eq!((c.points.len(), c.goal.len()), (2, 2));
    assert_eq!(v.now.as_deref(), Some("79.5 kg"));
    assert_eq!(v.goal.as_deref(), Some("76 by 1 Dec"));
    assert_eq!(
        v.pace.as_deref(),
        Some("About 250 g a week. Steady is the point.")
    );
}

#[test]
fn the_pace_says_which_way_and_stays_kind() {
    for (kg, line) in [
        (80.02, "Holding steady."),
        (80.4, "Up about 400 g a week."),
        (78.0, "Down about 2.0 kg a week. That is fast, go gently."),
    ] {
        let mut s = with_goal(82.0, 76.0, "2030-12-01");
        weigh(&mut s, 7, 80.0);
        weigh(&mut s, 0, (kg * 10.0_f64).round() / 10.0);
        assert_eq!(see(&s, day(TODAY)).weight.pace.as_deref(), Some(line));
    }
}

#[test]
fn a_goal_in_another_unit_is_not_a_weight_goal() {
    let mut s = sample_store();
    weigh(&mut s, 3, 70.0);
    weigh(&mut s, 0, 70.0);
    let v = see(&s, day(TODAY)).weight;
    assert!(v.goal.is_none() && v.chart.unwrap().goal.is_empty());
}

#[test]
fn the_goal_line_is_flat_after_its_date() {
    let mut s = with_goal(82.0, 76.0, "2030-08-20");
    weigh(&mut s, 20, 80.0);
    weigh(&mut s, 0, 77.0);
    let g = see(&s, day(TODAY)).weight.chart.unwrap().goal;
    assert_eq!(g.len(), 3);
    assert_eq!(g[1].1, g[2].1);
}

#[test]
fn the_gym_log_stays_shut_until_the_user_opens_it() {
    let mut s = sample_store();
    let t = day(TODAY);
    s.add_exercise("Leg press").unwrap();
    assert!(s.save_set(t, &draft(0, "leg press", 40.0, 10)).is_err());
    let g = see(&s, t).gym;
    assert!(g.is_locked && !g.is_open);
    assert_eq!(g.exercises[0].line, "no sets yet");
    s.set_flag(WEIGHTS_OPEN, true, false).unwrap();
    lift(&mut s, 0, "leg press", 40.0, 10);
    let id = s.all::<GymSet>().unwrap()[0].id.clone();
    s.set_flag(WEIGHTS_OPEN, false, false).unwrap();
    let mut x = draft(0, "leg press", 50.0, 10);
    x.id = Some(id.clone());
    assert!(s.save_set(t, &x).is_err());
    assert!(s.delete_set(&id).is_err());
    assert_eq!(s.all::<GymSet>().unwrap()[0].kg, 40.0);
}

#[test]
fn last_time_shows_while_logging() {
    let mut s = open_store();
    let t = day(TODAY);
    s.add_exercise("Leg press").unwrap();
    for (kg, reps) in [(40.0, 10), (40.0, 8), (42.5, 6)] {
        lift(&mut s, 7, "leg press", kg, reps);
    }
    lift(&mut s, 14, "leg press", 0.0, 12);
    let x = see(&s, t).gym.exercises.remove(0);
    let last = x.last.unwrap();
    assert_eq!(last.text, "40 kg x 10, 8; 42.5 kg x 6");
    assert_eq!((x.next_kg, x.next_reps), (Some(40.0), Some(10)));
    assert_eq!(x.history.len(), 2);
    assert_eq!(x.history[1].text, "12 reps");
    lift(&mut s, 0, "leg press", 41.25, 10);
    let x = see(&s, t).gym.exercises.remove(0);
    assert_eq!((x.next_kg, x.next_reps), (Some(41.25), Some(10)));
    assert_eq!((x.line.as_str(), x.sets.len()), ("41.25 kg x 10", 1));
    assert_eq!(x.history.len(), 2);
    let mut d = draft(0, "", 45.0, 5);
    d.id = Some(x.sets[0].id.clone());
    s.save_set(t, &d).unwrap();
    assert_eq!(see(&s, t).gym.exercises[0].line, "45 kg x 5");
    s.delete_set(&x.sets[0].id).unwrap();
    assert!(s.delete_set(&x.sets[0].id).is_err());
}

#[test]
fn odd_sets_are_refused() {
    let mut s = open_store();
    let t = day(TODAY);
    s.add_exercise("Row").unwrap();
    for (kg, reps) in [
        (-1.0, 5),
        (500.5, 5),
        (40.123, 5),
        (f64::NAN, 5),
        (40.0, 0),
        (40.0, 201),
    ] {
        assert!(
            s.save_set(t, &draft(0, "row", kg, reps)).is_err(),
            "{kg} {reps}"
        );
    }
    assert!(s.save_set(t, &draft(-1, "row", 40.0, 5)).is_err());
    assert!(s.save_set(t, &draft(0, "nothing", 40.0, 5)).is_err());
    for _ in 0..40 {
        lift(&mut s, 0, "row", 40.0, 5);
    }
    assert!(s.save_set(t, &draft(0, "row", 40.0, 5)).is_err());
}

#[test]
fn an_exercise_keeps_its_sets_when_it_leaves_the_list() {
    let mut s = open_store();
    let t = day(TODAY);
    for n in ["Leg press", "Row", "Curl"] {
        s.add_exercise(n).unwrap();
    }
    assert!(s.add_exercise(" leg  PRESS ").is_err());
    assert!(s.rename_exercise("row", "Curl").is_err());
    for n in ["", "  ", "a\nb", &"x".repeat(61)] {
        assert!(s.add_exercise(n).is_err());
    }
    lift(&mut s, 0, "leg press", 40.0, 10);
    s.rename_exercise("leg press", "Seated press").unwrap();
    s.remove_exercise("leg press").unwrap();
    assert_eq!(see(&s, t).gym.exercises.len(), 2);
    assert_eq!(s.all::<GymSet>().unwrap().len(), 1);
    s.add_exercise("seated press").unwrap();
    s.add_exercise("Leg press").unwrap();
    let g = see(&s, t).gym;
    assert_eq!(g.exercises[2].line, "40 kg x 10");
    assert_eq!(g.exercises[3].line, "no sets yet");
    s.move_exercise("curl", true).unwrap();
    s.move_exercise("curl", true).unwrap();
    assert_eq!(see(&s, t).gym.exercises[0].name, "Curl");
}

#[test]
fn exercises_from_claude_wait_for_the_lock_and_the_user() {
    let mut s = with_goal(82.0, 76.0, "2030-12-01");
    let t = day(TODAY);
    s.add_exercise("Row").unwrap();
    let mut soft = planned("Stretch");
    (soft.kg, soft.sets, soft.reps) = (None, None, None);
    for x in [planned("Row"), soft] {
        let e = s.propose_week(&[plan(vec![x])]).unwrap_err();
        assert!(e.to_string().starts_with("Weights are locked"));
    }
    s.set_flag(WEIGHTS_OPEN, true, false).unwrap();
    let mut bad = planned("Row");
    bad.sets = Some(0);
    assert!(s.propose_week(&[plan(vec![bad])]).is_err());
    assert!(s.propose_week(&[plan(vec![planned("Row"); 13])]).is_err());
    let l = [plan(vec![planned("row"), planned("Chest press")])];
    s.propose_week(&l).unwrap();
    assert_eq!(s.exercises().unwrap().len(), 1);
    let v = see(&s, t);
    assert!(v.gym.exercises[0].plan.is_none());
    let q = v.suggestion.unwrap();
    let k = t.weekday().index();
    assert_eq!(q.rows[k].after_exercises[1], "Chest press, 3 x 8 at 45 kg");

    s.set_flag(WEIGHTS_OPEN, false, false).unwrap();
    assert!(s.answer_proposal(&q.id, true).is_err());
    assert_eq!(s.exercises().unwrap().len(), 1);
    s.set_flag(WEIGHTS_OPEN, true, false).unwrap();
    s.answer_proposal(&q.id, true).unwrap();
    let g = see(&s, t).gym;
    assert_eq!(g.exercises.len(), 2);
    assert_eq!(g.exercises[0].plan.as_deref(), Some("3 x 8 at 45 kg"));
    assert_eq!(g.exercises[0].next_kg, Some(45.0));
    s.set_flag(WEIGHTS_OPEN, false, false).unwrap();
    assert!(see(&s, t).gym.exercises[0].plan.is_none());

    let mut own = plan(Vec::new());
    own.detail = "After lunch".into();
    s.set_workout_week(&[own.clone()]).unwrap();
    assert_eq!(s.all::<WorkoutPlan>().unwrap()[0].exercises.len(), 2);
    own.name = "Walk".into();
    s.set_workout_week(&[own]).unwrap();
    assert!(s.all::<WorkoutPlan>().unwrap()[0].exercises.is_empty());
}

#[test]
fn claude_reads_eight_weeks_of_weight_and_sets() {
    let mut s = open_store();
    let t = day(TODAY);
    s.add_exercise("Row").unwrap();
    for back in [80, 20, 0] {
        weigh(&mut s, back, 80.0);
        lift(&mut s, back, "row", 40.0, 10);
    }
    s.remove_exercise("row").unwrap();
    let r = serde_json::to_value(report_workouts(&s, t, NOW).unwrap()).unwrap();
    assert_eq!(r["weight"].as_array().unwrap().len(), 2);
    assert_eq!(r["weight"][1], json!({ "date": TODAY, "kg": 80.0 }));
    assert_eq!(r["gym"].as_array().unwrap().len(), 2);
    assert_eq!(
        r["gym"][1],
        json!({ "date": TODAY, "exercise": "Row", "sets": [{ "kg": 40.0, "reps": 10 }] })
    );
    assert_eq!(r["exercises"], json!([]));
    assert_eq!(r["weights_locked"], false);
}

#[test]
fn weight_never_reaches_the_tray_or_an_error() {
    let mut s = open_store();
    let t = day(TODAY);
    weigh(&mut s, 7, 87.3);
    weigh(&mut s, 0, 87.3);
    let g = serde_json::to_string(&build_glance(&s, t, NOW).unwrap()).unwrap();
    assert!(!g.contains("87.3") && !g.contains("kg"), "{g}");
    for e in [
        s.save_weight(t, t, 987.654).unwrap_err(),
        s.save_weight(t, t, 87.654).unwrap_err(),
        s.save_weight(t, t.plus(1), 87.3).unwrap_err(),
        s.delete_weight(t.plus(-1)).unwrap_err(),
    ] {
        let m = format!("{e:?} {e}");
        assert!(!m.contains("87"), "{m}");
    }
    let mut x: serde_json::Value = serde_json::from_str(&s.export(t).unwrap()).unwrap();
    x["tables"]["weight"][0]["kg"] = "87.3".into();
    let e = read_export(x.to_string().as_bytes()).unwrap_err();
    assert!(!format!("{e:?}").contains("87.3"));
}

#[test]
fn an_export_from_before_still_opens() {
    let mut a = sample_store();
    a.set_workout_week(&[plan(Vec::new())]).unwrap();
    let mut e: serde_json::Value = serde_json::from_str(&a.export(day(TODAY)).unwrap()).unwrap();
    e["version"] = 2.into();
    let t = e["tables"].as_object_mut().unwrap();
    for n in ["weight", "exercise", "gym_set"] {
        t.remove(n);
    }
    let p = t["workout_plan"][0].as_object_mut().unwrap();
    p.remove("exercises");
    let mut b = Store::open_in_memory().unwrap();
    b.restore(&read_export(e.to_string().as_bytes()).unwrap())
        .unwrap();
    assert_eq!(b.all::<WorkoutPlan>().unwrap()[0].name, "Upper body");
}

#[test]
fn body_fixture_matches() {
    let mut s = open_store();
    for (back, kg) in [
        (42, 80.8),
        (35, 80.5),
        (28, 80.6),
        (14, 79.9),
        (7, 79.6),
        (0, 79.4),
    ] {
        weigh(&mut s, back, kg);
    }
    for n in ["Lat pulldown", "Chest press", "Leg press"] {
        s.add_exercise(n).unwrap();
    }
    for (back, kg, reps) in [(7, 35.0, 10), (7, 35.0, 8), (0, 37.5, 8)] {
        lift(&mut s, back, "chest press", kg, reps);
    }
    s.set_flag(WEIGHTS_OPEN, true, false).unwrap();
    let mut v = serde_json::to_value(see(&s, day(TODAY))).unwrap();
    for x in v["gym"]["exercises"].as_array_mut().unwrap() {
        for (n, y) in x["sets"].as_array_mut().unwrap().iter_mut().enumerate() {
            y["id"] = format!("set-{n}").into();
        }
    }
    same_fixture(
        "body.json",
        &json!({ "weight": v["weight"], "gym": v["gym"] }),
    );
}

fn tenths() -> impl Strategy<Value = f64> {
    (200..=4000u32).prop_map(tenth)
}

fn tenth(n: u32) -> f64 {
    f64::from(n) / 10.0
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn every_chart_stays_in_its_box(
        l in prop::collection::btree_map(0..700i64, tenths(), 0..25),
        from in tenths(),
        to in tenths(),
        ahead in -800..800i64,
    ) {
        let by = day(TODAY).plus(ahead).to_string();
        let mut s = with_goal(from, to, &by);
        for (back, kg) in &l {
            weigh(&mut s, *back, *kg);
        }
        let v = see(&s, day(TODAY)).weight;
        prop_assert_eq!(v.entries.len(), l.len());
        prop_assert_eq!(v.chart.is_some(), l.len() > 1);
        prop_assert_eq!(v.quiet.is_some(), l.len() < 2);
        if let Some(c) = v.chart {
            prop_assert_eq!(c.points.len(), l.len());
            let mut x = 0.0;
            for p in &c.points {
                prop_assert!(p.x >= x && p.x <= 1.0 && (0.0..=1.0).contains(&p.y));
                x = p.x;
            }
            for (x, y) in &c.goal {
                prop_assert!((0.0..=1.0).contains(x) && (0.0..=1.0).contains(y));
            }
        }
    }

    #[test]
    fn an_export_brings_every_weight_and_set_back(
        w in prop::collection::btree_map(0..60i64, tenths(), 0..12),
        g in prop::collection::vec((0..30i64, 0..3usize, 0..2000u32, 1..=200u32), 0..20),
    ) {
        let names = ["Row", "Leg press", "Curl"];
        let mut a = open_store();
        for n in names {
            a.add_exercise(n).unwrap();
        }
        for (back, kg) in &w {
            weigh(&mut a, *back, *kg);
        }
        for (back, n, q, reps) in &g {
            lift(&mut a, *back, &names[*n].to_lowercase(), f64::from(*q) / 4.0, *reps);
        }
        let mut b = Store::open_in_memory().unwrap();
        let e = read_export(a.export(day(TODAY)).unwrap().as_bytes()).unwrap();
        b.restore(&e).unwrap();
        b.restore(&e).unwrap();
        prop_assert_eq!(a.all::<Weight>().unwrap(), b.all::<Weight>().unwrap());
        prop_assert_eq!(a.all::<Exercise>().unwrap(), b.all::<Exercise>().unwrap());
        prop_assert_eq!(a.all::<GymSet>().unwrap(), b.all::<GymSet>().unwrap());
    }

    #[test]
    fn nothing_from_claude_with_exercises_passes_the_lock(
        name in "[A-Za-z][A-Za-z ]{0,20}",
        kg in prop::option::of(0..2000u32),
        sets in prop::option::of(1..=20u32),
        reps in prop::option::of(1..=200u32),
        k in 0..7usize,
    ) {
        let mut s = sample_store();
        let x = PlannedExercise { name, kg: kg.map(quarter), sets, reps };
        let mut p = plan(vec![x]);
        p.weekday = Weekday::ALL[k];
        p.name = "Walk".into();
        prop_assert!(s.propose_week(&[p]).is_err());
        prop_assert!(s.open_proposals().unwrap().is_empty());
        prop_assert!(s.are_weights_locked().unwrap());
    }
}

fn quarter(n: u32) -> f64 {
    f64::from(n) / 4.0
}
