mod common;

use common::{day, sample_store, NOW, TODAY};
use strevo_core::claude::*;
use strevo_core::full::{build_full_view, FullView};
use strevo_core::inbox::{new_find, Found};
use strevo_core::planner::Pour;
use strevo_core::store::*;
use strevo_core::Weekday;

fn session(weekday: Weekday, name: &str, detail: &str) -> WorkoutPlan {
    WorkoutPlan {
        weekday,
        name: name.into(),
        detail: detail.into(),
        exercises: Vec::new(),
    }
}

fn see(s: &Store) -> FullView {
    build_full_view(s, day(TODAY), None, NOW).unwrap()
}

fn idea(n: usize) -> Find {
    new_find(Found {
        kind: "idea".into(),
        title: format!("Idea {n}"),
        detail: String::new(),
        link: None,
        due: None,
        hours: None,
        source: CLAUDE.into(),
    })
    .unwrap()
}

#[test]
fn a_week_changes_only_when_accepted() {
    let mut s = sample_store();
    s.propose_week(&[session(Weekday::Mon, "Easy swim", "20 min")])
        .unwrap();
    assert!(s.all::<WorkoutPlan>().unwrap().is_empty());
    let p = see(&s).suggestion.unwrap();
    assert_eq!(p.rows.len(), 7);
    assert_eq!(
        (p.rows[0].before.as_str(), p.rows[0].after.as_str()),
        ("Rest", "Easy swim")
    );
    assert!(p.rows[0].is_changed && !p.rows[1].is_changed);
    s.answer_proposal(&p.id, false).unwrap();
    assert!(s.all::<WorkoutPlan>().unwrap().is_empty());
    assert!(see(&s).suggestion.is_none());
    assert!(s.answer_proposal(&p.id, true).is_err());

    for n in ["Swim", "Row slowly"] {
        s.propose_week(&[session(Weekday::Mon, n, "")]).unwrap();
    }
    let p = see(&s).suggestion.unwrap();
    assert_eq!((p.rows[0].after.as_str(), p.more), ("Row slowly", 1));
    s.answer_proposal(&p.id, true).unwrap();
    assert_eq!(s.all::<WorkoutPlan>().unwrap()[0].name, "Row slowly");
    assert!(s.open_proposals().unwrap().is_empty());
}

#[test]
fn lifting_is_refused_while_locked() {
    let mut s = sample_store();
    for (a, b) in [
        ("Strength, 30 min", ""),
        ("Upper body", "Bench press 3x10"),
        ("GYM", "Dumbbell-rows"),
        ("Easy", "goblet SQUATS"),
        ("Leg day", ""),
        ("Circuit", "Push, pull, legs, core"),
        ("Carry", "two 10kg bags"),
    ] {
        let e = s
            .propose_week(&[
                session(Weekday::Tue, "Walk", ""),
                session(Weekday::Mon, a, b),
            ])
            .unwrap_err();
        assert!(e.to_string().starts_with("Weights are locked"), "{a}");
    }
    assert!(s.open_proposals().unwrap().is_empty());
    s.propose_week(&[session(
        Weekday::Mon,
        "Easy run",
        "Push the pace at the end",
    )])
    .unwrap();
}

#[test]
fn locking_again_stops_an_old_suggestion() {
    let mut s = sample_store();
    s.set_flag(WEIGHTS_OPEN, true, false).unwrap();
    s.propose_week(&[session(Weekday::Mon, "Strength", "Light")])
        .unwrap();
    let p = see(&s).suggestion.unwrap();
    s.set_flag(WEIGHTS_OPEN, false, false).unwrap();
    assert!(s.answer_proposal(&p.id, true).is_err());
    assert!(s.all::<WorkoutPlan>().unwrap().is_empty());
}

#[test]
fn odd_weeks_are_refused() {
    let mut s = sample_store();
    let walk = session(Weekday::Mon, "Walk", "");
    for l in [
        vec![],
        vec![walk.clone(); 2],
        vec![walk.clone(); 8],
        vec![session(Weekday::Mon, "", "")],
        vec![session(Weekday::Mon, &"x".repeat(201), "")],
        vec![session(Weekday::Mon, "Walk", &"x".repeat(201))],
        vec![session(Weekday::Mon, "Walk\u{202e}", "")],
        vec![session(Weekday::Mon, "Walk\nthen", "")],
    ] {
        assert!(s.propose_week(&l).is_err(), "{l:?}");
    }
    let mut empty = Store::open_in_memory().unwrap();
    assert!(empty.propose_week(&[walk]).is_err());
}

#[test]
fn twenty_open_suggestions_is_the_most() {
    let mut s = sample_store();
    for n in 0..19 {
        assert_eq!(s.propose_find(day(TODAY), &idea(n)).unwrap(), Kept::New);
    }
    assert_eq!(s.propose_find(day(TODAY), &idea(0)).unwrap(), Kept::Waiting);
    s.propose_week(&[session(Weekday::Mon, "Walk", "")])
        .unwrap();
    assert!(s.propose_find(day(TODAY), &idea(20)).is_err());
    assert!(s
        .propose_week(&[session(Weekday::Mon, "Walk", "")])
        .is_err());
    let id = idea(0).id;
    s.park_find(day(TODAY), &id).unwrap();
    assert!(s.all::<Idea>().unwrap().iter().any(is_first_idea));
    assert_eq!(s.propose_find(day(TODAY), &idea(0)).unwrap(), Kept::Added);
    s.hide_find(&idea(1).id).unwrap();
    assert_eq!(s.propose_find(day(TODAY), &idea(1)).unwrap(), Kept::Hidden);
}

fn is_first_idea(i: &Idea) -> bool {
    i.name == "Idea 0"
}

#[test]
fn reports_say_what_is_left() {
    let mut s = sample_store();
    let d = day(TODAY);
    let before = report_today(&s, d, NOW).unwrap();
    assert!(before.done.is_empty());
    s.pour(d, d, "code", Pour::Full).unwrap();
    s.pour(d, d, "wrk", Pour::Full).unwrap();
    let r = report_today(&s, d, NOW).unwrap();
    assert_eq!(r.done.len(), 2);
    assert_eq!(r.left.len(), before.left.len() - 2);
    assert!(r.poured_ml > 0 && r.poured_ml < r.total_ml);
    let w = report_week(&s, d, NOW).unwrap();
    assert_eq!(w.days.len(), 7);
    let w = report_workouts(&s, d, NOW).unwrap();
    assert!(w.weights_locked && !w.rule.is_empty());
    assert_eq!((w.plan.len(), w.logs.len()), (7, 1));
}

#[test]
fn a_broken_suggestion_from_outside_is_not_saved() {
    let mut s = sample_store();
    for (kind, json) in [
        ("other", "[]"),
        (WORKOUT_WEEK, "[]"),
        (WORKOUT_WEEK, "nope"),
        (WORKOUT_WEEK, r#"[{"weekday":"mon","name":"","detail":""}]"#),
    ] {
        let p = Proposal {
            id: new_id(),
            kind: kind.into(),
            json: json.into(),
            state: ProposalState::Open,
        };
        assert!(s.save(&p).is_err(), "{json}");
    }
}
