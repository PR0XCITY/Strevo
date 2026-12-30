mod common;

use common::{day, root, same_fixture, NOW, TODAY};
use proptest::prelude::*;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use strevo_core::food::*;
use strevo_core::full::build_full_view;
use strevo_core::glance::build_glance;
use strevo_core::store::*;
use strevo_core::Day;

fn list_text() -> String {
    std::fs::read_to_string(root().join("tests/fixtures/food-list.json")).unwrap()
}

fn t() -> Day {
    day(TODAY)
}

fn bring(s: &mut Store, text: &str) -> Vec<Put> {
    let u = s.plan_food(text, t()).unwrap();
    s.put_food(&u.puts).unwrap()
}

fn kitchen() -> Store {
    let mut s = Store::open_in_memory().unwrap();
    s.set_flag(SETUP_DONE, true, false).unwrap();
    bring(&mut s, &list_text());
    s
}

fn pick(l: &[(&str, f64)]) -> Vec<PickDraft> {
    let mut r = Vec::new();
    for (k, qty) in l {
        r.push(PickDraft {
            key: (*k).into(),
            qty: *qty,
        });
    }
    r
}

fn log(s: &mut Store, back: i64, slot: Slot, l: &[(&str, f64)]) {
    s.save_food_log(t(), t().plus(-back), slot, &pick(l))
        .unwrap();
}

fn see(s: &Store) -> FoodView {
    see_on(s, t())
}

fn see_on(s: &Store, d: Day) -> FoodView {
    build_full_view(s, t(), Some(d), NOW).unwrap().food.unwrap()
}

fn say(s: &Store, text: &str) -> String {
    s.plan_food(text, t()).unwrap_err().to_string()
}

type Eaten = &'static [(&'static str, f64)];

struct Case {
    what: &'static str,
    slot: Slot,
    place: Spot,
    logs: &'static [(i64, Slot, Eaten)],
    want: &'static [(&'static str, &'static str)],
}

const CASES: &[Case] = &[
    Case {
        what: "only this slot and this place, most reach first",
        slot: Slot::Dinner,
        place: Spot::College,
        logs: &[],
        want: &[
            ("salmon-plate", "The most protein"),
            ("stew-plate", "The most fibre"),
            ("schnitzel-plate", "7 g of fibre"),
            ("omelette-night", "2 g of fibre"),
        ],
    },
    Case {
        what: "home has its own meals",
        slot: Slot::Dinner,
        place: Spot::Home,
        logs: &[],
        want: &[
            ("salmon-plate", "The most protein"),
            ("home-stew", "The most fibre"),
            ("stew-plate", "25 g of fibre"),
            ("omelette-night", "2 g of fibre"),
        ],
    },
    Case {
        what: "yolks already eaten today count",
        slot: Slot::Dinner,
        place: Spot::College,
        logs: &[(0, Slot::Breakfast, &[("whole-egg", 1.0)])],
        want: &[
            ("salmon-plate", "The most protein"),
            ("stew-plate", "The most fibre"),
            ("schnitzel-plate", "7 g of fibre"),
        ],
    },
    Case {
        what: "whites count inside one meal only",
        slot: Slot::Breakfast,
        place: Spot::College,
        logs: &[(1, Slot::Dinner, &[("white", 3.0)])],
        want: &[
            ("egg-toast", "The most protein"),
            ("pear-toast", "The most fibre"),
        ],
    },
    Case {
        what: "a meal from yesterday goes down",
        slot: Slot::Dinner,
        place: Spot::College,
        logs: &[(
            1,
            Slot::Dinner,
            &[("salmon", 1.0), ("couscous", 1.0), ("peas", 1.0)],
        )],
        want: &[
            ("stew-plate", "The most fibre"),
            ("schnitzel-plate", "7 g of fibre"),
            ("omelette-night", "2 g of fibre"),
            ("salmon-plate", "You had this yesterday"),
        ],
    },
    Case {
        what: "two days ago does not lower it",
        slot: Slot::Dinner,
        place: Spot::College,
        logs: &[(
            2,
            Slot::Dinner,
            &[("salmon", 1.0), ("couscous", 1.0), ("peas", 1.0)],
        )],
        want: &[
            ("salmon-plate", "The most protein"),
            ("stew-plate", "The most fibre"),
            ("schnitzel-plate", "7 g of fibre"),
            ("omelette-night", "2 g of fibre"),
        ],
    },
    Case {
        what: "fried once a day is enough",
        slot: Slot::Dinner,
        place: Spot::College,
        logs: &[(0, Slot::Snack, &[("crisps", 1.0)])],
        want: &[
            ("salmon-plate", "The most protein"),
            ("stew-plate", "The most fibre"),
            ("omelette-night", "2 g of fibre"),
            ("schnitzel-plate", "You already had something fried today"),
        ],
    },
    Case {
        what: "with both targets reached, fibre decides",
        slot: Slot::Dinner,
        place: Spot::College,
        logs: &[(0, Slot::Lunch, &[("salmon", 8.0), ("porridge", 1.0)])],
        want: &[
            ("stew-plate", "The most fibre"),
            ("salmon-plate", "The most protein"),
            ("schnitzel-plate", "Gets you to your protein"),
            ("omelette-night", "Gets you to your protein"),
        ],
    },
    Case {
        what: "the usual meal stays, also after yesterday",
        slot: Slot::Lunch,
        place: Spot::College,
        logs: &[(1, Slot::Lunch, &[("porridge", 1.0)])],
        want: &[("usual-lunch", "Your usual")],
    },
];

