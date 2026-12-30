mod common;

use chrono::NaiveDate;
use common::{day, sample_store, NOW, TODAY};
use strevo_core::glance::{build_glance, Glance};
use strevo_core::minute_of_day;
use strevo_core::nudge::{is_nudge_due, Facts, NudgeState, Presence, Stage};
use strevo_core::planner::Pour;
use strevo_core::store::{DeadlineDraft, FocusResult, Store};
use strevo_core::Moment;

const LOGIN: i64 = 9 * 60;

fn at(minute: i64) -> Facts {
    Facts {
        now: moment(minute),
        minute,
        arrived: moment(LOGIN),
        delay: 10,
        classes_end: None,
        has_work: true,
        is_held: false,
    }
}

fn moment(minute: i64) -> Moment {
    Moment::from_millis(minute * 60_000)
}

fn run_day(s: &mut NudgeState, from: i64, to: i64, f: Facts) -> Vec<i64> {
    let mut r = Vec::new();
    for m in from..to {
        let x = Facts {
            now: moment(m),
            minute: m,
            ..f
        };
        if is_nudge_due(s, &x) {
            s.show(moment(m));
            r.push(m);
        }
    }
    r
}

fn fresh() -> NudgeState {
    NudgeState::new(day(TODAY))
}

#[test]
fn an_ignored_nudge_comes_once_more_in_the_evening() {
    let mut s = fresh();
    let r = run_day(&mut s, LOGIN, 27 * 60, at(LOGIN));
    assert_eq!(r, [LOGIN + 10, 18 * 60]);
    assert_eq!(s.stage, Stage::Silent);
}

#[test]
fn the_delay_is_the_chosen_one() {
    for delay in [5, 10, 15] {
        let f = Facts { delay, ..at(LOGIN) };
        let r = run_day(&mut fresh(), LOGIN, 12 * 60, f);
        assert_eq!(r, [LOGIN + i64::from(delay)]);
    }
}

#[test]
fn the_evening_waits_for_the_last_class() {
    let f = Facts {
        classes_end: Some(19 * 60 + 20),
        ..at(LOGIN)
    };
    let r = run_day(&mut fresh(), LOGIN, 24 * 60, f);
    assert_eq!(r, [LOGIN + 10, 19 * 60 + 20]);
}

#[test]
fn a_late_login_keeps_the_two_apart() {
    let f = Facts {
        arrived: moment(17 * 60 + 50),
        ..at(LOGIN)
    };
    let r = run_day(&mut fresh(), 17 * 60 + 50, 27 * 60, f);
    assert_eq!(r, [18 * 60, 20 * 60]);
    let f = Facts {
        arrived: moment(22 * 60),
        ..at(LOGIN)
    };
    let r = run_day(&mut fresh(), 22 * 60, 27 * 60, f);
    assert_eq!(r, [22 * 60 + 10]);
}

#[test]
fn a_held_nudge_comes_when_the_screen_is_free() {
    let mut s = fresh();
    let f = Facts {
        is_held: true,
        ..at(LOGIN)
    };
    assert!(run_day(&mut s, LOGIN, 11 * 60, f).is_empty());
    assert_eq!(run_day(&mut s, 11 * 60, 12 * 60, at(LOGIN)), [11 * 60]);
}

#[test]
fn a_full_day_and_a_pause_are_silent() {
    let f = Facts {
        has_work: false,
        ..at(LOGIN)
    };
    assert!(run_day(&mut fresh(), LOGIN, 27 * 60, f).is_empty());
    let mut s = fresh();
    s.paused = true;
    assert!(run_day(&mut s, LOGIN, 27 * 60, at(LOGIN)).is_empty());
}

#[test]
fn a_snooze_comes_back_and_then_the_evening_still_does() {
    let mut s = fresh();
    assert_eq!(run_day(&mut s, LOGIN, LOGIN + 11, at(LOGIN)), [LOGIN + 10]);
    s.snooze(moment(LOGIN + 11));
    let r = run_day(&mut s, LOGIN + 11, 27 * 60, at(LOGIN));
    assert_eq!(r, [LOGIN + 41, 18 * 60]);
}

#[test]
fn a_snoozed_evening_nudge_is_the_last_one() {
    let mut s = fresh();
    run_day(&mut s, LOGIN, 18 * 60 + 1, at(LOGIN));
    s.snooze(moment(18 * 60 + 1));
    let r = run_day(&mut s, 18 * 60 + 1, 27 * 60, at(LOGIN));
    assert_eq!(r, [18 * 60 + 31]);
}

