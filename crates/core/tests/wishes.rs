mod common;

use common::{day, same_fixture, sample_file, sample_store, NOW, TODAY};
use std::collections::BTreeMap;
use strevo_core::full::{build_full_view, FullView, WishList};
use strevo_core::planner::Pour;
use strevo_core::store::*;
use strevo_core::Day;

fn see(s: &Store, today: Day, d: Day) -> FullView {
    build_full_view(s, today, Some(d), NOW).unwrap()
}

fn draft(name: &str) -> WishDraft {
    WishDraft {
        id: None,
        tier: Tier::Day,
        name: name.into(),
        place: Place::Any,
        timer_minutes: None,
        once: false,
    }
}

fn add(s: &mut Store, x: WishDraft) -> String {
    let n = x.name.clone();
    s.save_wish(day(TODAY), &x).unwrap();
    id_of(s, &n)
}

fn id_of(s: &Store, name: &str) -> String {
    for w in s.all::<Wish>().unwrap() {
        if w.name == name {
            return w.id;
        }
    }
    panic!("no {name}");
}

fn names(l: &WishList) -> Vec<&str> {
    let mut r = Vec::new();
    for w in &l.wishes {
        r.push(w.name.as_str());
    }
    r
}

fn plain_store() -> Store {
    let mut s = sample_store();
    for w in s.all::<Wish>().unwrap() {
        s.delete_wish(day(TODAY), &w.id).unwrap();
    }
    s
}

fn fill(s: &mut Store, d: Day) {
    for t in see(s, d, d).view.day.tasks {
        s.pour(d, d, &t.id, Pour::Full).unwrap();
    }
}

fn shown(s: &Store, d: Day) -> String {
    see(s, d, d).view.shelf[0].name.clone()
}

#[test]
fn an_empty_list_asks_and_blocks_nothing() {
    let mut s = plain_store();
    let d = day(TODAY);
    let v = see(&s, d, d);
    assert!(v.wishes[0].is_empty && v.wishes[1].is_empty && v.wishes[2].is_empty);
    assert_eq!(v.view.shelf[0].name, "Add something worth filling this for");
    assert_eq!(v.view.day.reward_line, v.view.shelf[0].name);
    fill(&mut s, d);
    assert!(see(&s, d, d).view.day.is_full);
    assert!(s.claim_reward(d, NOW, d, Tier::Day).is_err());
    add(&mut s, draft("Tea"));
    s.claim_reward(d, NOW, d, Tier::Day).unwrap();
}

#[test]
fn the_first_wish_is_picked_and_the_pick_can_change() {
    let mut s = plain_store();
    let d = day(TODAY);
    add(&mut s, draft("Tea"));
    let b = add(&mut s, draft("Chess"));
    assert_eq!(shown(&s, d), "Tea");
    s.pick_wish(d, &b).unwrap();
    let v = see(&s, d, d);
    assert_eq!(v.view.shelf[0].name, "Chess");
    assert_eq!(v.view.day.reward_line, "Fill it for: Chess");
    assert_eq!(v.wishes[0].wishes[1].picked, Some("Filling for this"));
    assert_eq!(v.wishes[0].wishes[0].picked, None);
}

#[test]
fn a_full_bottle_holds_its_pick_until_opened() {
    let mut s = plain_store();
    let d = day(TODAY);
    let a = add(&mut s, draft("Tea"));
    let b = add(&mut s, draft("Chess"));
    fill(&mut s, d);
    let v = see(&s, d, d);
    assert!(v.wishes[0].lock_note.is_some() && v.wishes[0].wishes[0].is_held);
    assert!(s.pick_wish(d, &b).is_err());
    assert!(s.delete_wish(d, &a).is_err());
    let mut x = draft("Better tea");
    x.id = Some(a.clone());
    assert!(s.save_wish(d, &x).is_err());
    s.move_wish(d, &b, true).unwrap();
    assert_eq!(shown(&s, d), "Tea");
    s.claim_reward(d, NOW, d, Tier::Day).unwrap();
    assert!(s.claim_reward(d, NOW, d, Tier::Day).is_err());
    s.pick_wish(d, &b).unwrap();
    assert_eq!(shown(&s, d), "Tea");
    assert_eq!(shown(&s, d.plus(1)), "Chess");
}

