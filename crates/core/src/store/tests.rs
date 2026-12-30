use super::*;
use crate::planner::{
    plan_day, Cancel, CustomTask, Log, LogSource, Override, Pour, WeekSetup, When,
};
use crate::{Clock, Day, Moment, Weekday};
use rusqlite::params;
use std::collections::BTreeMap;

const PROFILE: &[u8] = include_bytes!("../../../../tests/fixtures/profile.json");

fn day(s: &str) -> Day {
    Day::try_from(s.to_string()).unwrap()
}

fn sample_log(id: &str, v: Pour) -> Log {
    Log {
        date: day("2030-09-02"),
        task_id: id.into(),
        value: v,
        ml: 30,
        minutes: 40,
        day_total: 80,
        source: LogSource::User,
        parts: 3,
    }
}

fn count_rows(s: &Store, q: &str) -> i64 {
    let mut p = s.c.prepare(q).unwrap();
    let mut l = p.query([]).unwrap();
    l.next().unwrap().unwrap().get(0).unwrap()
}

fn round_trip<R: Record + PartialEq + std::fmt::Debug>(s: &mut Store, r: R) {
    s.save(&r).unwrap();
    assert_eq!(s.all::<R>().unwrap(), vec![r]);
}

#[test]
fn every_table_round_trips() {
    let mut s = Store::open_in_memory().unwrap();
    let d = day("2030-09-02");
    let id = new_id();
    let e = String::from("text");
    round_trip(&mut s, sample_log("a", Pour::Half));
    round_trip(
        &mut s,
        ProfileDoc {
            id: id.clone(),
            json: String::from_utf8(PROFILE.to_vec()).unwrap(),
            imported_at: d,
        },
    );
    round_trip(
        &mut s,
        DayOverride {
            date: d,
            runs_as: Some(RunsAsDay::Weekday(Weekday::Fri)),
            kind: None,
        },
    );
    round_trip(
        &mut s,
        PaperOverride {
            date: d,
            has_paper: true,
        },
    );
    round_trip(
        &mut s,
        Cancel {
            date: d,
            start: Clock::from_minutes(535),
            course: e.clone(),
        },
    );
    round_trip(
        &mut s,
        CustomTask {
            id: id.clone(),
            name: e.clone(),
            ml: 20,
            minutes: 30,
            when: When::JustThisDay,
            date: Some(d),
        },
    );
    round_trip(
        &mut s,
        HabitRow {
            habit_id: e.clone(),
            done_count: 3,
            as_of: Some(d),
            paused: true,
        },
    );
    round_trip(
        &mut s,
        DeadlineRow {
            id: id.clone(),
            name: e.clone(),
            kind: "Quiz".into(),
            start: d,
            due: d.plus(3),
            minutes_needed: 90,
            status: DeadlineStatus::Open,
        },
    );
    round_trip(
        &mut s,
        FocusSession {
            id: id.clone(),
            date: d,
            task_id: e.clone(),
            minutes: 40,
            started: Moment::from_millis(0),
            ends: Moment::from_millis(2_400_000),
            result: None,
        },
    );
    round_trip(
        &mut s,
        WorkoutPlan {
            weekday: Weekday::Tue,
            name: e.clone(),
            detail: e.clone(),
            exercises: vec![PlannedExercise {
                name: e.clone(),
                kg: Some(42.5),
                sets: Some(3),
                reps: None,
            }],
        },
    );
    round_trip(&mut s, Weight { date: d, kg: 73.6 });
    round_trip(
        &mut s,
        Exercise {
            id: e.clone(),
            name: e.clone(),
            position: 2,
        },
    );
    round_trip(
        &mut s,
        GymSet {
            id: id.clone(),
            date: d,
            exercise_id: e.clone(),
            position: 0,
            kg: 40.0,
            reps: 10,
        },
    );
    round_trip(
        &mut s,
        WorkoutLog {
            date: d,
            name: e.clone(),
            value: Pour::Full,
            km: Some(2.0),
            minutes: None,
            note: String::new(),
        },
    );
    round_trip(
        &mut s,
        RewardRow {
            tier: Tier::DayHome,
            name: e.clone(),
            timer_minutes: Some(30),
        },
    );
    round_trip(
        &mut s,
        RewardClaim {
            tier: Tier::Week,
            period: e.clone(),
            claimed_at: Moment::from_millis(1),
            name: e.clone(),
            ends: Some(Moment::from_millis(2)),
            wish_id: Some(id.clone()),
        },
    );
    round_trip(
        &mut s,
        Wish {
            id: id.clone(),
            tier: Tier::Day,
            name: e.clone(),
            place: Place::Home,
            timer_minutes: Some(30),
            once: true,
            position: 2,
            enjoyed: Some(d),
        },
    );
    round_trip(
        &mut s,
        WishPick {
            slot: Tier::DayHome,
            since: d,
            wish_id: id.clone(),
        },
    );
    round_trip(
        &mut s,
        GoalRow {
            id: id.clone(),
            name: e.clone(),
            value: None,
            track: None,
            due: Some(d),
        },
    );
    round_trip(
        &mut s,
        Idea {
            id: id.clone(),
            name: e.clone(),
            detail: e.clone(),
            parked_at: d,
        },
    );
    round_trip(
        &mut s,
        Find {
            id: "0f".repeat(32),
            kind: "job".into(),
            title: e.clone(),
            detail: e.clone(),
            source: e.clone(),
            link: None,
            due: None,
            hours: Some(1.5),
            state: FindState::New,
        },
    );
    round_trip(
        &mut s,
        Proposal {
            id,
            kind: "workout_week".into(),
            json: r#"[{"weekday":"mon","name":"Walk","detail":""}]"#.into(),
            state: ProposalState::Open,
        },
    );
    round_trip(
        &mut s,
        Review {
            week: d,
            why: e.clone(),
        },
    );
    round_trip(
        &mut s,
        Setting {
            key: e.clone(),
            value: e,
            local: true,
        },
    );
}