#[test]
fn starting_makes_the_day_silent() {
    let mut s = fresh();
    run_day(&mut s, LOGIN, LOGIN + 11, at(LOGIN));
    s.answer();
    assert!(run_day(&mut s, LOGIN + 11, 27 * 60, at(LOGIN)).is_empty());
}

#[test]
fn working_past_three_is_not_a_new_login() {
    let f = Facts {
        arrived: moment(60),
        ..at(LOGIN)
    };
    assert!(run_day(&mut fresh(), 3 * 60, 9 * 60, f).is_empty());
}

#[test]
fn coming_back_counts_as_a_login() {
    let mut p = Presence::new(moment(0));
    p.see(moment(29));
    assert_eq!(p.arrived, moment(0));
    assert!(!p.is_away(moment(33)));
    assert!(p.is_away(moment(34)));
    p.see(moment(29));
    p.see(moment(500));
    assert_eq!(p.arrived, moment(500));
}

#[test]
fn minutes_run_on_past_midnight() {
    let d = NaiveDate::from_ymd_opt(2030, 1, 2).unwrap();
    assert_eq!(
        minute_of_day(d.and_hms_opt(2, 59, 0).unwrap()),
        26 * 60 + 59
    );
    assert_eq!(minute_of_day(d.and_hms_opt(3, 0, 0).unwrap()), 180);
}

fn glance(s: &Store) -> Glance {
    build_glance(s, day(TODAY), NOW).unwrap()
}

#[test]
fn the_glance_names_what_is_open() {
    let mut s = sample_store();
    let x = DeadlineDraft {
        id: None,
        kind: "Quiz".into(),
        name: "Optics".into(),
        due: day("2030-09-05"),
        minutes: 60,
    };
    s.save_deadline(day(TODAY), &x).unwrap();
    let g = glance(&s);
    assert!(g.is_ready);
    assert_eq!(g.title, "Hi Sam, we have work to do");
    assert_eq!(g.lines[0].name, "Quiz, Optics");
    assert_eq!(g.lines[0].due.as_deref(), Some("Due Thu 5 Sep"));
    assert_eq!(g.lines[1].due, None);
    assert!(g.text.starts_with("Quiz, "), "{}", g.text);
    assert!(g.text.ends_with("Ready for the first one?"), "{}", g.text);
    assert_eq!((g.poured, g.level), (0, 0));
}

#[test]
fn the_level_is_full_only_on_a_full_day() {
    let mut s = sample_store();
    let mut last = 0;
    while let Some(id) = glance(&s).first {
        s.pour(day(TODAY), day(TODAY), &id, Pour::Full).unwrap();
        let g = glance(&s);
        assert!(g.level >= last && g.level.is_multiple_of(25));
        assert_eq!(g.level == 100, g.is_full);
        assert!(g.level * g.total <= g.poured * 100);
        last = g.level;
    }
    let g = glance(&s);
    assert!(g.is_full && g.lines.is_empty() && g.text.is_empty());
}

#[test]
fn a_running_focus_is_an_alarm_until_it_ends() {
    let mut s = sample_store();
    s.start_focus(day(TODAY), NOW, "code", 25, None).unwrap();
    let l = glance(&s).alarms;
    assert_eq!(l.len(), 1);
    assert_eq!(l[0].ends, NOW.plus_minutes(25));
    let id = l[0].id.clone();
    s.end_focus(day(TODAY), NOW, &id, FocusResult::Left)
        .unwrap();
    assert!(glance(&s).alarms.is_empty());
}

#[test]
fn the_colour_stays_on_this_computer() {
    let mut s = sample_store();
    assert_eq!(s.colour().unwrap(), "amber");
    s.set_colour("rose").unwrap();
    assert_eq!(s.colour().unwrap(), "rose");
    assert!(s.set_colour("purple").is_err());
    assert_eq!(s.colour().unwrap(), "rose");
    let x = s.export(day(TODAY)).unwrap();
    assert!(!serde_json::to_string(&x).unwrap().contains("colour"));
}

#[test]
fn nudge_settings_stay_on_this_computer() {
    let mut s = sample_store();
    assert_eq!(s.nudge_minutes().unwrap(), 10);
    s.set_nudge_minutes(5).unwrap();
    assert_eq!(s.nudge_minutes().unwrap(), 5);
    assert!(s.set_nudge_minutes(7).is_err());
    let mut n = s.nudge_state(day(TODAY)).unwrap();
    n.paused = true;
    s.save_nudge_state(&n).unwrap();
    assert!(s.nudge_state(day(TODAY)).unwrap().paused);
    assert!(!s.nudge_state(day(TODAY).plus(1)).unwrap().paused);
    let x = s.export(day(TODAY)).unwrap();
    assert!(!serde_json::to_string(&x).unwrap().contains("nudge_"));
}
