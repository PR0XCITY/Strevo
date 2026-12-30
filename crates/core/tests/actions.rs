mod common;

use common::{day, sample_file, sample_store, NOW, TODAY};
use std::collections::BTreeMap;
use strevo_core::planner::{Fit, Level, Log, LogSource, Pour};
use strevo_core::store::*;
use strevo_core::view::{build_view, DueTone, View};
use strevo_core::{Day, Moment};

fn after(m: u32) -> Moment {
    NOW.plus_minutes(m)
}

fn view_at(s: &Store, today: Day, d: Day, now: Moment) -> View {
    build_view(s, today, Some(d), now).unwrap()
}

fn view_now(s: &Store) -> View {
    view_at(s, day(TODAY), day(TODAY), NOW)
}

fn begin(s: &mut Store, id: &str, m: u32) -> String {
    s.start_focus(day(TODAY), NOW, id, m, None).unwrap();
    view_now(s).focus.unwrap().id
}

fn fill_day(s: &mut Store, d: Day) {
    for t in view_at(s, d, d, NOW).day.tasks {
        s.pour(d, d, &t.id, Pour::Full).unwrap();
    }
}

fn draft(name: &str, due: &str, minutes: u32) -> DeadlineDraft {
    DeadlineDraft {
        id: None,
        kind: "Project".into(),
        name: name.into(),
        due: day(due),
        minutes,
    }
}

fn level_store() -> Store {
    let mut s = Store::open_in_memory().unwrap();
    let f = String::from_utf8(sample_file()).unwrap();
    let f = f.replace(
        "\"kind\": \"daily\"",
        "\"kind\": \"daily\", \"focus\": \"levels\"",
    );
    s.import_profile(f.as_bytes(), &BTreeMap::new(), day(TODAY))
        .unwrap();
    s
}

#[test]
fn a_focus_ends_on_the_clock_even_after_sleep() {
    let mut s = sample_store();
    let d = day(TODAY);
    let k = begin(&mut s, "code", 40);
    for m in [0, 1, 39, 41, 300] {
        let f = view_at(&s, d, d, after(m)).focus.unwrap();
        assert_eq!(
            (f.started, f.half_at, f.ends),
            (NOW.millis(), after(20).millis(), after(40).millis())
        );
    }
    s.end_focus(d, after(300), &k, FocusResult::Half).unwrap();
    let l = s.all::<Log>().unwrap();
    assert_eq!((l[0].value, l[0].source), (Pour::Half, LogSource::Focus));
    assert!(view_now(&s).focus.is_none());
}

#[test]
fn a_focus_survives_closing_the_app() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("strevo.db");
    let mut s = Store::open(&p).unwrap();
    s.import_profile(&sample_file(), &BTreeMap::new(), day(TODAY))
        .unwrap();
    let k = begin(&mut s, "code", 25);
    drop(s);
    let s = Store::open(&p).unwrap();
    let f = view_now(&s).focus.unwrap();
    assert_eq!((f.id, f.ends), (k, after(25).millis()));
}

#[test]
fn half_unlocks_exactly_at_half_the_time() {
    let mut s = sample_store();
    let d = day(TODAY);
    let k = begin(&mut s, "code", 25);
    let h = NOW.millis() + 750_000;
    let early = Moment::from_millis(h - 1);
    assert!(s.end_focus(d, early, &k, FocusResult::Half).is_err());
    let back = Moment::from_millis(NOW.millis() - 9_000_000);
    assert!(s.end_focus(d, back, &k, FocusResult::Half).is_err());
    assert!(s.all::<Log>().unwrap().is_empty());
    s.end_focus(d, Moment::from_millis(h), &k, FocusResult::Half)
        .unwrap();
    assert_eq!(view_now(&s).day.poured, 15);
}