#[test]
fn every_shared_write_is_a_change() {
    let mut s = Store::open_in_memory().unwrap();
    s.save(&sample_log("a", Pour::Full)).unwrap();
    s.save(&sample_log("a", Pour::Half)).unwrap();
    s.remove(&sample_log("a", Pour::Half)).unwrap();
    s.save(&Setting {
        key: "nudge".into(),
        value: "5".into(),
        local: true,
    })
    .unwrap();
    assert!(s.all::<Log>().unwrap().is_empty());
    assert_eq!(count_rows(&s, "SELECT count(*) FROM change"), 3);
    let q = "SELECT count(*) FROM change a JOIN change b ON a.replaced = b.hlc AND a.hlc > b.hlc";
    assert_eq!(count_rows(&s, q), 2);
}

#[test]
fn import_replaces_the_profile_and_keeps_logs() {
    let mut s = Store::open_in_memory().unwrap();
    let d = day("2030-09-02");
    s.save(&sample_log("course", Pour::Full)).unwrap();
    s.import_profile(PROFILE, &BTreeMap::new(), d).unwrap();
    let p = BTreeMap::from([("course".to_string(), 7)]);
    s.import_profile(PROFILE, &p, d.plus(1)).unwrap();
    assert_eq!(s.all::<Log>().unwrap().len(), 1);
    assert_eq!(s.all::<ProfileDoc>().unwrap().len(), 1);
    let i = s.planner_input(d.plus(1)).unwrap();
    assert_eq!(plan_day(&i, d.plus(1)).tasks[0].name, "Online course 2.4");
}

#[test]
fn bad_profile_changes_nothing() {
    let mut s = Store::open_in_memory().unwrap();
    let d = day("2030-09-02");
    s.import_profile(PROFILE, &BTreeMap::new(), d).unwrap();
    let n = count_rows(&s, "SELECT count(*) FROM change");
    assert!(s
        .import_profile(b"{\"schema\":1}", &BTreeMap::new(), d)
        .is_err());
    assert_eq!(count_rows(&s, "SELECT count(*) FROM change"), n);
    assert!(s.profile().unwrap().is_some());
}

#[test]
fn changing_a_day_clears_its_cancelled_classes() {
    let mut s = Store::open_in_memory().unwrap();
    let d = day("2030-09-02");
    for x in [d, d.plus(1)] {
        s.save(&Cancel {
            date: x,
            start: Clock::from_minutes(540),
            course: "Maths".into(),
        })
        .unwrap();
    }
    s.set_day(d, Some(Override::RunsAs(Weekday::Fri))).unwrap();
    let i = s.planner_input(d).unwrap();
    assert_eq!(i.cancels.len(), 1);
    assert_eq!(i.overrides[&d], Override::RunsAs(Weekday::Fri));
    s.set_day(d, Some(Override::Off)).unwrap();
    assert_eq!(s.planner_input(d).unwrap().overrides[&d], Override::Off);
    s.set_day(d, None).unwrap();
    assert!(s.planner_input(d).unwrap().overrides.is_empty());
}

