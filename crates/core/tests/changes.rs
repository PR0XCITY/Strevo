mod common;

use common::{day, same_fixture, sample_file, sample_store, NOW, TODAY};
use std::collections::BTreeMap;
use strevo_core::full::{build_full_view, FullView, HabitView};
use strevo_core::planner::{day_fill, CustomTask, Log, Pour, TaskEdit, TaskState, When};
use strevo_core::store::*;
use strevo_core::Day;

fn see(s: &Store, today: Day, d: Day) -> FullView {
    build_full_view(s, today, Some(d), NOW).unwrap()
}

fn see_today(s: &Store) -> FullView {
    see(s, day(TODAY), day(TODAY))
}

fn ids(v: &FullView) -> Vec<&str> {
    let mut r = Vec::new();
    for t in &v.view.day.tasks {
        r.push(t.id.as_str());
    }
    r
}

fn skipped(v: &FullView) -> Vec<&str> {
    let mut r = Vec::new();
    for t in &v.plan.skipped {
        r.push(t.id.as_str());
    }
    r
}

fn habit<'a>(v: &'a FullView, key: &str) -> &'a HabitView {
    for h in v.plan.habits.iter().chain(&v.plan.removed) {
        if h.form.key == key {
            return h;
        }
    }
    panic!("no {key}");
}

fn pour(s: &mut Store, d: Day, l: &[&str]) {
    for id in l {
        s.pour(d, d, id, Pour::Full).unwrap();
    }
}

fn import_again(s: &mut Store, d: Day) {
    s.import_profile(&sample_file(), &BTreeMap::new(), d)
        .unwrap();
}

fn add_deadline(s: &mut Store, d: Day, due: &str, minutes: u32) {
    let x = DeadlineDraft {
        id: None,
        kind: "Project".into(),
        name: "Physics".into(),
        due: day(due),
        minutes,
    };
    s.save_deadline(d, &x).unwrap();
}

fn own_task(id: &str, when: When, date: Option<Day>) -> CustomTask {
    CustomTask {
        id: id.into(),
        name: "Water plants".into(),
        ml: 10,
        minutes: 10,
        when,
        date,
    }
}

#[test]
fn not_today_hides_one_date_and_can_be_undone() {
    let mut s = sample_store();
    let d = day(TODAY);
    assert_eq!(ids(&see_today(&s)), ["course", "code", "rev", "wrk"]);
    s.skip_task(d, d, "code").unwrap();
    let v = see_today(&s);
    assert_eq!(ids(&v), ["course", "rev", "wrk"]);
    assert_eq!(skipped(&v), ["code"]);
    assert_eq!(v.plan.skipped[0].name, "One coding problem");
    let n = d.plus(1);
    assert!(ids(&see(&s, n, n)).contains(&"code"));
    s.bring_back_task(d, d, "code").unwrap();
    let v = see_today(&s);
    assert_eq!(ids(&v), ["course", "code", "rev", "wrk"]);
    assert_eq!(v.view.day.total, 100);
}

#[test]
fn only_the_first_skip_leaves_the_total() {
    let mut s = sample_store();
    let d = day(TODAY);
    s.skip_task(d, d, "rev").unwrap();
    let v = see_today(&s);
    assert_eq!((v.view.day.total, v.plan.skip_note), (80, None));
    s.skip_task(d, d, "code").unwrap();
    let v = see_today(&s);
    assert_eq!(v.view.day.total, 80);
    assert!(v.plan.skip_note.unwrap().contains("30 ml still count"));
    pour(&mut s, d, &["course", "wrk"]);
    let v = see_today(&s);
    assert_eq!((v.view.day.poured, v.view.day.is_full), (50, false));
    assert_eq!(v.view.day.cost, "Nothing else is open on this day.");
    s.bring_back_task(d, d, "rev").unwrap();
    assert_eq!(see_today(&s).view.day.total, 70);
}

#[test]
fn a_day_with_everything_skipped_is_never_full() {
    let mut s = sample_store();
    let d = day(TODAY);
    for id in ["course", "code", "rev", "wrk"] {
        s.skip_task(d, d, id).unwrap();
    }
    let v = see_today(&s);
    assert!(v.view.day.tasks.is_empty() && !v.view.day.is_full);
    assert!(s.claim_reward(d, NOW, d, Tier::Day).is_err());

    let mut s = sample_store();
    for id in ["course", "code", "rev"] {
        s.set_task_state(d, id, TaskState::Off).unwrap();
    }
    s.skip_task(d, d, "wrk").unwrap();
    let v = see_today(&s);
    assert_eq!((v.view.day.total, v.view.day.is_full), (0, false));
}

