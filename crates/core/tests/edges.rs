mod common;

use chrono::NaiveDate;
use common::{day, deadline, root};
use std::time::Instant;
use strevo_core::planner::*;
use strevo_core::profile::{read_profile, Profile};
use strevo_core::{current_day, Day, Weekday};

fn sample_profile() -> Profile {
    read_profile(&std::fs::read(root().join("tests/fixtures/profile.json")).unwrap()).unwrap()
}

fn timetable_input(s: &str) -> Input {
    Input::new(day(s), Setup::Timetable(Box::new(sample_profile())))
}

fn week_input(s: &str) -> Input {
    let w = WeekSetup {
        habits: vec!["Study".into(), "Read".into()],
        ..WeekSetup::default()
    };
    Input::new(day(s), Setup::Week(w))
}

fn task_ids(p: &DayPlan) -> Vec<&str> {
    let mut r = Vec::new();
    for t in &p.tasks {
        r.push(t.id.as_str());
    }
    r
}

fn find_task<'a>(p: &'a DayPlan, id: &str) -> &'a Task {
    for t in &p.tasks {
        if t.id == id {
            return t;
        }
    }
    panic!("no {id} in {:?}", task_ids(p));
}

fn add_log(i: &mut Input, d: Day, id: &str, v: Pour, ml: u32, minutes: u32, total: u32) {
    i.logs.entry(d).or_default().push(Log {
        date: d,
        task_id: id.into(),
        value: v,
        ml,
        minutes,
        day_total: total,
        source: LogSource::User,
        parts: 0,
    });
}

#[test]
fn day_rolls_over_at_three() {
    let d = NaiveDate::from_ymd_opt(2030, 1, 1).unwrap();
    assert_eq!(
        current_day(d.and_hms_opt(2, 59, 59).unwrap()),
        day("2029-12-31")
    );
    assert_eq!(
        current_day(d.and_hms_opt(3, 0, 0).unwrap()),
        day("2030-01-01")
    );
    assert_eq!(
        current_day(d.and_hms_opt(23, 59, 59).unwrap()),
        day("2030-01-01")
    );
}

#[test]
fn leap_day_is_a_normal_day() {
    let d = day("2028-02-29");
    assert_eq!(d.weekday(), Weekday::Tue);
    assert_eq!(d.plus(1), day("2028-03-01"));
    let mut i = week_input("2028-02-28");
    i.deadlines
        .push(deadline("a", i.today, day("2028-03-02"), 3));
    let l = plan_days(&i, i.today, day("2028-03-01"));
    assert_eq!(l.len(), 3);
    for p in &l {
        assert_eq!(find_task(p, "dla").minutes, 60);
    }
    assert!(Day::try_from(String::from("2027-02-29")).is_err());
}

#[test]
fn overdue_deadline_goes_on_today_only() {
    let mut i = week_input("2030-09-10");
    i.deadlines
        .push(deadline("a", day("2030-09-01"), day("2030-09-08"), 2));
    let t = plan_day(&i, i.today);
    let t = find_task(&t, "dla");
    assert_eq!(t.minutes, 120);
    assert!(t.detail.ends_with("Overdue"));
    assert_eq!(t.cost, "There is no day left to push it to.");
    assert!(!task_ids(&plan_day(&i, i.today.plus(1))).contains(&"dla"));
}

#[test]
fn deadline_due_today_uses_today() {
    let mut i = week_input("2030-09-10");
    i.deadlines.push(deadline("a", i.today, i.today, 1));
    let p = plan_day(&i, i.today);
    assert_eq!(find_task(&p, "dla").minutes, 60);
    assert!(find_task(&p, "dla").detail.ends_with("Due today"));
}

#[test]
fn full_capacity_leaves_a_shortfall() {
    let mut i = week_input("2030-09-10");
    i.overrides.insert(i.today, Override::Kind(DayKind::Light));
    i.customs.push(CustomTask {
        id: "own".into(),
        name: "Own".into(),
        ml: 20,
        minutes: 60,
        when: When::JustThisDay,
        date: Some(i.today),
    });
    let q = deadline("a", i.today, i.today.plus(1), 1);
    let p = plan_day(&i, i.today);
    assert!(p.spare < 0);
    let v = judge_deadline(&i, &q);
    assert_eq!(v.fit, Fit::Short);
    assert!(v.detail.starts_with("You are 1h short"));
    i.deadlines.push(q);
    assert!(!task_ids(&plan_day(&i, i.today)).contains(&"dla"));
}

#[test]
fn two_deadlines_on_one_day_share_the_time() {
    let mut i = week_input("2030-09-10");
    let e = i.today.plus(1);
    i.deadlines.push(deadline("a", i.today, e, 1));
    i.deadlines.push(deadline("b", i.today, e, 1));
    let p = plan_day(&i, i.today);
    assert_eq!(task_ids(&p), ["dla", "dlb", "Study", "Read"]);
    assert!(p.spare >= 0);
    let q = deadline("c", i.today, e, 4);
    assert_eq!(judge_deadline(&i, &q).fit, Fit::Short);
}

