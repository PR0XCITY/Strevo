mod common;

use common::{day, root};
use std::collections::BTreeMap;
use strevo_core::planner::{CustomTask, Log, Pour, When};
use strevo_core::store::*;
use strevo_core::view::{build_view, Mark, View};
use strevo_core::{Clock, Day, Weekday};

const TODAY: &str = "2030-09-03";

fn sample_file() -> Vec<u8> {
    std::fs::read(root().join("tests/fixtures/profile.json")).unwrap()
}

fn sample_store() -> Store {
    let mut s = Store::open_in_memory().unwrap();
    s.import_profile(&sample_file(), &BTreeMap::new(), day(TODAY))
        .unwrap();
    s.set_flag(SETUP_DONE, true, false).unwrap();
    s
}

fn view_on(s: &Store, d: &str) -> View {
    build_view(s, day(TODAY), Some(day(d))).unwrap()
}

fn off_classes(v: &View) -> usize {
    let mut n = 0;
    for c in &v.day.classes {
        n += usize::from(c.is_off);
    }
    n
}

fn pour_all(s: &mut Store, d: Day) {
    for t in build_view(s, day(TODAY), Some(d)).unwrap().day.tasks {
        s.pour(day(TODAY), d, &t.id, Pour::Full).unwrap();
    }
}

#[test]
fn empty_store_is_not_ready() {
    let s = Store::open_in_memory().unwrap();
    let v = build_view(&s, day(TODAY), None).unwrap();
    assert!(!v.is_ready && !v.has_profile);
    assert_eq!(v.day.date, day(TODAY));
}

#[test]
fn sample_view_shows_the_day() {
    let v = view_on(&sample_store(), TODAY);
    assert!(v.is_ready);
    assert_eq!(v.day.label, "Tue 3 Sep");
    assert_eq!(v.day.next_task.unwrap().label, "Done: Online course 1.3");
    assert_eq!(v.day.reward_line, "Fill it for: One episode");
    assert_eq!(v.year.title, "2030, day 246 of 365");
    assert_eq!(
        (v.year.pad, v.year.days.len(), v.year.months[1].column),
        (1, 365, 5)
    );
    assert!(matches!(v.year.days[257].mark, Mark::Deadline));
    assert_eq!(v.goals[0].value, "2 of 12");
    assert_eq!(v.months.len(), 4);
    assert_eq!(v.enjoy, ["Music"]);
    assert_eq!(v.ideas[0].name, "Learn the guitar");
}

#[test]
fn ticking_and_undoing_moves_the_bottle() {
    let mut s = sample_store();
    let d = day(TODAY);
    s.pour(d, d, "code", Pour::Half).unwrap();
    let v = view_on(&s, TODAY);
    assert_eq!((v.day.poured, v.day.total), (15, 100));
    assert_eq!(v.day.headline, "Good start. Keep pouring.");
    s.pour(d, d, "code", Pour::Nothing).unwrap();
    let v = view_on(&s, TODAY);
    assert_eq!((v.day.poured, v.streak), (0, 0));
    pour_all(&mut s, d);
    let v = view_on(&s, TODAY);
    assert!(v.day.is_full && v.shelf[0].is_full && v.day.next_task.is_none());
    assert_eq!(v.shelf[1].percent, 20);
    assert_eq!(v.goals[0].value, "3 of 12");
    assert_eq!(v.day.reward_line, "One episode unlocked");
}

#[test]
fn only_real_tasks_on_started_days_can_be_ticked() {
    let mut s = sample_store();
    let d = day(TODAY);
    assert!(s.pour(d, d.plus(1), "code", Pour::Full).is_err());
    assert!(s.pour(d, d, "nothing", Pour::Full).is_err());
    assert!(s.all::<Log>().unwrap().is_empty());
}

#[test]
fn late_ticks_keep_the_old_total() {
    let mut s = sample_store();
    let (d, y) = (day(TODAY), day("2030-09-02"));
    s.pour(y, y, "code", Pour::Full).unwrap();
    let n = s.all::<Log>().unwrap()[0].day_total;
    s.save(&CustomTask {
        id: "own".into(),
        name: "Own".into(),
        ml: 30,
        minutes: 30,
        when: When::EveryDay,
        date: None,
    })
    .unwrap();
    s.pour(d, y, "rev", Pour::Full).unwrap();
    assert_eq!(s.all::<Log>().unwrap()[1].day_total, n);
}