#[test]
fn a_focus_ends_once_and_leaving_changes_nothing() {
    let mut s = sample_store();
    let d = day(TODAY);
    let k = begin(&mut s, "code", 25);
    s.end_focus(d, after(20), &k, FocusResult::Left).unwrap();
    assert!(s.all::<Log>().unwrap().is_empty());
    assert!(s.end_focus(d, after(20), &k, FocusResult::Full).is_err());
    let a = begin(&mut s, "code", 25);
    let b = begin(&mut s, "rev", 25);
    assert!(s.end_focus(d, after(20), &a, FocusResult::Full).is_err());
    s.end_focus(d, after(1), &b, FocusResult::Full).unwrap();
    assert_eq!(view_now(&s).day.poured, 20);
}

#[test]
fn a_focus_past_three_counts_for_the_day_it_started() {
    let mut s = sample_store();
    let d = day(TODAY);
    let k = begin(&mut s, "course", 60);
    let n = d.plus(1);
    assert!(view_at(&s, n, n, after(90)).focus.is_some());
    s.end_focus(n, after(90), &k, FocusResult::Full).unwrap();
    let l = s.all::<Log>().unwrap();
    assert_eq!((l.len(), l[0].date, l[0].parts), (1, d, 1));
}

#[test]
fn a_forgotten_focus_goes_away() {
    let mut s = sample_store();
    let d = day(TODAY);
    begin(&mut s, "code", 60);
    assert!(view_at(&s, d, d, after(60 + 719)).focus.is_some());
    assert!(view_at(&s, d, d, after(60 + 720)).focus.is_none());
}

#[test]
fn only_open_timed_tasks_of_today_can_be_focused() {
    let mut s = sample_store();
    let d = day(TODAY);
    for (id, m) in [("wrk", 25), ("nothing", 25), ("code", 4), ("code", 181)] {
        assert!(s.start_focus(d, NOW, id, m, None).is_err(), "{id} {m}");
    }
    s.pour(d, d, "code", Pour::Half).unwrap();
    assert!(s.start_focus(d, NOW, "code", 25, None).is_err());
    let v = view_at(&s, d, d.plus(-1), NOW);
    for t in v.day.tasks {
        assert!(t.focus.is_none());
    }
}

#[test]
fn levels_have_their_own_lengths_and_the_last_is_remembered() {
    let mut s = level_store();
    let d = day(TODAY);
    for (l, m) in [
        (None, 40),
        (Some(Level::Hard), 60),
        (Some(Level::Easy), 20),
        (None, 20),
    ] {
        if l.is_some() {
            s.start_focus(d, NOW, "code", 45, l).unwrap();
        }
        for t in view_now(&s).day.tasks {
            if t.id == "code" {
                let f = t.focus.unwrap();
                assert_eq!((f.minutes, f.options.len()), (m, 3));
            }
        }
    }
    assert_eq!(view_now(&s).focus.unwrap().done_label, "Solved it");
}

#[test]
fn a_full_bottle_opens_once() {
    let mut s = sample_store();
    let d = day(TODAY);
    assert!(s.claim_reward(d, NOW, d, Tier::Day).is_err());
    fill_day(&mut s, d);
    assert!(s.claim_reward(d, NOW, d, Tier::Week).is_err());
    assert!(s.claim_reward(d, NOW, d.plus(1), Tier::Day).is_err());
    s.claim_reward(d, NOW, d, Tier::Day).unwrap();
    assert!(view_now(&s).shelf[0].is_open);
    s.pour(d, d, "code", Pour::Nothing).unwrap();
    s.pour(d, d, "code", Pour::Full).unwrap();
    assert!(s.claim_reward(d, NOW, d, Tier::Day).is_err());
    assert_eq!(s.all::<RewardClaim>().unwrap().len(), 1);
}

#[test]
fn home_and_away_share_one_day_bottle() {
    let mut s = sample_store();
    let d = day(TODAY);
    s.set_rewards(
        d,
        &[RewardRow {
            tier: Tier::DayHome,
            name: "Games, 45 minutes".into(),
            timer_minutes: None,
        }],
    )
    .unwrap();
    fill_day(&mut s, d);
    s.set_flag(AT_HOME, true, true).unwrap();
    assert_eq!(view_now(&s).shelf[0].name, "Games, 45 minutes");
    s.claim_reward(d, NOW, d, Tier::Day).unwrap();
    s.set_flag(AT_HOME, false, true).unwrap();
    assert!(s.claim_reward(d, NOW, d, Tier::Day).is_err());
    assert_eq!(view_now(&s).shelf[0].name, "Games, 45 minutes");
}