#[test]
fn half_done_hours_count_half_and_roll_forward() {
    let mut i = week_input("2030-09-10");
    let y = i.today.plus(-1);
    i.deadlines.push(deadline("a", y, i.today.plus(1), 2));
    add_log(&mut i, y, "dla", Pour::Half, 40, 60, 80);
    assert_eq!(find_task(&plan_day(&i, i.today), "dla").minutes, 90);
    assert_eq!(find_task(&plan_day(&i, y), "dla").minutes, 60);
}

#[test]
fn closed_deadline_keeps_what_was_logged() {
    let mut i = week_input("2030-09-10");
    let mut q = deadline("a", i.today, i.today.plus(3), 3);
    q.is_closed = true;
    i.deadlines.push(q);
    assert!(!task_ids(&plan_day(&i, i.today)).contains(&"dla"));
    let d = i.today;
    add_log(&mut i, d, "dla", Pour::Full, 20, 60, 60);
    assert!(task_ids(&plan_day(&i, d)).contains(&"dla"));
    assert!(!task_ids(&plan_day(&i, d.plus(1))).contains(&"dla"));
}

#[test]
fn done_tasks_are_never_dropped() {
    let mut i = timetable_input("2030-09-03");
    let d = i.today;
    i.deadlines.push(deadline("a", d, d.plus(1), 7));
    assert!(!task_ids(&plan_day(&i, d)).contains(&"rev"));
    add_log(&mut i, d, "rev", Pour::Half, 20, 0, 100);
    assert!(task_ids(&plan_day(&i, d)).contains(&"rev"));
}

#[test]
fn series_uses_the_real_count_and_says_when_it_is_behind() {
    let mut i = timetable_input("2030-09-10");
    let h = HabitState {
        done_count: 2,
        as_of: Some(day("2030-09-07")),
        paused: false,
    };
    i.habits.insert("course".into(), h);
    add_log(&mut i, day("2030-09-08"), "course", Pour::Full, 30, 60, 100);
    add_log(&mut i, day("2030-09-09"), "course", Pour::Half, 30, 60, 100);
    i.logs.get_mut(&day("2030-09-08")).unwrap()[0].parts = 2;
    i.logs.get_mut(&day("2030-09-09")).unwrap()[0].parts = 1;
    let p = plan_day(&i, i.today);
    let t = find_task(&p, "course");
    assert_eq!(t.name, "Online course 2.2 and 2.3");
    assert_eq!(t.detail, "2 parts today to finish by 15 Sep");
    i.habits.get_mut("course").unwrap().paused = true;
    assert!(!task_ids(&plan_day(&i, i.today)).contains(&"course"));
}

#[test]
fn sample_timetable_follows_the_rules() {
    let i = timetable_input("2030-09-17");
    let p = plan_day(&i, day("2030-09-20"));
    assert_eq!(p.note, "Sports Day");
    assert!(!task_ids(&p).contains(&"proj"));
    let p = plan_day(&i, day("2030-09-21"));
    assert_eq!(p.note, "Wednesday timetable");
    let p = plan_day(&i, day("2030-10-14"));
    assert_eq!(
        (p.note.as_str(), p.free.as_str()),
        ("Midterm, slot A, no paper", "No paper")
    );
    assert_eq!(find_task(&p, "rev").name, "Revise Maths");
    let p = plan_day(&i, day("2030-10-16"));
    assert_eq!(p.headline, "Gap day. Use it well.");
    assert_eq!(task_ids(&p), ["rev", "codemin", "wrk"]);
    assert_eq!(plan_day(&i, day("2030-10-15")).capacity, 330);
    let p = plan_day(&i, day("2030-12-08"));
    assert_eq!(find_task(&p, "lab").name, "Practise for Physics lab test");
}

#[test]
fn marking_no_paper_moves_the_exam_window() {
    let mut i = timetable_input("2030-10-14");
    i.papers.insert(day("2030-10-15"), false);
    let p = plan_day(&i, day("2030-10-15"));
    assert_eq!(p.note, "Midterm, slot B, no paper");
    assert_eq!(p.headline, "No classes. Fill it up.");
    assert!(!task_ids(&p).contains(&"ppr"));
    let p = plan_day(&i, day("2030-10-16"));
    assert_eq!(p.headline, "Midterm is close. Revise early.");
    assert_eq!(find_task(&p, "rev").name, "Revise Physics");
}