#[test]
fn holiday_and_classes_back() {
    let mut s = sample_store();
    let d = day(TODAY);
    s.toggle_holiday(d, d).unwrap();
    let v = view_on(&s, TODAY);
    assert!(v.day.is_off);
    assert_eq!((v.day.note.as_str(), off_classes(&v)), ("Holiday", 1));
    assert_eq!(
        v.day.new_line.as_deref(),
        Some("2 things added because classes are off")
    );
    s.toggle_holiday(d, d).unwrap();
    let v = view_on(&s, TODAY);
    assert!(!v.day.is_off && v.day.new_line.is_none());
}

#[test]
fn one_class_can_be_cancelled_or_kept() {
    let mut s = sample_store();
    let (d, m) = (day(TODAY), day("2030-09-02"));
    let c = Clock::try_from(String::from("11:00")).unwrap();
    s.toggle_class(d, m, c, "Physics").unwrap();
    let v = view_on(&s, "2030-09-02");
    assert_eq!(
        (v.day.free.as_str(), off_classes(&v)),
        ("Free from 10:00", 1)
    );
    assert_eq!(
        v.day.new_line.as_deref(),
        Some("1 thing added because a class got cancelled")
    );
    s.toggle_class(d, m, c, "Physics").unwrap();
    assert_eq!(off_classes(&view_on(&s, "2030-09-02")), 0);
    s.toggle_holiday(d, m).unwrap();
    s.toggle_class(d, m, c, "Physics").unwrap();
    let v = view_on(&s, "2030-09-02");
    assert!(!v.day.is_off && v.day.classes[0].is_off && !v.day.classes[1].is_off);
    assert!(s.toggle_class(d, m, c, "Dance").is_err());
}

#[test]
fn a_day_can_run_as_another() {
    let mut s = sample_store();
    let (d, x) = (day(TODAY), day("2030-09-07"));
    s.run_day_as(d, x, Some(Weekday::Mon)).unwrap();
    assert_eq!(view_on(&s, "2030-09-07").day.note, "Monday timetable");
    s.run_day_as(d, x, None).unwrap();
    assert_eq!(view_on(&s, "2030-09-07").day.note, "No classes");
    assert!(s.run_day_as(d, x, Some(Weekday::Sun)).is_err());
}

#[test]
fn no_paper_can_be_set_and_undone() {
    let mut s = sample_store();
    let d = day(TODAY);
    let x = day("2030-10-15");
    s.toggle_paper(d, x).unwrap();
    assert!(!view_on(&s, "2030-10-15").day.exam.unwrap().has_paper);
    s.toggle_paper(d, x).unwrap();
    assert!(view_on(&s, "2030-10-15").day.exam.unwrap().has_paper);
    assert!(s.toggle_paper(d, d).is_err());
}

#[test]
fn user_choices_survive_a_second_import() {
    let mut s = sample_store();
    let d = day(TODAY);
    let mut r = s.all::<RewardRow>().unwrap()[0].clone();
    r.name = "Two episodes".into();
    s.set_rewards(&[r]).unwrap();
    s.set_enjoyed(&[" Chess ".into(), "Chess".into(), "".into()])
        .unwrap();
    let i = s.all::<Idea>().unwrap()[0].clone();
    s.remove(&i).unwrap();
    s.import_profile(&sample_file(), &BTreeMap::new(), d)
        .unwrap();
    let v = view_on(&s, TODAY);
    assert_eq!(v.rewards["day"], "Two episodes");
    assert_eq!(v.enjoy, ["Chess"]);
    assert!(v.ideas.is_empty());
}

#[test]
fn export_restores_on_a_new_device_and_keeps_newer_rows() {
    let mut a = sample_store();
    let d = day(TODAY);
    a.pour(d, d, "code", Pour::Full).unwrap();
    let e = a.export(d).unwrap();
    let mut b = Store::open_in_memory().unwrap();
    b.restore(&read_export(e.as_bytes()).unwrap()).unwrap();
    assert_eq!(view_on(&b, TODAY).day.poured, 30);
    a.pour(d, d, "code", Pour::Nothing).unwrap();
    a.restore(&read_export(e.as_bytes()).unwrap()).unwrap();
    assert_eq!(view_on(&a, TODAY).day.poured, 0);
}

#[test]
fn damaged_exports_are_refused() {
    let s = sample_store();
    let e = s.export(day(TODAY)).unwrap();
    assert!(read_export(b"{}").is_err());
    assert!(read_export(
        e.replace("\"tier\": \"week\"", "\"tier\": \"decade\"")
            .as_bytes()
    )
    .is_err());
    assert!(read_export(e.replace("\\\"schema\\\":1", "\\\"schema\\\":9").as_bytes()).is_err());
}