#[test]
fn week_setup_is_used_without_a_profile() {
    let mut s = Store::open_in_memory().unwrap();
    let d = day("2030-09-02");
    assert!(plan_day(&s.planner_input(d).unwrap(), d).tasks.is_empty());
    let w = WeekSetup {
        habits: vec!["Read".into()],
        ..WeekSetup::default()
    };
    s.save_week_setup(&w).unwrap();
    assert_eq!(plan_day(&s.planner_input(d).unwrap(), d).tasks.len(), 1);
}

#[test]
fn bad_rows_are_refused() {
    let mut s = Store::open_in_memory().unwrap();
    let d = day("2030-09-02");
    let q = DeadlineRow {
        id: new_id(),
        name: " ".into(),
        kind: "Quiz".into(),
        start: d,
        due: d,
        minutes_needed: 60,
        status: DeadlineStatus::Open,
    };
    assert!(s.save(&q).is_err());
    let q = DeadlineRow {
        name: "Quiz".into(),
        due: d.plus(-1),
        ..q
    };
    assert!(s.save(&q).is_err());
    assert_eq!(count_rows(&s, "SELECT count(*) FROM change"), 0);
}

#[test]
fn upgrade_backs_up_first_and_keeps_logs() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("strevo.db");
    let mut s = Store::open(&p).unwrap();
    s.save(&sample_log("a", Pour::Full)).unwrap();
    drop(s);
    let mut l = migrate::MIGRATIONS.to_vec();
    let v = l.len();
    l.push("CREATE TABLE extra (id TEXT PRIMARY KEY) STRICT;");
    let mut c = Connection::open(&p).unwrap();
    migrate::migrate(&mut c, Some(&p), &l).unwrap();
    assert_eq!(migrate::read_version(&c).unwrap(), v + 1);
    drop(c);
    let b = Store::open(&migrate::backup_path(&p, v)).unwrap();
    assert_eq!(b.all::<Log>().unwrap().len(), 1);
    assert!(matches!(Store::open(&p), Err(crate::Error::Newer)));
    let c = Connection::open(&p).unwrap();
    let n: i64 = c
        .query_row("SELECT count(*) FROM log", params![], first_number)
        .unwrap();
    assert_eq!(n, 1);
}

#[test]
fn logs_from_before_parts_count_one_or_none() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("strevo.db");
    let mut c = Connection::open(&p).unwrap();
    migrate::migrate(&mut c, None, &migrate::MIGRATIONS[..1]).unwrap();
    c.execute_batch(
        "INSERT INTO log VALUES ('2030-09-02', 'a', 1, 30, 0, 80, 'user', 'x', 'y', 0);
         INSERT INTO log VALUES ('2030-09-02', 'b', 0.5, 30, 0, 80, 'user', 'x', 'y', 0);",
    )
    .unwrap();
    drop(c);
    let s = Store::open(&p).unwrap();
    assert_eq!(
        s.find::<Log>(&["2030-09-02", "a"]).unwrap().unwrap().parts,
        1
    );
    assert_eq!(
        s.find::<Log>(&["2030-09-02", "b"]).unwrap().unwrap().parts,
        0
    );
    assert!(migrate::backup_path(&p, 1).exists());
}

#[test]
fn a_week_from_before_exercises_moves_over() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("strevo.db");
    let mut c = Connection::open(&p).unwrap();
    migrate::migrate(&mut c, None, &migrate::MIGRATIONS[..6]).unwrap();
    c.execute_batch(
        r#"INSERT INTO workout_plan VALUES ('mon', 'Swim', '', 'x', 'y', 0);
         INSERT INTO change (hlc, device, table_name, row_id, json) VALUES
         ('x', 'y', 'workout_plan', '["mon"]', '{"weekday":"mon","name":"Swim","detail":"","updated":"x","device":"y","deleted":0}');"#,
    )
    .unwrap();
    drop(c);
    let s = Store::open(&p).unwrap();
    assert!(s.all::<WorkoutPlan>().unwrap()[0].exercises.is_empty());
    let n = count_rows(
        &s,
        "SELECT count(*) FROM change WHERE json_extract(json, '$.exercises') = '[]'",
    );
    assert_eq!(n, 1);
    assert!(migrate::backup_path(&p, 6).exists());
}

