mod common;

use common::{day, root, sample_store, TODAY};
use strevo_core::leetcode::*;
use strevo_core::planner::{Log, LogSource, Pour};
use strevo_core::store::*;
use strevo_core::{Day, Moment};

const NAME: &str = "sample-user";

fn reply(name: &str) -> Vec<u8> {
    std::fs::read(root().join("tests/fixtures/leetcode").join(name)).unwrap()
}

fn at(d: &str, minute: u32) -> Moment {
    day(d).moment_at(minute)
}

fn solve(slug: &str, t: Moment) -> Solve {
    Solve {
        title: slug.to_uppercase(),
        slug: slug.into(),
        at: t,
    }
}

fn connected() -> Store {
    let mut s = sample_store();
    s.connect_leetcode(day(TODAY), NAME).unwrap();
    s
}

fn take(s: &mut Store, now: Moment, l: Vec<Solve>) -> Taken {
    s.take_solves(day(TODAY), now, NAME, Some(l)).unwrap()
}

fn log_on(s: &Store, d: Day, id: &str) -> Option<Log> {
    for l in s.all::<Log>().unwrap() {
        if l.date == d && l.task_id == id {
            return Some(l);
        }
    }
    None
}

fn line(s: &Store) -> String {
    s.leetcode_view(day(TODAY)).unwrap().line
}

#[test]
fn recorded_replies_are_read() {
    let l = read_solves(&reply("solves.json")).unwrap();
    assert_eq!(l.len(), 3);
    assert!(l[0].at < l[2].at);
    assert_eq!(l[2].slug, "permutation-difference-between-two-strings-ii");
    assert_eq!(l[2].at.millis(), 1_798_544_613_000);
    assert_eq!(read_solves(&reply("empty.json")), Some(Vec::new()));
    assert_eq!(read_level(&reply("level.json")), Some("easy"));
}