#[test]
fn every_suggestion_rule_holds() {
    for c in CASES {
        let mut s = kitchen();
        for (back, slot, l) in c.logs {
            log(&mut s, *back, *slot, l);
        }
        let p = s.pantry_at(t()).unwrap();
        let q = Question {
            date: t(),
            slot: c.slot,
            place: c.place,
            target: p.targets.at(c.place),
            rules: &p.rules,
            foods: &p.foods,
            meals: &p.meals,
            logs: &p.logs,
        };
        let l = suggest_meals(&q);
        let mut got = Vec::new();
        for x in &l {
            got.push((x.meal.id.as_str(), x.reason.as_str()));
        }
        assert_eq!(got, c.want, "{}", c.what);
    }
}

#[test]
fn whites_already_in_this_meal_count() {
    let s = kitchen();
    let mut p = s.pantry_at(t()).unwrap();
    p.logs = vec![FoodLog {
        date: t(),
        slot: Slot::Breakfast,
        items: vec![FoodItem::of(&p.foods["white"], 2.0)],
    }];
    let q = Question {
        date: t(),
        slot: Slot::Breakfast,
        place: Spot::College,
        target: None,
        rules: &p.rules,
        foods: &p.foods,
        meals: &p.meals,
        logs: &p.logs,
    };
    let l = suggest_meals(&q);
    assert_eq!(l.len(), 1);
    assert_eq!(l[0].meal.id, "pear-toast");
}

#[test]
fn a_usual_meal_leads_its_slot() {
    let mut s = kitchen();
    bring(
        &mut s,
        r#"{"meals":[{"id":"big-lunch","name":"Big lunch","slot":"lunch","items":[{"food":"salmon","qty":4}]}]}"#,
    );
    log(&mut s, 0, Slot::Breakfast, &[("toast", 1.0)]);
    let v = see(&s);
    assert_eq!(v.next, Some(Slot::Lunch));
    assert_eq!(v.ideas[0].name, "Porridge bowl");
    assert_eq!(v.ideas[1].name, "Big lunch");
    assert_eq!(v.slots[1].detail, "your porridge bowl");
}

#[test]
fn the_day_reads_like_the_picture() {
    let mut s = kitchen();
    let v = see(&s);
    assert_eq!(v.title, "Start with breakfast");
    log(
        &mut s,
        0,
        Slot::Breakfast,
        &[("whole-egg", 2.0), ("toast", 1.5)],
    );
    log(&mut s, 0, Slot::Lunch, &[("porridge", 1.5)]);
    log(&mut s, 0, Slot::Snack, &[("pear", 0.5), ("toast", 1.0)]);
    let v = see(&s);
    assert_eq!(v.title, "Dinner and your night cocoa are left");
    assert_eq!(
        v.line,
        "61 g of protein to go. The first one gets you there."
    );
    assert_eq!(v.heading, "For dinner");
    assert_eq!(v.slots[0].detail, "whole egg and toast");
    assert_eq!(v.slots[1].detail, "porridge bowl");
    assert_eq!(v.slots[0].energy.as_deref(), Some("285 kcal"));
    assert_eq!(v.slots[3].detail, "not logged yet");
    assert_eq!(v.slots[4].usual.as_ref().unwrap()[0].key, "cocoa");
    let mut l = Vec::new();
    for x in &v.sums {
        l.push(format!("{} {} {}", x.name, x.now, x.of));
    }
    assert_eq!(
        l,
        [
            "Protein 39 of 100 g",
            "Energy 875 of about 2,000 kcal",
            "Fibre 18 of 25 g"
        ]
    );
    assert_eq!(v.floor.as_deref(), Some("Stay above 1,800."));
    assert!(v.offer.is_none());
    same_fixture("food.json", &v);
}