#[test]
fn yesterdays_full_bottle_keeps_yesterdays_pick() {
    let mut s = plain_store();
    let (d, n) = (day(TODAY), day(TODAY).plus(1));
    add(&mut s, draft("Tea"));
    let b = add(&mut s, draft("Chess"));
    fill(&mut s, d);
    s.pick_wish(n, &b).unwrap();
    assert_eq!(shown(&s, n), "Chess");
    assert_eq!(see(&s, n, d).view.shelf[0].name, "Tea");
    s.claim_reward(n, NOW, d, Tier::Day).unwrap();
    assert_eq!(s.all::<RewardClaim>().unwrap()[0].name, "Tea");
}

#[test]
fn just_once_is_enjoyed_and_the_next_one_is_picked() {
    let mut s = plain_store();
    let d = day(TODAY);
    add(&mut s, draft("Tea"));
    let b = add(
        &mut s,
        WishDraft {
            once: true,
            timer_minutes: Some(90),
            ..draft("Concert")
        },
    );
    add(&mut s, draft("Chess"));
    s.pick_wish(d, &b).unwrap();
    fill(&mut s, d);
    s.claim_reward(d, NOW, d, Tier::Day).unwrap();
    let v = see(&s, d, d);
    assert_eq!(names(&v.wishes[0]), ["Tea", "Chess"]);
    assert_eq!(v.wishes[0].enjoyed[0].name, "Concert");
    assert!(v.wishes[0].enjoyed[0].date.contains("Sep"));
    assert_eq!(v.view.shelf[0].name, "Concert");
    assert_eq!(v.view.timer.unwrap().ends, NOW.plus_minutes(90).millis());
    assert_eq!(shown(&s, d.plus(1)), "Chess");
    assert!(s.delete_wish(d, &b).is_err() && s.pick_wish(d, &b).is_err());
}

#[test]
fn every_time_stays_in_the_list() {
    let mut s = plain_store();
    let d = day(TODAY);
    add(&mut s, draft("Tea"));
    for k in 0..2 {
        let x = d.plus(k);
        fill(&mut s, x);
        s.claim_reward(x, NOW, x, Tier::Day).unwrap();
    }
    let v = see(&s, d.plus(2), d.plus(2));
    assert_eq!(names(&v.wishes[0]), ["Tea"]);
    assert!(v.wishes[0].enjoyed.is_empty());
    assert_eq!(s.all::<RewardClaim>().unwrap().len(), 2);
}

#[test]
fn wishes_can_be_edited_moved_and_deleted() {
    let mut s = plain_store();
    let d = day(TODAY);
    let a = add(&mut s, draft("Tea"));
    add(&mut s, draft("Chess"));
    let c = add(&mut s, draft("Film"));
    s.move_wish(d, &c, true).unwrap();
    s.move_wish(d, &a, true).unwrap();
    assert_eq!(names(&see(&s, d, d).wishes[0]), ["Tea", "Film", "Chess"]);
    let x = WishDraft {
        id: Some(c),
        once: true,
        timer_minutes: Some(120),
        ..draft("Long film")
    };
    s.save_wish(d, &x).unwrap();
    let v = see(&s, d, d);
    assert_eq!(v.wishes[0].wishes[1].detail, "Just once, 120 min");
    s.delete_wish(d, &a).unwrap();
    let v = see(&s, d, d);
    assert_eq!(names(&v.wishes[0]), ["Long film", "Chess"]);
    assert_eq!(v.view.shelf[0].name, "Long film");
    let x = WishDraft {
        id: Some(id_of(&s, "Chess")),
        tier: Tier::Week,
        ..draft("Chess club")
    };
    s.save_wish(d, &x).unwrap();
    assert_eq!(names(&see(&s, d, d).wishes[1]), ["Chess club"]);
}

#[test]
fn day_wishes_follow_the_place() {
    let mut s = plain_store();
    let d = day(TODAY);
    add(&mut s, draft("Tea"));
    assert!(!see(&s, d, d).has_places);
    s.set_flag(AT_HOME, true, true).unwrap();
    let h = add(
        &mut s,
        WishDraft {
            place: Place::Home,
            ..draft("Games")
        },
    );
    assert_eq!(shown(&s, d), "Tea");
    s.pick_wish(d, &h).unwrap();
    let v = see(&s, d, d);
    assert!(v.has_places && v.view.at_home);
    assert_eq!(v.view.shelf[0].name, "Games");
    assert_eq!(
        (v.wishes[0].wishes[0].picked, v.wishes[0].wishes[1].picked),
        (
            Some("Filling for this away from home"),
            Some("Filling for this")
        )
    );
    s.set_flag(AT_HOME, false, true).unwrap();
    assert_eq!(shown(&s, d), "Tea");
}