#[test]
fn seven_backups_are_kept() {
    let t = tempfile::tempdir().unwrap();
    let s = sample_store();
    let d = day(TODAY);
    for k in 0..9 {
        s.back_up(t.path(), d.plus(k), false).unwrap();
    }
    let l = list_backups(t.path()).unwrap();
    assert_eq!((l.len(), l[0]), (7, d.plus(2)));
    let p = s.back_up(t.path(), d.plus(8), true).unwrap();
    assert!(Store::open(&p).unwrap().profile().unwrap().is_some());
}

#[test]
fn view_fixture_is_current() {
    let mut s = sample_store();
    let d = day(TODAY);
    s.pour(d, d, "course", Pour::Full).unwrap();
    let mut v = serde_json::to_value(view_on(&s, TODAY)).unwrap();
    for x in v["ideas"].as_array_mut().unwrap() {
        x["id"] = "idea-1".into();
    }
    let p = root().join("tests/fixtures/view.json");
    let t = serde_json::to_string_pretty(&v).unwrap() + "\n";
    if std::env::var_os("STREVO_WRITE_FIXTURE").is_some() {
        std::fs::write(&p, &t).unwrap();
    }
    assert!(
        std::fs::read_to_string(&p).unwrap() == t,
        "run with STREVO_WRITE_FIXTURE=1"
    );
}

#[test]
fn the_year_strip_counts_down_before_it_starts() {
    let s = sample_store();
    let v = build_view(&s, day("2029-12-29"), None).unwrap();
    assert_eq!(v.year.title, "2030 starts in 3 days");
    let v = build_view(&s, day("2030-01-01"), None).unwrap();
    assert_eq!(v.year.title, "2030, day 1 of 365");
}

fn pour_course(s: &mut Store, d: &str, v: Pour) -> View {
    s.pour(day(d), day(d), "course", v).unwrap();
    build_view(s, day(d), None).unwrap()
}

#[test]
fn behind_by_one_asks_for_two_and_counts_two() {
    let mut s = sample_store();
    let v = build_view(&s, day("2030-09-07"), None).unwrap();
    assert_eq!(v.day.tasks[0].name, "Online course 1.3 and 1.4");
    assert_eq!(v.day.tasks[0].detail, "2 parts today to finish by 15 Sep");
    let v = pour_course(&mut s, "2030-09-07", Pour::Full);
    assert_eq!(v.day.tasks[0].name, "Online course 1.3 and 1.4");
    assert_eq!(v.goals[0].value, "4 of 12");
    let v = build_view(&s, day("2030-09-08"), None).unwrap();
    assert_eq!(v.day.tasks[0].name, "Online course 2.1");
}

#[test]
fn half_a_pour_counts_half_the_parts() {
    let mut s = sample_store();
    let v = pour_course(&mut s, "2030-09-07", Pour::Half);
    assert_eq!(v.goals[0].value, "3 of 12");
    let mut s = sample_store();
    let v = pour_course(&mut s, "2030-09-03", Pour::Half);
    assert_eq!(v.goals[0].value, "2 of 12");
}

#[test]
fn unticking_removes_the_parts_it_added() {
    let mut s = sample_store();
    pour_course(&mut s, "2030-09-07", Pour::Full);
    let v = pour_course(&mut s, "2030-09-07", Pour::Nothing);
    assert_eq!(v.goals[0].value, "2 of 12");
    assert_eq!(v.day.tasks[0].name, "Online course 1.3 and 1.4");
}

#[test]
fn the_last_day_asks_for_all_that_is_left() {
    let mut s = sample_store();
    let v = build_view(&s, day("2030-09-15"), None).unwrap();
    assert_eq!(v.day.tasks[0].name, "Online course 1.3 to 3.4");
    let v = pour_course(&mut s, "2030-09-15", Pour::Full);
    assert_eq!(v.goals[0].value, "12 of 12");
}

#[test]
fn changing_the_plan_keeps_past_days() {
    let mut s = sample_store();
    pour_course(&mut s, "2030-09-07", Pour::Full);
    let f = String::from_utf8(sample_file()).unwrap();
    let f = f.replace("\"due\": \"2030-09-15\"", "\"due\": \"2030-10-30\"");
    let t = day("2030-09-08");
    let p = BTreeMap::from([("course".to_string(), 4)]);
    s.import_profile(f.as_bytes(), &p, t).unwrap();
    let v = build_view(&s, t, Some(day("2030-09-07"))).unwrap();
    assert_eq!(v.day.tasks[0].name, "Online course 1.3 and 1.4");
    assert_eq!(v.goals[0].value, "4 of 12");
    let v = build_view(&s, t, None).unwrap();
    assert_eq!(v.day.tasks[0].name, "Online course 2.1");
    assert_eq!(s.all::<Log>().unwrap()[0].parts, 2);
}