#[test]
fn a_low_day_gets_a_calm_offer_after_dinner() {
    let mut s = kitchen();
    log(&mut s, 0, Slot::Breakfast, &[("salmon", 6.5)]);
    assert!(see(&s).offer.is_none());
    log(&mut s, 0, Slot::Dinner, &[("toast", 2.0)]);
    let o = see(&s).offer.unwrap();
    assert_eq!(
        o.line,
        "Today looks set to end under 1,800 kcal. There is room for this:"
    );
    let x = o.idea.unwrap();
    assert_eq!((x.name.as_str(), x.slot), ("Pear and toast", Slot::Snack));
    let mut l = Vec::new();
    for p in &x.picks {
        l.push((p.key.as_str(), p.qty));
    }
    s.save_food_log(t(), t(), x.slot, &pick(&l)).unwrap();
    assert!(see(&s).offer.is_none());

    let mut s = kitchen();
    log(&mut s, 0, Slot::Dinner, &[("toast", 1.0)]);
    log(&mut s, 0, Slot::Snack, &[("pear", 1.0)]);
    log(&mut s, 0, Slot::Night, &[("cocoa", 1.0)]);
    let v = see(&s);
    assert_eq!(v.title, "Your meals are in");
    let x = v.offer.unwrap().idea.unwrap();
    assert_eq!((x.name.as_str(), x.slot), ("Night cocoa", Slot::Night));
    assert_eq!(x.picks[0].qty, 2.0);
}

#[test]
fn a_night_meal_logged_early_keeps_dinner_open() {
    let mut s = kitchen();
    log(&mut s, 0, Slot::Night, &[("cocoa", 1.0)]);
    let v = see(&s);
    assert_eq!(
        (v.next, v.title.as_str()),
        (Some(Slot::Dinner), "Dinner is left")
    );
    assert!(v.offer.is_none() && v.ideas.len() > 2);
    log(&mut s, 0, Slot::Dinner, &[("toast", 1.0)]);
    let v = see(&s);
    assert_eq!((v.next, v.title.as_str()), (None, "Your meals are in"));
}

#[test]
fn passing_the_target_shows_only_the_number() {
    let mut s = kitchen();
    log(&mut s, 0, Slot::Breakfast, &[("salmon", 20.0)]);
    let v = see(&s);
    assert_eq!(v.line, "440 g of protein today.");
    assert_eq!((v.sums[1].percent, v.sums[1].now.as_str()), (100, "4,000"));
    let text = serde_json::to_string(&v).unwrap().to_lowercase();
    for w in [
        "good", "bad", "cheat", "burn", "earned", "over ", "deficit", "streak", " left\"",
    ] {
        assert!(!text.contains(w), "{w}");
    }
}

#[test]
fn half_amounts_and_long_names_work() {
    let mut s = kitchen();
    let name = "N".repeat(MOST_FOOD_NAME);
    let mut x = FoodDraft {
        id: None,
        name: name.clone(),
        unit: "1".into(),
        step: 0.5,
        kcal: 101.0,
        protein: 0.0,
        fat: 0.0,
        carb: 0.0,
        fibre: 0.0,
        tags: Vec::new(),
    };
    s.save_food(&x).unwrap();
    assert!(s.save_food(&x).is_err());
    let id = "n".repeat(60);
    log(&mut s, 0, Slot::Lunch, &[(&id, 0.5), ("toast", 0.5)]);
    assert_eq!(see(&s).slots[1].energy.as_deref(), Some("96 kcal"));
    x.name.push('N');
    assert!(s.save_food(&x).is_err());
    x.name = "Rye\nbread".into();
    assert!(s.save_food(&x).is_err());
    for qty in [0.0, -1.0, 100.5, f64::NAN, f64::INFINITY] {
        let l = pick(&[("toast", qty)]);
        assert!(s.save_food_log(t(), t(), Slot::Snack, &l).is_err(), "{qty}");
    }
}