#[test]
fn wrong_wishes_are_refused() {
    let mut s = plain_store();
    let d = day(TODAY);
    for x in [
        draft(" "),
        draft(&"x".repeat(201)),
        WishDraft {
            timer_minutes: Some(0),
            ..draft("Tea")
        },
        WishDraft {
            timer_minutes: Some(721),
            ..draft("Tea")
        },
        WishDraft {
            id: Some("nothing".into()),
            ..draft("Tea")
        },
    ] {
        assert!(s.save_wish(d, &x).is_err());
    }
}

#[test]
fn a_second_import_keeps_wishes_even_when_all_are_gone() {
    let d = day(TODAY);
    for keep in [true, false] {
        let mut s = plain_store();
        if keep {
            add(&mut s, draft("Tea"));
        }
        s.import_profile(&sample_file(), &BTreeMap::new(), d)
            .unwrap();
        let v = see(&s, d, d);
        assert_eq!(v.wishes[0].wishes.len(), usize::from(keep));
        assert!(v.wishes[1].is_empty && v.wishes[2].is_empty);
    }
}

#[test]
fn an_older_export_brings_its_rewards_as_wishes() {
    let mut a = sample_store();
    let d = day(TODAY);
    fill(&mut a, d);
    a.claim_reward(d, NOW, d, Tier::Day).unwrap();
    let mut e: serde_json::Value = serde_json::from_str(&a.export(d).unwrap()).unwrap();
    e["version"] = 1.into();
    let t = e["tables"].as_object_mut().unwrap();
    t.remove("wish");
    t.remove("wish_pick");
    t["reward_claim"][0]
        .as_object_mut()
        .unwrap()
        .remove("wish_id");
    t["reward"] = serde_json::json!([
        {"tier": "day", "name": "One episode", "timer_minutes": 40, "updated": "1", "device": "a", "deleted": 0},
    ]);
    let mut b = Store::open_in_memory().unwrap();
    b.restore(&read_export(e.to_string().as_bytes()).unwrap())
        .unwrap();
    let v = see(&b, d, d);
    assert_eq!(names(&v.wishes[0]), ["One episode"]);
    let c = b.all::<RewardClaim>().unwrap();
    assert_eq!(c[0].wish_id, Some(id_of(&b, "One episode")));
    let mut b = Store::open_in_memory().unwrap();
    let e = a.export(d).unwrap();
    b.restore(&read_export(e.as_bytes()).unwrap()).unwrap();
    assert_eq!(b.all::<Wish>().unwrap().len(), 4);
}

#[test]
fn setup_names_the_first_wishes() {
    let mut s = sample_store();
    let d = day(TODAY);
    let row = |tier, name: &str| RewardRow {
        tier,
        name: name.into(),
        timer_minutes: None,
    };
    let l = [
        row(Tier::Day, "Reels, 30 minutes"),
        row(Tier::DayHome, ""),
        row(Tier::Week, "Treat meal"),
        row(Tier::Month, ""),
    ];
    for _ in 0..2 {
        s.set_rewards(d, &l).unwrap();
        let v = see(&s, d, d);
        assert_eq!(names(&v.wishes[0]), ["Reels, 30 minutes"]);
        assert_eq!(v.wishes[0].wishes[0].detail, "Every time, 30 min");
        assert_eq!(names(&v.wishes[1]), ["Treat meal"]);
        assert!(v.wishes[2].is_empty && !v.has_places);
    }
}

#[test]
fn wishes_fixture_is_current() {
    let s = sample_store();
    let d = day(TODAY);
    let mut v = serde_json::to_value(see(&s, d, d).wishes).unwrap();
    for (k, b) in v.as_array_mut().unwrap().iter_mut().enumerate() {
        for (n, w) in b["wishes"].as_array_mut().unwrap().iter_mut().enumerate() {
            w["id"] = format!("wish-{k}-{n}").into();
        }
    }
    same_fixture("wishes.json", &v);
}
