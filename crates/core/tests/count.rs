mod common;

use common::{day, sample_store, NOW, TODAY};
use serde_json::Value;
use strevo_core::count::App;
use strevo_core::store::{Peer, Seen, Store};
use strevo_core::sync::Side;
use strevo_core::Day;

const PC: App = App {
    version: "1.0.0",
    system: "windows",
    side: Side::Pc,
};
const PHONE: App = App {
    version: "1.0.0",
    system: "android",
    side: Side::Phone,
};

fn use_for(s: &mut Store, first: Day, n: i64) {
    for k in 0..n {
        s.note_use(first.plus(k)).unwrap();
        s.note_use(first.plus(k)).unwrap();
    }
}

fn pair(s: &mut Store) {
    s.save_peer(&Peer {
        device: "other".into(),
        name: "Secret laptop".into(),
        key_ref: "sync-other".into(),
        seen: Seen::new(),
        address: Some("192.168.1.5:47613".into()),
        synced: Some(NOW),
    })
    .unwrap();
}

#[test]
fn the_question_comes_once_after_seven_days_of_use() {
    let mut s = sample_store();
    use_for(&mut s, day("2030-08-01"), 6);
    assert!(!s.take_count_question(Side::Pc).unwrap());
    s.note_use(day("2030-08-20")).unwrap();
    assert!(s.take_count_question(Side::Pc).unwrap());
    assert!(!s.take_count_question(Side::Pc).unwrap());
}

#[test]
fn an_answer_from_settings_means_no_question() {
    let mut s = sample_store();
    use_for(&mut s, day("2030-08-01"), 9);
    s.set_counting(false).unwrap();
    assert!(!s.take_count_question(Side::Pc).unwrap());
}

#[test]
fn nothing_is_sent_before_yes_or_after_switching_off() {
    let mut s = sample_store();
    use_for(&mut s, day("2030-08-27"), 8);
    let d = day(TODAY);
    assert_eq!(s.take_count_message(d, PC).unwrap(), None);
    assert!(s.take_count_question(Side::Pc).unwrap());
    assert_eq!(s.take_count_message(d, PC).unwrap(), None);
    s.set_counting(true).unwrap();
    assert!(s.take_count_message(d, PC).unwrap().is_some());
    s.set_counting(false).unwrap();
    for k in 0..30 {
        assert_eq!(s.take_count_message(d.plus(k), PC).unwrap(), None);
    }
}

#[test]
fn one_message_a_calendar_week_even_after_a_failure() {
    let mut s = sample_store();
    s.set_counting(true).unwrap();
    let monday = day(TODAY).week_start();
    for w in 0..3 {
        let mut n = 0;
        for k in 0..7 {
            let m = s.take_count_message(monday.plus(w * 7 + k), PC).unwrap();
            n += usize::from(m.is_some());
        }
        assert_eq!(n, 1);
    }
}

#[test]
fn the_message_has_only_the_promised_facts() {
    let mut s = sample_store();
    use_for(&mut s, day("2030-08-24"), 11);
    pair(&mut s);
    s.note_pack().unwrap();
    s.set_counting(true).unwrap();
    let shown = s.count_view(day(TODAY), PC).unwrap().unwrap().message;
    let m = s.take_count_message(day(TODAY), PC).unwrap().unwrap();
    assert_eq!(shown, m);
    let v: Value = serde_json::from_str(&m).unwrap();
    let mut l = Vec::new();
    for k in v.as_object().unwrap().keys() {
        l.push(k.as_str());
    }
    l.sort_unstable();
    assert_eq!(
        l,
        [
            "days",
            "deadlines",
            "focus",
            "installed",
            "pack",
            "sync",
            "system",
            "version"
        ]
    );
    assert_eq!(v["days"], 7);
    assert_eq!((&v["sync"], &v["pack"]), (&true.into(), &true.into()));
    assert_eq!(v["focus"], false);
    let i = day(v["installed"].as_str().unwrap());
    assert_eq!(i, i.week_start());
    assert!(m.len() < 1000);
    assert!(!m.contains(s.device()) && !m.contains("Secret"));
}

#[test]
fn a_paired_phone_leaves_the_counting_to_the_pc() {
    let mut s = sample_store();
    use_for(&mut s, day("2030-08-24"), 9);
    s.set_counting(true).unwrap();
    pair(&mut s);
    assert_eq!(s.take_count_message(day(TODAY), PHONE).unwrap(), None);
    assert!(s.count_view(day(TODAY), PHONE).unwrap().is_none());
    assert!(s.take_count_message(day(TODAY), PC).unwrap().is_some());
}

#[test]
fn the_answer_stays_on_this_device() {
    let mut s = sample_store();
    use_for(&mut s, day("2030-08-24"), 9);
    s.set_counting(true).unwrap();
    let t = s.export(day(TODAY)).unwrap();
    for k in ["\"count\"", "count_asked", "count_use", "used_pack"] {
        assert!(!t.contains(k), "{k} left in the export");
    }
    let b = s.changes_after(&Seen::new(), 10_000_000).unwrap();
    assert!(!serde_json::to_string(&b.changes)
        .unwrap()
        .contains("count_"));
}

#[test]
fn weekly_update_checks_wait_for_the_user_and_a_week() {
    let mut s = Store::open_in_memory().unwrap();
    let d = day(TODAY);
    assert!(!s.take_update_check(d).unwrap());
    s.set_weekly_check(true).unwrap();
    assert!(s.take_update_check(d).unwrap());
    assert!(!s.take_update_check(d.plus(6)).unwrap());
    assert!(s.take_update_check(d.plus(7)).unwrap());
    s.set_weekly_check(false).unwrap();
    assert!(!s.take_update_check(d.plus(30)).unwrap());
}

#[test]
fn a_found_update_is_forgotten_once_it_is_installed() {
    let mut s = Store::open_in_memory().unwrap();
    s.set_update_found("1.10.0").unwrap();
    assert_eq!(s.update_found("1.9.9").unwrap().as_deref(), Some("1.10.0"));
    assert_eq!(s.update_found("1.10.0").unwrap(), None);
    s.set_update_found("<b>9</b>").unwrap();
    assert_eq!(s.update_found("1.0.0").unwrap(), None);
}