#[test]
fn a_timed_reward_runs_until_it_is_ended() {
    let mut s = sample_store();
    let d = day(TODAY);
    s.set_rewards(
        d,
        &[RewardRow {
            tier: Tier::Day,
            name: "Reels, 30 minutes".into(),
            timer_minutes: None,
        }],
    )
    .unwrap();
    fill_day(&mut s, d);
    assert!(view_now(&s).shelf[0].is_timed);
    s.claim_reward(d, NOW, d, Tier::Day).unwrap();
    let t = view_at(&s, d, d, after(200)).timer.unwrap();
    assert_eq!(t.ends, after(30).millis());
    s.end_reward(t.tier, &t.period).unwrap();
    let v = view_now(&s);
    assert!(v.timer.is_none() && v.shelf[0].is_open);
    assert!(s.claim_reward(d, NOW, d, Tier::Day).is_err());
}

#[test]
fn five_full_days_open_the_week_once() {
    let mut s = sample_store();
    let m = day("2030-09-02");
    for k in 0..5 {
        let d = m.plus(k);
        assert!(s.claim_reward(d, NOW, d, Tier::Week).is_err());
        fill_day(&mut s, d);
    }
    let e = m.plus(6);
    s.claim_reward(e, NOW, e, Tier::Week).unwrap();
    assert!(s.claim_reward(e, NOW, m, Tier::Week).is_err());
    let n = m.plus(7);
    assert!(!view_at(&s, n, n, NOW).shelf[1].is_open);
}

#[test]
fn deadline_hours_roll_forward_until_logged() {
    let mut s = sample_store();
    let d = day(TODAY);
    s.save_deadline(d, &draft("Physics", "2030-09-06", 180))
        .unwrap();
    let v = view_now(&s);
    let q = &v.day.due[0];
    assert_eq!(
        (q.name.as_str(), q.tone),
        ("Project, Physics", DueTone::Calm)
    );
    assert_eq!(
        (q.left.as_str(), q.logged.as_str()),
        ("3h left", "0m of 3h logged")
    );
    let id = format!("dl{}", q.id);
    s.pour(d, d, &id, Pour::Full).unwrap();
    assert_eq!(view_now(&s).day.due[0].left, "2h left");
    let n = d.plus(1);
    assert_eq!(view_at(&s, n, n, NOW).day.tasks[0].id, id);
    let n = d.plus(2);
    let v = view_at(&s, n, n, NOW);
    assert_eq!(v.day.due[0].tone, DueTone::Near);
    s.pour(n, n, &id, Pour::Full).unwrap();
    assert!(view_at(&s, n, n, NOW).day.due.is_empty());
    let n = d.plus(9);
    assert!(view_at(&s, n, n, NOW).day.due.is_empty());
}

#[test]
fn an_overdue_deadline_stays_until_done_or_deleted() {
    let mut s = sample_store();
    let d = day(TODAY);
    s.save_deadline(d, &draft("Physics", "2030-09-04", 60))
        .unwrap();
    let n = d.plus(5);
    let v = view_at(&s, n, n, NOW);
    let q = &v.day.due[0];
    assert_eq!((q.when.as_str(), q.tone), ("Overdue", DueTone::Late));
    let mut x = draft("Physics two", "2030-09-04", 120);
    x.id = Some(q.id.clone());
    s.save_deadline(n, &x).unwrap();
    assert_eq!(view_at(&s, n, n, NOW).day.due[0].left, "2h left");
    s.close_deadline(&q.id, true).unwrap();
    assert!(view_at(&s, n, n, NOW).day.due.is_empty());
    s.close_deadline(&q.id, false).unwrap();
    assert_eq!(view_at(&s, n, n, NOW).day.due.len(), 1);
    s.pour(n, n, &format!("dl{}", q.id), Pour::Half).unwrap();
    s.delete_deadline(&q.id).unwrap();
    assert!(view_at(&s, n, n, NOW).day.due.is_empty());
    assert_eq!(s.all::<Log>().unwrap().len(), 1);
    assert!(s.save_deadline(n, &x).is_err());
}

