mod common;

use common::{day, root, NOW, TODAY};
use strevo_core::planner::Pour;
use strevo_core::remind::list_reminders;
use strevo_core::store::{DeadlineDraft, Store, SETUP_DONE};
use strevo_core::sync::{status_line, Side};
use strevo_core::view::build_view;
use strevo_core::Moment;

fn ready_store() -> Store {
    let mut s = Store::open_in_memory().unwrap();
    let b = std::fs::read(root().join("tests/fixtures/profile.json")).unwrap();
    s.import_profile(&b, &Default::default(), day(TODAY))
        .unwrap();
    s.set_flag(SETUP_DONE, true, false).unwrap();
    s
}

fn morning() -> Moment {
    day(TODAY).moment_at(8 * 60)
}

#[test]
fn one_reminder_a_day_at_the_chosen_time() {
    let mut s = ready_store();
    s.set_reminder("Morning").unwrap();
    let l = list_reminders(&s, day(TODAY), morning()).unwrap();
    let mut n = 0;
    for r in &l {
        n += usize::from(r.id == format!("day {TODAY}"));
    }
    assert_eq!(n, 1);
    assert_eq!(l[0].at, day(TODAY).moment_at(9 * 60).millis());
    assert!(l[0].title.ends_with("we have work to do"));
    let late = day(TODAY).moment_at(10 * 60);
    let l = list_reminders(&s, day(TODAY), late).unwrap();
    assert_ne!(l[0].id, format!("day {TODAY}"));
    s.set_reminder("Off").unwrap();
    assert!(list_reminders(&s, day(TODAY), morning())
        .unwrap()
        .is_empty());
    assert!(s.set_reminder("Midnight").is_err());
}

#[test]
fn a_full_day_and_an_unfinished_setup_stay_silent() {
    let mut s = ready_store();
    for t in build_view(&s, day(TODAY), None, NOW).unwrap().day.tasks {
        s.pour(day(TODAY), day(TODAY), &t.id, Pour::Full).unwrap();
    }
    let l = list_reminders(&s, day(TODAY), morning()).unwrap();
    assert_ne!(l[0].id, format!("day {TODAY}"));
    s.set_flag(SETUP_DONE, false, false).unwrap();
    assert!(list_reminders(&s, day(TODAY), morning())
        .unwrap()
        .is_empty());
}

#[test]
fn a_deadline_reminds_the_evening_before() {
    let mut s = ready_store();
    s.set_reminder("Off").unwrap();
    let d = DeadlineDraft {
        id: None,
        kind: "Errand".into(),
        name: "Send the form".into(),
        due: day(TODAY).plus(3),
        minutes: 60,
    };
    s.save_deadline(day(TODAY), &d).unwrap();
    let l = list_reminders(&s, day(TODAY), morning()).unwrap();
    assert_eq!(l.len(), 1, "{l:?}");
    assert_eq!(l[0].at, day(TODAY).plus(2).moment_at(19 * 60).millis());
    assert!(l[0].title.contains("Send the form"));
    assert!(l[0].title.ends_with("is due tomorrow"));
}

#[test]
fn the_status_line_counts_logs() {
    let mut s = ready_store();
    let none = Default::default();
    let line = |s: &Store, x: &_, y, z| status_line(s, Side::Phone, x, y, z).unwrap();
    assert_eq!(line(&s, &none, false, None), "Waiting for your PC");
    let l = build_view(&s, day(TODAY), None, NOW).unwrap().day.tasks;
    s.pour(day(TODAY), day(TODAY), &l[0].id, Pour::Full)
        .unwrap();
    assert_eq!(line(&s, &none, true, None), "1 log waiting for your PC");
    s.pour(day(TODAY), day(TODAY), &l[1].id, Pour::Full)
        .unwrap();
    assert_eq!(
        line(&s, &none, true, Some("x")),
        "2 logs waiting for your PC"
    );
    let all = s.seen().unwrap();
    assert_eq!(line(&s, &all, true, None), "Synced with your PC");
    assert_eq!(line(&s, &all, true, Some("Try")), "Try");
}