#[test]
fn one_skip_and_the_rest_done_is_a_full_day_forever() {
    let mut s = sample_store();
    let d = day(TODAY);
    pour(&mut s, d, &["course", "code", "wrk"]);
    s.skip_task(d, d, "rev").unwrap();
    assert!(see_today(&s).view.day.is_full);
    let n = d.plus(1);
    let v = see(&s, n, d);
    assert!(v.view.day.is_full);
    assert_eq!((v.view.day.poured, v.view.day.total), (80, 80));
    assert_eq!(skipped(&v), ["rev"]);
    assert!(!v.plan.can_bring_back && v.plan.menus.is_empty());
    assert!(s.bring_back_task(n, d, "rev").is_err());
    assert!(s.skip_task(n, d, "wrk").is_err());
}

#[test]
fn poured_tasks_deadlines_and_papers_cannot_be_skipped() {
    let mut s = sample_store();
    let d = day(TODAY);
    s.pour(d, d, "code", Pour::Half).unwrap();
    assert!(s.skip_task(d, d, "code").is_err());
    assert!(s.skip_task(d, d, "nothing").is_err());
    add_deadline(&mut s, d, "2030-09-06", 180);
    let v = see_today(&s);
    let q = v.view.day.tasks[0].id.clone();
    assert!(q.starts_with("dl") && !v.plan.menus.contains_key(&q));
    assert!(s.skip_task(d, d, &q).is_err());
    assert!(!v.plan.menus["code"].can_skip);
    let x = day("2030-10-15");
    assert!(s.skip_task(d, x, "ppr").is_err());
    let v = see(&s, d, x);
    assert!(!v.plan.menus.contains_key("ppr"));
    assert!(v.plan.menus["rev"].can_skip && v.plan.menus["rev"].form.is_some());
}

#[test]
fn a_workout_can_be_skipped_but_not_changed_here() {
    let mut s = sample_store();
    let d = day(TODAY);
    let v = see_today(&s);
    assert!(v.plan.menus["wrk"].can_skip && v.plan.menus["wrk"].form.is_none());
    assert!(s.set_task_state(d, "wrk", TaskState::Removed).is_err());
    assert!(s.edit_task(d, "wrk", &TaskEdit::default()).is_err());
    s.skip_task(d, d, "wrk").unwrap();
    let v = see_today(&s).view.workout.unwrap();
    assert!(v.sessions[1].is_rest && !v.sessions[3].is_rest);
}

#[test]
fn skipped_time_goes_to_deadlines() {
    let mut s = sample_store();
    let d = day(TODAY);
    add_deadline(&mut s, d, "2030-09-04", 420);
    let v = see_today(&s);
    assert!(v.view.day.drop_line.is_some());
    s.skip_task(d, d, "course").unwrap();
    let v = see_today(&s);
    assert!(v.view.day.drop_line.is_none());
    assert_eq!(v.view.day.due[0].short, None);
}

#[test]
fn skipped_and_removed_tasks_are_not_missed() {
    let mut s = sample_store();
    let m = day("2030-09-02");
    let e = m.plus(6);
    for k in 0..5 {
        let d = m.plus(k);
        s.pour(d, d, "course", Pour::Full).unwrap();
        s.skip_task(d, d, "code").unwrap();
        if k == 1 {
            s.set_task_state(d, "rev", TaskState::Removed).unwrap();
        }
    }
    s.pour(e.plus(-1), e.plus(-1), "course", Pour::Full)
        .unwrap();
    let l = see(&s, e, e).view.review.skipped;
    assert!(!l.contains("coding") && !l.contains("Review"), "{l}");
}

#[test]
fn a_skipped_part_is_asked_for_later() {
    let mut s = sample_store();
    let d = day(TODAY);
    let n = d.plus(1);
    assert_eq!(see(&s, d, n).view.day.tasks[0].name, "Online course 1.4");
    s.skip_task(d, d, "course").unwrap();
    assert_eq!(see(&s, d, n).view.day.tasks[0].name, "Online course 1.3");
    assert_eq!(see(&s, d, n).view.goals[0].value, "2 of 12");
}