#[test]
fn saved_rows_without_parts_can_still_be_read() {
    for (v, n) in [(Pour::Full, 1), (Pour::Half, 0)] {
        let mut j = serde_json::to_value(sample_log("a", v)).unwrap();
        j.as_object_mut().unwrap().remove("parts");
        let l: Log = serde_json::from_value(j).unwrap();
        assert_eq!(l.parts, n);
    }
}

#[test]
fn failed_upgrade_changes_nothing() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("strevo.db");
    drop(Store::open(&p).unwrap());
    let mut l = migrate::MIGRATIONS.to_vec();
    l.push("CREATE TABLE extra (id TEXT) STRICT; NOT SQL;");
    let mut c = Connection::open(&p).unwrap();
    assert!(migrate::migrate(&mut c, Some(&p), &l).is_err());
    drop(c);
    assert!(Store::open(&p).is_ok());
}

fn old_rewards(p: &Path) {
    let mut c = Connection::open(p).unwrap();
    migrate::migrate(&mut c, None, &migrate::MIGRATIONS[..3]).unwrap();
    c.execute_batch(
        "INSERT INTO reward VALUES ('day', 'Reels, 30 minutes', NULL, '1', 'y', 0);
         INSERT INTO reward VALUES ('day_home', 'Games', 45, '2', 'y', 0);
         INSERT INTO reward VALUES ('week', 'Treat meal', NULL, '3', 'y', 0);
         INSERT INTO reward VALUES ('month', 'Gone', NULL, '4', 'y', 1);
         INSERT INTO reward_claim VALUES ('day', '2030-08-30', '2030-08-30T10:00:00.000Z', '5', 'y', 0, '', NULL);
         INSERT INTO reward_claim VALUES ('day', '2030-08-31', '2030-08-31T10:00:00.000Z', '6', 'y', 0, 'Old show', NULL);
         INSERT INTO reward_claim VALUES ('week', '2030-08-26', '2030-08-31T11:00:00.000Z', '7', 'y', 0, 'Treat meal', NULL);",
    )
    .unwrap();
}

fn wish_line(w: &Wish) -> (Tier, &str, Place, Option<u32>, bool) {
    (w.tier, &w.name, w.place, w.timer_minutes, w.once)
}

#[test]
fn old_rewards_and_claims_move_over_once() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("strevo.db");
    old_rewards(&p);
    for _ in 0..2 {
        let s = Store::open(&p).unwrap();
        let l = s.all::<Wish>().unwrap();
        assert_eq!(l.len(), 3);
        assert_eq!(
            [wish_line(&l[0]), wish_line(&l[1]), wish_line(&l[2])],
            [
                (Tier::Day, "Reels, 30 minutes", Place::Away, Some(30), false),
                (Tier::Day, "Games", Place::Home, Some(45), false),
                (Tier::Week, "Treat meal", Place::Any, None, false),
            ]
        );
        assert!(s.all::<RewardRow>().unwrap().is_empty());
        let c = s.all::<RewardClaim>().unwrap();
        assert_eq!(c.len(), 3);
        for x in &c {
            let (n, w) = match x.period.as_str() {
                "2030-08-30" => ("Reels, 30 minutes", Some(&l[0].id)),
                "2030-08-31" => ("Old show", None),
                _ => ("Treat meal", Some(&l[2].id)),
            };
            assert_eq!((x.name.as_str(), x.wish_id.as_ref()), (n, w));
        }
        let k = s.all::<WishPick>().unwrap();
        for (slot, w) in [(Tier::Day, 0), (Tier::DayHome, 1), (Tier::Week, 2)] {
            let f = find_wish(&l, &k, slot, day("2030-08-29")).unwrap();
            assert_eq!(f.id, l[w].id);
        }
        let n = count_rows(&s, "SELECT count(*) FROM change WHERE table_name = 'wish'");
        assert_eq!(n, 3);
    }
    assert!(migrate::backup_path(&p, 3).exists());
}

fn first_number(r: &rusqlite::Row) -> rusqlite::Result<i64> {
    r.get(0)
}