#[test]
fn custom_tasks_in_exams_only_when_picked_for_that_day() {
    let mut i = timetable_input("2030-10-14");
    let d = day("2030-10-16");
    for (id, w) in [
        ("all", When::EveryDay),
        ("free", When::FreeDays),
        ("one", When::JustThisDay),
    ] {
        i.customs.push(CustomTask {
            id: id.into(),
            name: id.into(),
            ml: 10,
            minutes: 15,
            when: w,
            date: Some(d),
        });
    }
    assert_eq!(task_ids(&plan_day(&i, d)), ["rev", "one", "codemin", "wrk"]);
}

#[test]
fn past_days_keep_their_total() {
    let mut i = week_input("2030-09-10");
    let d = i.today.plus(-1);
    add_log(&mut i, d, "gone", Pour::Full, 30, 0, 80);
    add_log(&mut i, d, "Read", Pour::Half, 20, 0, 40);
    let f = day_fill(&i, d);
    assert_eq!((f.poured_halves, f.total), (80, 40));
    assert!(f.is_full());
    assert_eq!(f.ratio(), 1.0);
    assert_eq!(day_fill(&i, d.plus(-1)).ratio(), 0.0);
}

#[test]
fn week_and_month_rewards_need_five_and_twenty() {
    let mut i = week_input("2030-09-30");
    for k in 1..=20 {
        let d = day("2030-09-01").plus(k);
        add_log(&mut i, d, "Read", Pour::Full, 40, 0, 40);
        assert_eq!(is_month_reward_ready(&i, d), k == 20);
    }
    assert!(is_week_reward_ready(&i, day("2030-09-02")));
    assert_eq!(full_days_in_week(&i, day("2030-09-16")), 6);
    assert_eq!(full_days_in_month(&i, day("2030-10-01")), 0);
}

#[test]
fn one_dry_day_does_not_break_the_streak() {
    let mut i = week_input("2030-09-10");
    for k in [1, 2, 4, 7] {
        let d = i.today.plus(-k);
        add_log(&mut i, d, "Read", Pour::Half, 10, 0, 40);
    }
    assert_eq!(count_streak(&i), 3);
    assert_eq!(count_streak(&week_input("2030-09-10")), 0);
}

#[test]
fn a_year_is_fast() {
    let mut i = timetable_input("2030-01-01");
    i.deadlines
        .push(deadline("a", i.today, i.today.plus(90), 60));
    let t = Instant::now();
    assert_eq!(plan_days(&i, i.today, i.today.plus(364)).len(), 365);
    assert!(t.elapsed().as_millis() < 100);
}

#[test]
fn an_old_shortage_does_not_change_the_verdict() {
    let mut i = week_input("2030-09-03");
    i.deadlines
        .push(deadline("old", day("2030-08-30"), day("2030-09-01"), 4));
    let v = judge_deadline(&i, &deadline("new", i.today, day("2030-09-06"), 2));
    assert_eq!(v.fit, Fit::Fits);
    assert_eq!(v.detail, "Wed 1h, Thu 1h. Nothing gets dropped.");
    assert_eq!(v.already.unwrap(), "Already short: Deadline old, 1h.");
    assert_eq!(list_due(&i, i.today)[0].short.as_deref(), Some("1h over"));
}

#[test]
fn an_older_deadline_pushed_short_is_named() {
    let mut i = week_input("2030-09-03");
    i.deadlines
        .push(deadline("old", i.today, day("2030-09-05"), 5));
    let v = judge_deadline(&i, &deadline("new", i.today, day("2030-09-04"), 2));
    assert_eq!(v.fit, Fit::Short);
    assert_eq!(v.detail, "This leaves Deadline old 1h short.");
    assert_eq!(v.already, None);
}

#[test]
fn a_new_deadline_short_by_itself_shows_only_its_own_amount() {
    let mut i = week_input("2030-09-03");
    i.deadlines
        .push(deadline("old", day("2030-08-30"), day("2030-09-01"), 4));
    let v = judge_deadline(&i, &deadline("new", i.today, day("2030-09-05"), 6));
    assert_eq!(v.fit, Fit::Short);
    assert_eq!(v.detail, "You are 3h short even after clearing the extras. Start with the hardest part today, or cut the scope.");
    assert_eq!(v.already.unwrap(), "Already short: Deadline old, 1h.");
}

#[test]
fn an_edit_is_compared_with_the_plan_without_it() {
    let mut i = week_input("2030-09-03");
    i.deadlines
        .push(deadline("old", i.today, day("2030-09-04"), 9));
    let v = judge_deadline(&i, &deadline("old", i.today, day("2030-09-04"), 1));
    assert_eq!(v.fit, Fit::Fits);
    assert_eq!(v.already, None);
    let v = judge_deadline(&i, &deadline("old", i.today, day("2030-09-04"), 5));
    assert_eq!(v.fit, Fit::Short);
    assert_eq!(v.detail, "You are 2h short even after clearing the extras. Start with the hardest part today, or cut the scope.");
    assert_eq!(v.already, None);
}