#[test]
fn an_edit_starts_today_and_leaves_past_days() {
    let mut s = sample_store();
    let (y, d) = (day("2030-09-02"), day(TODAY));
    pour(&mut s, y, &["code"]);
    let e = TaskEdit {
        name: Some(" Two problems ".into()),
        detail: Some("Graphs".into()),
        ml: Some(40),
        minutes: Some(90),
    };
    s.edit_task(d, "code", &e).unwrap();
    let t = &see_today(&s).view.day.tasks[1];
    assert_eq!(
        (t.name.as_str(), t.detail.as_str(), t.ml),
        ("Two problems", "Graphs", 40)
    );
    let v = see(&s, d, y);
    assert!(v.view.day.tasks.iter().any(is_old_problem));
    assert_eq!(v.view.day.poured, 30);
    let n = d.plus(1);
    let e = TaskEdit {
        ml: Some(20),
        ..TaskEdit::default()
    };
    s.edit_task(n, "code", &e).unwrap();
    assert_eq!(see(&s, n, d).view.day.tasks[1].ml, 40);
    let t = &see(&s, n, n).view.day.tasks[1];
    assert_eq!((t.name.as_str(), t.ml), ("Two problems", 20));
}

fn is_old_problem(t: &strevo_core::view::TaskView) -> bool {
    t.name == "One coding problem" && t.ml == 30
}

#[test]
fn an_edit_after_pouring_keeps_the_day_full() {
    let mut s = sample_store();
    let d = day(TODAY);
    pour(&mut s, d, &["course", "code", "rev", "wrk"]);
    let e = TaskEdit {
        ml: Some(10),
        ..TaskEdit::default()
    };
    s.edit_task(d, "code", &e).unwrap();
    assert!(see_today(&s).view.day.is_full);
    let v = see(&s, d.plus(1), d);
    assert!(v.view.day.is_full);
    assert_eq!((v.view.day.poured, v.view.day.total), (80, 80));
}

#[test]
fn a_series_keeps_its_parts_and_its_own_line() {
    let mut s = sample_store();
    let d = day(TODAY);
    let f = habit(&see_today(&s), "course").form.clone();
    assert_eq!((f.name.as_str(), f.tail.as_str()), ("Online course", "1.3"));
    assert!(f.writes_detail && f.detail.is_empty());
    assert_eq!(
        f.removal,
        "Online course has 10 parts left, due 15 Sep, and will stop from today on."
    );
    let e = TaskEdit {
        name: Some("Rust course".into()),
        ..TaskEdit::default()
    };
    s.edit_task(d, "course", &e).unwrap();
    let t = &see_today(&s).view.day.tasks[0];
    assert_eq!(t.name, "Rust course 1.3");
    assert!(t.detail.contains("due 15 Sep"));
    let v = see(&s, day("2030-09-07"), day("2030-09-07"));
    assert_eq!(v.view.day.tasks[0].name, "Rust course 1.3 and 1.4");
}

#[test]
fn wrong_edits_are_refused() {
    let mut s = sample_store();
    let d = day(TODAY);
    for e in [
        TaskEdit {
            name: Some("  ".into()),
            ..TaskEdit::default()
        },
        TaskEdit {
            name: Some("x".repeat(201)),
            ..TaskEdit::default()
        },
        TaskEdit {
            detail: Some("x".repeat(201)),
            ..TaskEdit::default()
        },
        TaskEdit {
            ml: Some(0),
            ..TaskEdit::default()
        },
        TaskEdit {
            ml: Some(101),
            ..TaskEdit::default()
        },
        TaskEdit {
            minutes: Some(601),
            ..TaskEdit::default()
        },
    ] {
        assert!(s.edit_task(d, "code", &e).is_err());
    }
    assert!(s.edit_task(d, "nothing", &TaskEdit::default()).is_err());
}

#[test]
fn removed_stops_today_keeps_logs_and_comes_back() {
    let mut s = sample_store();
    let (y, d) = (day("2030-09-02"), day(TODAY));
    pour(&mut s, y, &["code"]);
    s.set_task_state(d, "code", TaskState::Removed).unwrap();
    let v = see_today(&s);
    assert!(!ids(&v).contains(&"code"));
    assert_eq!(v.plan.removed[0].name, "One coding problem");
    let v = see(&s, d, y);
    assert!(ids(&v).contains(&"code") && v.view.day.poured == 30);
    assert_eq!(s.all::<Log>().unwrap().len(), 1);
    let n = d.plus(2);
    s.set_task_state(n, "code", TaskState::On).unwrap();
    assert!(ids(&see(&s, n, n)).contains(&"code"));
    assert!(!ids(&see(&s, n, d)).contains(&"code"));
}