#[test]
fn blocked_and_changed_replies_are_no_answer() {
    for n in ["blocked.html", "changed.json", "error.json", "level.json"] {
        assert_eq!(read_solves(&reply(n)), None, "{n}");
    }
    for n in ["blocked.html", "changed.json", "error.json", "empty.json"] {
        assert_eq!(read_level(&reply(n)), None, "{n}");
    }
    let row = r#"{"title":"A","titleSlug":"a","timestamp":"1"}"#;
    let many = vec![row; 21].join(",");
    for l in [
        many.as_str(),
        r#"{"title":"A","titleSlug":"../a","timestamp":"1"}"#,
        r#"{"title":"A","titleSlug":"a","timestamp":"soon"}"#,
        r#"{"title":"A","titleSlug":"a","timestamp":"99999999999999999"}"#,
        r#"{"title":"","titleSlug":"a","timestamp":"1"}"#,
        r#"{"title":"A","titleSlug":"a"}"#,
    ] {
        let b = format!(r#"{{"data":{{"recentAcSubmissionList":[{l}]}}}}"#);
        assert_eq!(read_solves(b.as_bytes()), None, "{l}");
    }
    let mut big = reply("empty.json");
    big.resize(MOST_REPLY_BYTES + 1, b' ');
    assert_eq!(read_solves(&big), None);
}

#[test]
fn only_a_plain_username_is_kept() {
    let mut s = sample_store();
    assert_eq!(s.leetcode_to_check(Moment::now(), true).unwrap(), None);
    for n in [
        "",
        "  ",
        "a b",
        "https://leetcode.com/u/me",
        "a\"}",
        &"x".repeat(61),
    ] {
        assert!(s.connect_leetcode(day(TODAY), n).is_err(), "{n:?}");
    }
    s.connect_leetcode(day(TODAY), " some_user-1 ").unwrap();
    let v = s.leetcode_view(day(TODAY)).unwrap();
    assert_eq!(v.username.as_deref(), Some("some_user-1"));
    assert_eq!(v.line, "Checking now.");
    s.disconnect_leetcode().unwrap();
    assert_eq!(s.leetcode_username().unwrap(), None);
}

#[test]
fn first_solve_pours_the_task() {
    let mut s = connected();
    let now = at(TODAY, 700);
    let r = take(&mut s, now, vec![solve("two-sum", at(TODAY, 690))]);
    assert!(r.has_poured);
    assert_eq!(r.level_of.as_deref(), Some("two-sum"));
    let l = log_on(&s, day(TODAY), "code").unwrap();
    assert_eq!((l.value, l.source), (Pour::Full, LogSource::Leetcode));
    assert_eq!(line(&s), "Solved today: TWO-SUM.");
    s.take_level("two-sum", "easy").unwrap();
    assert_eq!(line(&s), "Solved today: TWO-SUM, easy.");
    let r = take(&mut s, now, vec![solve("two-sum", at(TODAY, 690))]);
    assert_eq!(r, Taken::default());
}

#[test]
fn day_turns_at_three() {
    let mut s = connected();
    let l = vec![
        solve("late", at("2030-09-04", 179)),
        solve("next", at("2030-09-04", 181)),
    ];
    s.take_solves(day("2030-09-04"), at("2030-09-04", 200), NAME, Some(l))
        .unwrap();
    assert!(log_on(&s, day(TODAY), "code").is_some());
    assert!(log_on(&s, day("2030-09-04"), "code").is_some());
}

#[test]
fn solves_before_connecting_or_from_the_future_do_not_count() {
    let mut s = connected();
    let l = vec![
        solve("old", at("2030-09-02", 700)),
        solve("ahead", at("2030-09-05", 700)),
    ];
    assert!(!take(&mut s, at(TODAY, 700), l).has_poured);
    assert!(s.all::<Log>().unwrap().is_empty());
}

#[test]
fn it_never_takes_back_or_repeats_a_choice() {
    let mut s = connected();
    let l = vec![solve("a", at(TODAY, 600))];
    s.pour(day(TODAY), day(TODAY), "code", Pour::Full).unwrap();
    assert!(!take(&mut s, at(TODAY, 700), l.clone()).has_poured);
    assert_eq!(
        log_on(&s, day(TODAY), "code").unwrap().source,
        LogSource::User
    );
    s.pour(day(TODAY), day(TODAY), "code", Pour::Nothing)
        .unwrap();
    take(&mut s, at(TODAY, 720), l);
    take(&mut s, at(TODAY, 740), Vec::new());
    assert_eq!(log_on(&s, day(TODAY), "code").unwrap().value, Pour::Nothing);
    assert!(take(&mut s, at(TODAY, 760), vec![solve("b", at(TODAY, 750))]).has_poured);
}

#[test]
fn exam_days_pour_the_small_version() {
    let mut s = connected();
    let mut hit = false;
    for n in 0..120 {
        let d = day(TODAY).plus(n);
        let p = strevo_core::planner::plan_day(&s.planner_input(d).unwrap(), d);
        if !p.tasks.iter().any(is_small_version) {
            continue;
        }
        let t = d.moment_at(700);
        s.take_solves(d, t, NAME, Some(vec![solve("hard-one", t)]))
            .unwrap();
        assert_eq!(log_on(&s, d, "codemin").unwrap().value, Pour::Full);
        hit = true;
        break;
    }
    assert!(hit);
}

fn is_small_version(t: &strevo_core::planner::Task) -> bool {
    t.id == "codemin"
}

#[test]
fn failures_wait_longer_and_change_nothing() {
    let mut s = connected();
    let mut now = at(TODAY, 600);
    for m in [15, 30, 60, 120, 240, 360, 360] {
        assert!(s.leetcode_to_check(now, false).unwrap().is_some());
        s.take_solves(day(TODAY), now, NAME, None).unwrap();
        let early = Moment::from_millis(now.plus_minutes(m).millis() - 1);
        assert_eq!(s.leetcode_to_check(early, true).unwrap(), None, "{m}");
        now = now.plus_minutes(m);
    }
    assert!(line(&s).starts_with("Could not check just now."));
    assert!(s.all::<Log>().unwrap().is_empty());
    take(&mut s, now, Vec::new());
    assert!(line(&s).starts_with("No solved problems under this name yet."));
    assert_eq!(s.leetcode_to_check(now, false).unwrap(), None);
    assert!(s.leetcode_to_check(now, true).unwrap().is_some());
}

#[test]
fn replies_for_an_old_name_are_dropped() {
    let mut s = connected();
    s.connect_leetcode(day(TODAY), "other").unwrap();
    let r = take(&mut s, at(TODAY, 700), vec![solve("a", at(TODAY, 690))]);
    assert_eq!(r, Taken::default());
}

#[test]
fn queries_carry_only_the_name() {
    let q: serde_json::Value = serde_json::from_str(&solves_query(NAME)).unwrap();
    assert_eq!(q["variables"]["username"], NAME);
    assert_eq!(q["variables"]["limit"], 20);
    let q: serde_json::Value = serde_json::from_str(&level_query("two-sum")).unwrap();
    assert_eq!(q["variables"]["titleSlug"], "two-sum");
}