#[test]
fn an_edited_deadline_is_not_judged_against_itself() {
    let mut s = sample_store();
    let d = day(TODAY);
    let mut x = draft("Physics", "2030-09-05", 600);
    let a = s.judge(d, &x).unwrap();
    s.save_deadline(d, &x).unwrap();
    assert_ne!(s.judge(d, &x).unwrap(), a);
    x.id = Some(view_now(&s).day.due[0].id.clone());
    assert_eq!(s.judge(d, &x).unwrap(), a);
    x.minutes = 6000;
    assert_eq!(s.judge(d, &x).unwrap().fit, Fit::Short);
}

#[test]
fn wrong_deadlines_are_refused() {
    let mut s = sample_store();
    let d = day(TODAY);
    for x in [
        draft("Physics", "2030-09-02", 60),
        draft("Physics", "2033-09-02", 60),
        draft("Physics", "2030-09-05", 0),
        draft(" ", "2030-09-05", 60),
    ] {
        assert!(s.save_deadline(d, &x).is_err());
    }
}

#[test]
fn a_past_deadline_tick_can_be_taken_back_and_redone() {
    let mut s = sample_store();
    let d = day(TODAY);
    s.save_deadline(d, &draft("Physics", "2030-09-04", 60))
        .unwrap();
    let id = format!("dl{}", view_now(&s).day.due[0].id);
    s.pour(d, d, &id, Pour::Full).unwrap();
    let n = d.plus(1);
    s.pour(n, d, &id, Pour::Nothing).unwrap();
    s.pour(n, d, &id, Pour::Full).unwrap();
    assert!(view_at(&s, n, n, NOW).day.due.is_empty());
}

#[test]
fn a_dropped_task_is_named() {
    let mut s = sample_store();
    let d = day(TODAY);
    s.save_deadline(d, &draft("Physics", "2030-09-04", 420))
        .unwrap();
    let l = view_now(&s).day.drop_line.unwrap();
    assert_eq!(l, "Off this day to make room: Review classes");
}

#[test]
fn the_look_back_counts_finished_days_and_keeps_the_answer() {
    let mut s = sample_store();
    let m = day("2030-09-02");
    let e = m.plus(6);
    let v = view_at(&s, e, e, NOW).review;
    assert!(v.is_due && v.skipped.starts_with("No finished days"));
    fill_day(&mut s, m.plus(1));
    s.pour(m.plus(2), m.plus(2), "course", Pour::Half).unwrap();
    let v = view_at(&s, e, e, NOW).review;
    assert_eq!(v.line, "1 full day this week.");
    assert_eq!(
        v.skipped,
        "One coding problem got skipped the most, 4 times."
    );
    assert!(s.save_review(e, e, "Aliens").is_err());
    assert!(s.save_review(e, e.plus(1), "Tired").is_err());
    s.save_review(e, e, "Tired").unwrap();
    let v = view_at(&s, e, e, NOW).review;
    assert!(!v.is_due && v.why.as_deref() == Some("Tired"));
    assert!(view_at(&s, e.plus(7), e.plus(7), NOW).review.is_due);
}

#[test]
fn a_dry_yesterday_is_mentioned_until_something_is_poured() {
    let mut s = sample_store();
    let d = day(TODAY);
    s.pour(d, d, "code", Pour::Half).unwrap();
    let n = d.plus(1);
    assert_eq!(view_at(&s, n, n, NOW).streak_line, "Your streak is 1 day.");
    let n = d.plus(2);
    assert!(view_at(&s, n, n, NOW)
        .streak_line
        .contains("Yesterday was dry"));
    s.pour(n, n, "code", Pour::Half).unwrap();
    assert_eq!(view_at(&s, n, n, NOW).streak_line, "Your streak is 2 days.");
    let n = d.plus(5);
    assert_eq!(view_at(&s, n, n, NOW).streak_line, "");
}