#[test]
fn removing_a_poured_task_keeps_it_for_today() {
    let mut s = sample_store();
    let d = day(TODAY);
    pour(&mut s, d, &["code"]);
    let l = habit(&see_today(&s), "code").form.removal.clone();
    assert!(l.contains("from tomorrow on"), "{l}");
    s.set_task_state(d, "code", TaskState::Removed).unwrap();
    let v = see_today(&s);
    assert!(ids(&v).contains(&"code") && v.view.day.poured == 30);
    assert!(!ids(&see(&s, d, d.plus(1))).contains(&"code"));
}

#[test]
fn switching_a_habit_off_takes_its_exam_version_too() {
    let mut s = sample_store();
    let (d, x) = (day(TODAY), day("2030-10-15"));
    assert!(ids(&see(&s, d, x)).contains(&"codemin"));
    s.set_task_state(d, "code", TaskState::Off).unwrap();
    let v = see(&s, d, x);
    assert!(!ids(&v).contains(&"codemin"));
    assert!(!habit(&v, "code").is_on);
    s.set_task_state(d, "code", TaskState::On).unwrap();
    s.set_task_state(d, "code:exam", TaskState::Removed)
        .unwrap();
    assert!(!ids(&see(&s, d, x)).contains(&"codemin"));
    assert!(ids(&see_today(&s)).contains(&"code"));
}

#[test]
fn habits_with_seasons_change_on_their_own() {
    let mut s = sample_store();
    let d = day(TODAY);
    s.set_task_state(d, "proj", TaskState::Removed).unwrap();
    assert!(!ids(&see(&s, d, day("2030-09-08"))).contains(&"proj"));
    assert!(ids(&see(&s, d, day("2030-12-22"))).contains(&"proj"));
}

#[test]
fn own_tasks_can_be_changed_and_leave_like_the_rest() {
    let mut s = sample_store();
    let d = day(TODAY);
    s.save(&own_task("own", When::EveryDay, None)).unwrap();
    s.save(&own_task("once", When::JustThisDay, Some(d.plus(1))))
        .unwrap();
    s.save(&own_task("old", When::JustThisDay, Some(d.plus(-1))))
        .unwrap();
    let v = see_today(&s);
    assert_eq!(habit(&v, "own").detail, "10 ml, 10 min");
    assert_eq!(v.view.added.len(), 1);
    let f = &see(&s, d, d.plus(1)).plan.menus["once"];
    let l = &f.form.as_ref().unwrap().removal;
    assert_eq!(l, "Water plants will leave Wed 4 Sep.");
    s.set_task_state(d, "once", TaskState::Removed).unwrap();
    s.set_task_state(d, "own", TaskState::Removed).unwrap();
    let v = see_today(&s);
    assert!(v.view.added.is_empty() && v.plan.removed.len() == 2);
    assert_eq!(s.all::<CustomTask>().unwrap().len(), 3);
}

#[test]
fn a_second_import_keeps_every_change() {
    let mut s = sample_store();
    let d = day(TODAY);
    let e = TaskEdit {
        name: Some("Two problems".into()),
        ..TaskEdit::default()
    };
    s.edit_task(d, "code", &e).unwrap();
    s.set_task_state(d, "rev", TaskState::Removed).unwrap();
    s.skip_task(d, d, "wrk").unwrap();
    import_again(&mut s, d);
    let v = see_today(&s);
    assert_eq!(ids(&v), ["course", "code"]);
    assert_eq!(v.view.day.tasks[1].name, "Two problems");
    assert_eq!((skipped(&v), v.plan.removed.len()), (vec!["wrk"], 1));
}

#[test]
fn an_export_carries_every_change() {
    let mut a = sample_store();
    let d = day(TODAY);
    a.set_task_state(d, "rev", TaskState::Removed).unwrap();
    a.skip_task(d, d, "wrk").unwrap();
    a.skip_task(d, d, "code").unwrap();
    let e = a.export(d).unwrap();
    let mut b = Store::open_in_memory().unwrap();
    b.restore(&read_export(e.as_bytes()).unwrap()).unwrap();
    let v = see_today(&b);
    assert_eq!(
        (ids(&v), skipped(&v)),
        (vec!["course"], vec!["wrk", "code"])
    );
    assert_eq!(v.view.day.total, 60);
    let i = b.planner_input(d).unwrap();
    assert_eq!(day_fill(&i, d).total, 60);
}

#[test]
fn plan_menu_fixture_is_current() {
    let mut s = sample_store();
    let d = day(TODAY);
    s.pour(d, d, "course", Pour::Full).unwrap();
    same_fixture("plan-menu.json", &see_today(&s).plan);
}