#[test]
fn nothing_and_two_hundred_foods_both_open() {
    let mut s = Store::open_in_memory().unwrap();
    s.set_flag(FOOD_ON, true, false).unwrap();
    let v = see(&s);
    assert!(v.is_empty && v.ideas.is_empty() && v.quiet.is_some() && v.line.is_empty());
    assert_eq!(v.sums[0].of, "g");
    let mut l = Vec::new();
    for n in 0..200 {
        l.push(
            json!({ "id": format!("f{n}"), "name": format!("Food {n}"), "unit": "1", "kcal": n }),
        );
    }
    bring(&mut s, &json!({ "foods": l }).to_string());
    let v = see(&s);
    assert_eq!((v.foods.len(), v.chips.len()), (200, 0));
}

#[test]
fn food_starts_off_and_starts_with_estimates() {
    let mut s = Store::open_in_memory().unwrap();
    assert!(!s.is_food_on().unwrap());
    assert!(build_full_view(&s, t(), None, NOW).unwrap().food.is_none());
    let back = s.set_food(true).unwrap();
    let v = see(&s);
    assert!(v.foods.len() > 20 && v.targets.college.is_none() && v.meals.is_empty());
    for f in &v.foods {
        assert!(f.is_estimate, "{}", f.name);
    }
    s.put_food(&back).unwrap();
    assert!(!s.is_food_on().unwrap() && s.all::<Food>().unwrap().is_empty());
    s.set_food(true).unwrap();
    assert!(s.all::<Food>().unwrap().is_empty());
}

#[test]
fn a_changed_food_leaves_past_days_alone() {
    let mut s = kitchen();
    log(&mut s, 1, Slot::Dinner, &[("toast", 2.0)]);
    let u = s
        .plan_food(r#"{"foods":[{"id":"toast","kcal":120}]}"#, t())
        .unwrap();
    assert_eq!(u.changes.len(), 1);
    let c = &u.changes[0];
    assert_eq!((c.name.as_str(), c.kind), ("Toast", ChangeKind::Changed));
    assert_eq!(c.parts.len(), 1);
    assert_eq!(
        (c.parts[0].old.as_str(), c.parts[0].new.as_str()),
        ("90 kcal", "120 kcal")
    );
    let back = s.put_food(&u.puts).unwrap();
    let y = t().plus(-1);
    assert_eq!(see_on(&s, y).slots[3].energy.as_deref(), Some("180 kcal"));
    log(&mut s, 1, Slot::Dinner, &[("toast", 3.0)]);
    assert_eq!(see_on(&s, y).slots[3].energy.as_deref(), Some("270 kcal"));
    log(&mut s, 0, Slot::Dinner, &[("toast", 2.0)]);
    assert_eq!(see(&s).slots[3].energy.as_deref(), Some("240 kcal"));
    s.put_food(&back).unwrap();
    assert_eq!(s.find::<Food>(&["toast"]).unwrap().unwrap().kcal, 90.0);
    bring(
        &mut s,
        &format!(r#"{{"logs":[{{"date":"{y}","slot":"dinner","remove":true}}]}}"#),
    );
    assert!(!see_on(&s, y).slots[3].is_full);
}

#[test]
fn parts_that_are_missing_stay() {
    let mut s = kitchen();
    bring(
        &mut s,
        r#"{"targets":{"college":{"fibre":28}},"rules":{"yolksPerDay":null},"homeUntil":"2030-09-05"}"#,
    );
    let p = s.pantry(None).unwrap();
    let c = p.targets.college.unwrap();
    assert_eq!((c.kcal, c.fibre, c.fat), (2000.0, Some(28.0), Some(60.0)));
    assert_eq!(
        (p.rules.egg_whites_per_meal, p.rules.yolks_per_day),
        (Some(3), None)
    );
    assert_eq!((p.foods.len(), p.meals.len()), (12, 11));
    let v = see(&s);
    assert!(v.targets.is_home);
    assert_eq!(v.floor.as_deref(), Some("Stay above 2,000."));
    s.set_food_place(false).unwrap();
    assert!(!see(&s).targets.is_home);
    s.set_flag(AT_HOME, true, false).unwrap();
    assert!(see(&s).targets.is_home);
}

#[test]
fn mistakes_name_the_line_and_save_nothing() {
    let s = kitchen();
    let before = s.export(t()).unwrap();
    let cases: &[(&str, &str)] = &[
        ("", "There is nothing in it."),
        ("{\n \"foods\": [\n  { \"id\": \"toast\" \"kcal\": 3 }\n ]\n}", "Line 3: A comma"),
        ("{\"foods\":[{\"id\":\"toast\",", "Line 1: The text stops too early"),
        ("{\n\"foods\": [\n{ \"id\": \"toast\",\n  \"kcal\": \"many\" }\n]}", "Line 4, toast: This should be a number, but it is the text \"many\"."),
        ("{\n\"foods\": [\n{ \"id\": \"toast\",\n  \"kcal\": -4 }\n]}", "Line 4, toast: The calories must be from 0 to 5,000."),
        ("{\n\"foods\": [\n{ \"id\": \"toast\", \"kcal\": 1 },\n{ \"id\": \"toast\", \"kcal\": 2 }]}", "Line 4, toast: This is there twice."),
        ("{\n\"foods\": [\n{ \"id\": \"rye\", \"name\": \"Rye\", \"unit\": \"1\" }]}", "Line 3, rye: \"kcal\" is missing."),
        ("{\"foods\":[{\"name\":\"Rye\"}]}", "Line 1: \"id\" is missing."),
        ("{\"foods\":[{\"id\":\"a b\",\"name\":\"Rye\",\"unit\":\"1\",\"kcal\":1}]}", "Line 1, a b: An id is"),
        ("{\"foods\":[{\"id\":\"toast\",\"colour\":\"red\"}]}", "Line 1, toast: Strevo does not know \"colour\" here."),
        ("{\"foods\":[{\"id\":\"toast\",\"remove\":true}]}", "Line 1, toast: The meal \"Eggs on toast\" uses it."),
        ("{\"semester\":{}}", "Line 1: Strevo does not know \"semester\" here."),
        ("{\"schema\":2}", "Line 1: This is for a newer Strevo."),
        ("{\"slots\":[\"lunch\"]}", "Line 1: The slots are"),
        ("{\n\"targets\":{\"college\":{\n\"kcal\":1400}}}", "Line 3, targets away from home: The daily calories must be from 1,500 to 8,000."),
        ("{\"targets\":{\"home\":{\"least\":1200}}}", "Line 1, targets at home: The least calories a day must be from 1,500 to 2,300."),
        ("{\"rules\":{\"yolksPerDay\":51}}", "Line 1, rules: The yolksPerDay rule"),
        ("{\"rules\":{\"yolksPerDay\":1.5}}", "Line 1, rules: This should be a whole number, but it is"),
        ("{\"homeUntil\":\"soon\"}", "Line 1: "),
        ("{\"meals\":[{\"id\":\"m\",\"name\":\"M\",\"slot\":\"tea\",\"items\":[]}]}", "Line 1, m: \"tea\" is not known here. Use breakfast,"),
        ("{\"meals\":[{\"id\":\"m\",\"name\":\"M\",\"slot\":\"lunch\",\"items\":[]}]}", "Line 1, m: A meal has 1 to 30 foods."),
        ("{\"meals\":[{\"id\":\"m\",\"name\":\"M\",\"slot\":\"lunch\",\"items\":[{\"food\":\"cake\",\"qty\":1}]}]}", "Line 1, m: There is no food with the id \"cake\"."),
        ("{\"logs\":[{\"date\":\"2030-09-04\",\"slot\":\"lunch\",\"items\":[{\"food\":\"toast\",\"qty\":1}]}]}", "Line 1, lunch on 2030-09-04: That day has not started yet."),
        ("{\"logs\":[{\"date\":\"2030-09-03\",\"slot\":\"lunch\",\"items\":[{\"name\":\"Cake\",\"qty\":1}]}]}", "Line 1, lunch on 2030-09-03: Give a known food,"),
        ("{\"logs\":[{\"date\":\"2030-09-03\",\"slot\":\"lunch\",\"items\":[{\"food\":\"toast\",\"qty\":1},{\"food\":\"toast\",\"qty\":1}]}]}", "Line 1, lunch on 2030-09-03: Toast is there twice."),
        ("[1,2]", "Line 1: This should be"),
        ("\"text\"", "Line 1: This should be a block in curly brackets"),
    ];
    for (text, want) in cases {
        let m = say(&s, text);
        assert!(m.starts_with(want), "{text}\n{m}");
        assert!(!m.contains('`') && !m.contains("expected"), "{m}");
    }
    let good = r#"{"foods":[{"id":"rye","name":"Rye","unit":"1","kcal":1}],"logs":[{"date":"2031-01-01","slot":"lunch","items":[]}]}"#;
    assert!(s.plan_food(good, t()).is_err());
    assert!(say(&s, &" ".repeat(1_000_001)).contains("larger than 1 MB"));
    assert!(s.plan_food(&"[".repeat(500_000), t()).is_err());
    assert_eq!(s.export(t()).unwrap(), before);
}

#[test]
fn a_block_from_a_chat_and_repeats_are_fine() {
    let mut s = kitchen();
    let text = "```json\n{\"foods\":[{\"id\":\"rye\",\"name\":\"Rye\",\"unit\":\"1 slice\",\"kcal\":85}]}\n```\n";
    let u = s.plan_food(text, t()).unwrap();
    assert_eq!(u.changes[0].kind, ChangeKind::New);
    s.put_food(&u.puts).unwrap();
    assert!(s.plan_food(text, t()).unwrap().changes.is_empty());
    let gone = r#"{"foods":[{"id":"rye","remove":true}]}"#;
    bring(&mut s, gone);
    assert!(s.plan_food(gone, t()).unwrap().changes.is_empty());
    assert!(s
        .plan_food("```\n{\n\"foods\": 1}\n```", t())
        .unwrap_err()
        .to_string()
        .starts_with("Line 3: This should be a list"));
}

#[test]
fn what_goes_out_goes_back_in_and_changes_nothing() {
    let mut s = kitchen();
    log(
        &mut s,
        0,
        Slot::Breakfast,
        &[("whole-egg", 1.0), ("toast", 0.5)],
    );
    log(&mut s, 6, Slot::Night, &[("cocoa", 1.0)]);
    log(&mut s, 20, Slot::Night, &[("cocoa", 2.0)]);
    bring(
        &mut s,
        r#"{"logs":[{"date":"2030-09-03","slot":"lunch","items":[{"name":"Birthday \"cake\"","unit":"1 slice","qty":1.5,"kcal":310.25}]}]}"#,
    );
    bring(&mut s, r#"{"foods":[{"id":"toast","kcal":120.5}]}"#);
    for (days, n) in [(0, 0), (7, 3), (30, 4)] {
        let p = s.pantry(None).unwrap();
        let text = share_text(&p, t(), days).unwrap();
        let v: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v["logs"].as_array().map_or(0, Vec::len), n);
        let u = s.plan_food(&text, t()).unwrap();
        assert!(u.changes.is_empty() && u.puts.is_empty(), "{:?}", u.changes);
        let mut b = Store::open_in_memory().unwrap();
        bring(&mut b, &text);
        let q = b.pantry(None).unwrap();
        assert_eq!((q.foods, q.meals), (p.foods, p.meals));
        assert_eq!((q.targets, q.rules, q.note), (p.targets, p.rules, p.note));
    }
}

#[test]
fn an_undo_puts_everything_back() {
    let mut s = kitchen();
    log(&mut s, 0, Slot::Lunch, &[("toast", 1.0)]);
    let before = s.pantry(None).unwrap();
    let back = bring(
        &mut s,
        r#"{"note":null,"targets":{"home":{"kcal":2500}},"rules":{"yolksPerDay":9},
        "foods":[{"id":"toast","kcal":1},{"id":"rye","name":"Rye","unit":"1","kcal":2},{"id":"crisps","remove":true}],
        "meals":[{"id":"snack-crisps","remove":true},{"id":"salmon-plate","slot":"lunch"}],
        "logs":[{"date":"2030-09-03","slot":"lunch","remove":true},{"date":"2030-09-01","slot":"night","items":[{"food":"rye","qty":1}]}]}"#,
    );
    assert_eq!(s.pantry(None).unwrap().logs.len(), 1);
    s.put_food(&back).unwrap();
    let after = s.pantry(None).unwrap();
    assert_eq!(
        (before.foods, before.meals, before.logs),
        (after.foods, after.meals, after.logs)
    );
    assert_eq!(
        (before.targets, before.rules, before.note),
        (after.targets, after.rules, after.note)
    );
}

#[test]
fn forms_have_the_same_limits() {
    let mut s = kitchen();
    let mut x = Target {
        kcal: 1499.0,
        least: None,
        protein: 80.0,
        protein_top: None,
        fat: None,
        fibre: None,
    };
    assert!(s.save_target(Spot::College, &x).is_err());
    x.kcal = 1900.0;
    x.least = Some(1499.0);
    assert!(s.save_target(Spot::College, &x).is_err());
    x.least = Some(1700.0);
    s.save_target(Spot::College, &x).unwrap();
    assert_eq!(see(&s).sums[1].of, "of about 1,900 kcal");
    let d = t().plus(1);
    assert!(s
        .save_food_log(t(), d, Slot::Lunch, &pick(&[("toast", 1.0)]))
        .is_err());
    assert!(s
        .save_food_log(t(), t(), Slot::Lunch, &pick(&[("cake", 1.0)]))
        .is_err());
    assert!(s.save_food_log(t(), t(), Slot::Lunch, &[]).is_err());
    assert!(s.remove_food("toast").is_err());
    s.save_meal("Pear for lunch", Slot::Lunch, &pick(&[("pear", 2.0)]))
        .unwrap();
    s.save_meal("pear  for lunch", Slot::Lunch, &pick(&[("pear", 1.0)]))
        .unwrap();
    let m = s.find::<Meal>(&["pear-for-lunch"]).unwrap().unwrap();
    assert_eq!(m.items[0].qty, 1.0);
    s.remove_meal(&m.id).unwrap();
    s.remove_food("salmon").unwrap_err();
}

#[test]
fn the_sheet_hint_covers_fibre_and_keeps_the_rules() {
    let s = kitchen();
    let v = s
        .weigh_meal(t(), Slot::Dinner, &pick(&[("salmon", 1.5)]))
        .unwrap();
    assert_eq!(v.total, "300 kcal, 33 g protein");
    assert_eq!(v.hint, None);
    let v = s
        .weigh_meal(t(), Slot::Dinner, &pick(&[("toast", 2.0)]))
        .unwrap();
    assert_eq!(
        v.hint.as_deref(),
        Some("Add bean stew and you also cover most of the day's fibre.")
    );
    assert!(s.weigh_meal(t(), Slot::Dinner, &[]).unwrap().hint.is_none());
}

#[test]
fn food_gives_no_ml_and_stays_out_of_the_panel() {
    let mut s = kitchen();
    let before = serde_json::to_string(&build_glance(&s, t(), NOW).unwrap()).unwrap();
    let ml = build_full_view(&s, t(), None, NOW).unwrap().view.day.total;
    log(&mut s, 0, Slot::Lunch, &[("schnitzel", 1.0)]);
    let after = serde_json::to_string(&build_glance(&s, t(), NOW).unwrap()).unwrap();
    assert_eq!(before, after);
    assert_eq!(
        build_full_view(&s, t(), None, NOW).unwrap().view.day.total,
        ml
    );
    let r = strevo_core::claude::report_today(&s, t(), NOW).unwrap();
    assert!(!serde_json::to_string(&r).unwrap().contains("chnitzel"));
}

#[test]
fn claude_can_only_suggest_food() {
    let mut s = kitchen();
    let one = r#"{"logs":[{"date":"2030-09-03","slot":"dinner","items":[{"food":"stew","qty":1},{"name":"Pie","unit":"1 slice","qty":1,"kcal":300}]}]}"#;
    let two = r#"{"meals":[{"id":"pie-night","name":"Pie night","slot":"dinner","items":[{"food":"pear","qty":1}]}]}"#;
    s.propose_food(FOOD_LOG, one, t()).unwrap();
    s.propose_food(FOOD_MEALS, two, t()).unwrap();
    assert!(!see(&s).slots[3].is_full);
    let f = see(&s).found.unwrap();
    assert_eq!((f.more, f.changes.len()), (1, 1));
    assert_eq!(f.changes[0].name, "Pie night");
    assert!(build_full_view(&s, t(), None, NOW)
        .unwrap()
        .suggestion
        .is_none());
    s.answer_food(&f.id, false, t()).unwrap();
    let f = see(&s).found.unwrap();
    let back = s.answer_food(&f.id, true, t()).unwrap();
    assert_eq!(see(&s).slots[3].detail, "bean stew and pie");
    assert!(s.answer_food(&f.id, true, t()).is_err());
    s.put_food(&back).unwrap();
    assert!(!see(&s).slots[3].is_full && see(&s).found.is_none());
    for (kind, json) in [
        (FOOD_LOG, two),
        (FOOD_MEALS, one),
        (
            FOOD_LOG,
            r#"{"targets":{"home":{"kcal":1600}},"logs":[{"date":"2030-09-03","slot":"dinner","items":[{"food":"stew","qty":1}]}]}"#,
        ),
        (FOOD_MEALS, r#"{"foods":[{"id":"stew","kcal":1}]}"#),
        (
            FOOD_LOG,
            r#"{"logs":[{"date":"2030-09-04","slot":"dinner","items":[{"food":"stew","qty":1}]}]}"#,
        ),
        (FOOD_MEALS, r#"{"meals":[]}"#),
    ] {
        assert!(s.propose_food(kind, json, t()).is_err(), "{json}");
    }
    s.set_food(false).unwrap();
    assert!(s.propose_food(FOOD_LOG, one, t()).is_err());
}

#[test]
fn the_owners_list_goes_in_whole() {
    let Ok(text) = std::fs::read_to_string(root().join("personal/food.json")) else {
        println!("skipped, no personal data here");
        return;
    };
    let mut s = Store::open_in_memory().unwrap();
    bring(&mut s, &text);
    let v: Value = serde_json::from_str(&text).unwrap();
    let p = s.pantry(None).unwrap();
    assert!(Some(p.foods.len()) == v["foods"].as_array().map(Vec::len));
    assert!(Some(p.meals.len()) == v["meals"].as_array().map(Vec::len));
    assert!(s.plan_food(&text, t()).unwrap().changes.is_empty());
    let out = share_text(&p, t(), 30).unwrap();
    assert!(s.plan_food(&out, t()).unwrap().changes.is_empty());
    for x in Slot::ALL {
        let place = p.place(t());
        let q = Question {
            date: t(),
            slot: x,
            place,
            target: p.targets.at(place),
            rules: &p.rules,
            foods: &p.foods,
            meals: &p.meals,
            logs: &p.logs,
        };
        assert!(!suggest_meals(&q).is_empty());
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn any_text_is_safe(text in ".{0,200}") {
        let s = kitchen();
        let _ = s.plan_food(&text, t());
    }

    #[test]
    fn a_cut_or_changed_file_never_panics(at in 0..6000usize, c in any::<char>()) {
        let mut text: Vec<char> = list_text().chars().collect();
        let k = at % text.len();
        text[k] = c;
        let s = kitchen();
        let whole: String = text.iter().collect();
        let _ = s.plan_food(&whole, t());
        let cut: String = text[..k].iter().collect();
        prop_assert!(s.plan_food(&cut, t()).is_err());
    }

    #[test]
    fn an_export_brings_food_back(l in prop::collection::btree_map((0..40i64, 0..5usize), 1..20u32, 0..15)) {
        let mut a = kitchen();
        for ((back, k), n) in &l {
            log(&mut a, *back, Slot::ALL[*k], &[("toast", f64::from(*n) / 2.0)]);
        }
        let mut b = Store::open_in_memory().unwrap();
        let e = read_export(a.export(t()).unwrap().as_bytes()).unwrap();
        b.restore(&e).unwrap();
        b.restore(&e).unwrap();
        prop_assert_eq!(a.pantry(None).unwrap().logs, b.pantry(None).unwrap().logs);
        prop_assert_eq!(a.pantry(None).unwrap().meals, b.pantry(None).unwrap().meals);
        prop_assert_eq!(a.pantry(None).unwrap().foods, b.pantry(None).unwrap().foods);
    }
}

#[test]
fn an_older_export_without_food_still_opens() {
    let s = Store::open_in_memory().unwrap();
    let mut v: Value = serde_json::from_str(&s.export(t()).unwrap()).unwrap();
    v["version"] = 3.into();
    let m = v["tables"].as_object_mut().unwrap();
    let mut old = BTreeMap::new();
    for k in ["food", "meal", "food_log"] {
        old.insert(k, m.remove(k).unwrap());
    }
    assert_eq!(old.len(), 3);
    let e = read_export(v.to_string().as_bytes()).unwrap();
    let mut b = kitchen();
    b.restore(&e).unwrap();
    assert_eq!(b.pantry(None).unwrap().foods.len(), 12);
}
