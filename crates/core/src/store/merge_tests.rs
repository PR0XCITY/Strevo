use super::*;
use crate::food::{Food, FoodItem, FoodLog, Meal, MealItem, Slot, Spot};
use crate::planner::Log;
use crate::planner::{LogSource, Pour, TaskSkip};
use crate::Day;
use crate::{Error, Moment};
use proptest::prelude::*;

const ALL: usize = 100_000_000;

fn day(s: &str) -> Day {
    Day::try_from(s.to_string()).unwrap()
}

fn later() -> u64 {
    wall_millis() + 1_000
}

fn log(id: &str, v: Pour) -> Log {
    Log {
        date: day("2030-09-02"),
        task_id: id.into(),
        value: v,
        ml: 30,
        minutes: 0,
        day_total: 80,
        source: LogSource::User,
        parts: 0,
    }
}

fn claim(at: i64, name: &str) -> RewardClaim {
    RewardClaim {
        tier: Tier::Week,
        period: "2030-09-02".into(),
        claimed_at: Moment::from_millis(at),
        name: name.into(),
        ends: Some(Moment::from_millis(at + 5)),
        wish_id: None,
    }
}

fn wish(name: &str) -> Wish {
    Wish {
        id: new_id(),
        tier: Tier::Week,
        name: name.into(),
        place: Place::Any,
        timer_minutes: None,
        once: false,
        position: 0,
        enjoyed: None,
    }
}

fn hand_over(a: &Store, b: &mut Store) {
    let l = a.changes_after(&b.seen().unwrap(), ALL).unwrap().changes;
    b.apply_changes(&l, later()).unwrap();
}

fn meet(a: &mut Store, b: &mut Store) {
    hand_over(a, b);
    hand_over(b, a);
}

fn pair() -> (Store, Store) {
    let mut a = Store::open_in_memory().unwrap();
    let mut b = Store::open_in_memory().unwrap();
    a.join().unwrap();
    b.join().unwrap();
    (a, b)
}

fn dump(s: &Store) -> String {
    let mut r = String::new();
    for t in [
        "log",
        "workout_log",
        "reward_claim",
        "goal",
        "task_skip",
        "weight",
        "exercise",
        "gym_set",
        "food",
        "meal",
        "food_log",
    ] {
        let q = format!("SELECT * FROM {t} ORDER BY updated");
        r += &format!("{t} {:?}\n", read_cells(&s.c, &q, &[]).unwrap());
    }
    let q = "SELECT hlc, device, table_name, row_id, json, replaced FROM change ORDER BY hlc";
    r + &format!("{:?}", read_cells(&s.c, q, &[]).unwrap())
}

fn value(s: &Store, id: &str) -> Pour {
    s.find::<Log>(&["2030-09-02", id]).unwrap().unwrap().value
}

#[derive(Clone, Debug)]
enum Step {
    Pour(usize, u8, u8),
    Workout(usize, u8),
    Claim(usize, u8),
    EndClaim(usize),
    Goal(usize, u8, u8),
    DropGoal(usize, u8),
    Skip(usize, u8, bool),
    Weigh(usize, u8, u32),
    DropWeight(usize, u8),
    Exercise(usize, u8, bool),
    Lift(usize, u8, u32),
    ChangeSet(usize, prop::sample::Index, u32),
    DropSet(usize, prop::sample::Index),
    Cook(usize, u8, u32),
    DropFood(usize, u8),
    Plate(usize, u8, u32),
    Eat(usize, u8, u32),
    TakeBack(usize, u8),
    Send(usize, usize, usize),
    SendAgain(usize, usize),
}

fn any_step() -> impl Strategy<Value = Step> {
    let d = 0..3usize;
    prop_oneof![
        4 => (d.clone(), 0..3u8, 0..3u8).prop_map(|(a, b, c)| Step::Pour(a, b, c)),
        2 => (d.clone(), 0..3u8).prop_map(|(a, b)| Step::Workout(a, b)),
        1 => (d.clone(), 0..9u8).prop_map(|(a, b)| Step::Claim(a, b)),
        1 => d.clone().prop_map(Step::EndClaim),
        2 => (d.clone(), 0..2u8, 0..9u8).prop_map(|(a, b, c)| Step::Goal(a, b, c)),
        1 => (d.clone(), 0..2u8).prop_map(|(a, b)| Step::DropGoal(a, b)),
        1 => (d.clone(), 0..2u8, any::<bool>()).prop_map(|(a, b, c)| Step::Skip(a, b, c)),
        2 => (d.clone(), 0..2u8, 200..4000u32).prop_map(|(a, b, c)| Step::Weigh(a, b, c)),
        1 => (d.clone(), 0..2u8).prop_map(|(a, b)| Step::DropWeight(a, b)),
        1 => (d.clone(), 0..2u8, any::<bool>()).prop_map(|(a, b, c)| Step::Exercise(a, b, c)),
        2 => (d.clone(), 0..2u8, 1..200u32).prop_map(|(a, b, c)| Step::Lift(a, b, c)),
        1 => (d.clone(), any::<prop::sample::Index>(), 1..200u32).prop_map(|(a, b, c)| Step::ChangeSet(a, b, c)),
        1 => (d.clone(), any::<prop::sample::Index>()).prop_map(|(a, b)| Step::DropSet(a, b)),
        1 => (d.clone(), 0..2u8, 1..900u32).prop_map(|(a, b, c)| Step::Cook(a, b, c)),
        1 => (d.clone(), 0..2u8).prop_map(|(a, b)| Step::DropFood(a, b)),
        1 => (d.clone(), 0..2u8, 1..90u32).prop_map(|(a, b, c)| Step::Plate(a, b, c)),
        2 => (d.clone(), 0..2u8, 1..90u32).prop_map(|(a, b, c)| Step::Eat(a, b, c)),
        1 => (d.clone(), 0..2u8).prop_map(|(a, b)| Step::TakeBack(a, b)),
        3 => (d.clone(), d.clone(), 0..2_000usize).prop_map(|(a, b, c)| Step::Send(a, b, c)),
        1 => (d.clone(), d).prop_map(|(a, b)| Step::SendAgain(a, b)),
    ]
}

fn amount(n: u8) -> Pour {
    [Pour::Nothing, Pour::Half, Pour::Full][n as usize]
}

fn goal(n: u8, v: u8) -> GoalRow {
    GoalRow {
        id: format!("goal-{n}"),
        name: format!("name {v}"),
        value: None,
        track: None,
        due: None,
    }
}

fn weight(n: u8, tenths: u32) -> Weight {
    Weight {
        date: day("2030-09-02").plus(i64::from(n)),
        kg: f64::from(tenths) / 10.0,
    }
}

fn gym_set(n: u8, reps: u32) -> GymSet {
    GymSet {
        id: new_id(),
        date: day("2030-09-02"),
        exercise_id: format!("lift {n}"),
        position: 0,
        kg: 40.0,
        reps,
    }
}

fn food(n: u8, kcal: u32) -> Food {
    Food {
        id: format!("food-{n}"),
        name: format!("Food {n}"),
        aka: vec!["Other".into()],
        unit: "100 g".into(),
        step: 0.5,
        kcal: f64::from(kcal) / 2.0,
        protein: 1.0,
        fat: 0.0,
        carb: 0.0,
        fibre: 0.0,
        tags: Vec::new(),
        had: true,
    }
}

fn meal(n: u8, halves: u32) -> Meal {
    Meal {
        id: format!("meal-{n}"),
        name: format!("Meal {n}"),
        slot: Slot::Dinner,
        place: Spot::Any,
        items: vec![MealItem {
            food: "food-0".into(),
            qty: f64::from(halves) / 2.0,
        }],
    }
}

fn eaten(n: u8, halves: u32) -> FoodLog {
    FoodLog {
        date: day("2030-09-02").plus(i64::from(n)),
        slot: Slot::Dinner,
        items: vec![FoodItem::of(&food(0, 200), f64::from(halves) / 2.0)],
    }
}

fn two(l: &mut [Store], a: usize, b: usize) -> (&Store, &mut Store) {
    if a < b {
        let (x, y) = l.split_at_mut(b);
        (&x[a], &mut y[0])
    } else {
        let (x, y) = l.split_at_mut(a);
        (&y[0], &mut x[b])
    }
}

fn take_step(l: &mut [Store], s: &Step) {
    match *s {
        Step::Pour(d, t, v) => l[d].save(&log(&format!("t{t}"), amount(v))).unwrap(),
        Step::Workout(d, v) => {
            let w = WorkoutLog {
                date: day("2030-09-02"),
                name: "Run".into(),
                value: amount(v),
                km: None,
                minutes: None,
                note: String::new(),
            };
            let t = l[d].c.transaction().unwrap();
            write(&t, &l[d].device.clone(), &w, v == 0).unwrap_or_default();
            t.commit().unwrap();
        }
        Step::Claim(d, at) => {
            if l[d].all::<RewardClaim>().unwrap().is_empty() {
                l[d].save(&claim(i64::from(at), &format!("from {d}")))
                    .unwrap();
            }
        }
        Step::EndClaim(d) => {
            let _ = l[d].end_reward(Tier::Week, "2030-09-02");
        }
        Step::Goal(d, n, v) => l[d].save(&goal(n, v)).unwrap(),
        Step::DropGoal(d, n) => l[d].remove(&goal(n, 0)).unwrap(),
        Step::Skip(d, n, on) => {
            let x = TaskSkip {
                date: day("2030-09-02"),
                task_id: format!("t{n}"),
            };
            if on {
                l[d].save(&x).unwrap();
            } else {
                l[d].remove(&x).unwrap();
            }
        }
        Step::Weigh(d, n, kg) => l[d].save(&weight(n, kg)).unwrap(),
        Step::DropWeight(d, n) => l[d].remove(&weight(n, 700)).unwrap(),
        Step::Exercise(d, n, on) => {
            let name = format!("Lift {n}");
            if on {
                let _ = l[d].add_exercise(&name);
            } else {
                let _ = l[d].remove_exercise(&name.to_lowercase());
            }
        }
        Step::Lift(d, n, reps) => l[d].save(&gym_set(n, reps)).unwrap(),
        Step::ChangeSet(d, i, reps) => {
            let mut r: Vec<GymSet> = l[d].all().unwrap();
            if !r.is_empty() {
                let k = i.index(r.len());
                r[k].reps = reps;
                l[d].save(&r[k]).unwrap();
            }
        }
        Step::DropSet(d, i) => {
            let r: Vec<GymSet> = l[d].all().unwrap();
            if !r.is_empty() {
                l[d].remove(&r[i.index(r.len())]).unwrap();
            }
        }
        Step::Cook(d, n, kcal) => l[d].save(&food(n, kcal)).unwrap(),
        Step::DropFood(d, n) => l[d].remove(&food(n, 1)).unwrap(),
        Step::Plate(d, n, halves) => l[d].save(&meal(n, halves)).unwrap(),
        Step::Eat(d, n, halves) => l[d].save(&eaten(n, halves)).unwrap(),
        Step::TakeBack(d, n) => l[d].remove(&eaten(n, 1)).unwrap(),
        Step::Send(a, b, n) if a != b => {
            let (x, y) = two(l, a, b);
            let c = x.changes_after(&y.seen().unwrap(), n).unwrap().changes;
            y.apply_changes(&c, later()).unwrap();
        }
        Step::SendAgain(a, b) if a != b => {
            let (x, y) = two(l, a, b);
            let c = x.changes_after(&y.seen().unwrap(), ALL).unwrap().changes;
            y.apply_changes(&c, later()).unwrap();
            assert_eq!(y.apply_changes(&c, later()).unwrap(), 0);
        }
        _ => {}
    }
}

fn three() -> Vec<Store> {
    let mut l = Vec::new();
    for _ in 0..3 {
        let mut s = Store::open_in_memory().unwrap();
        s.join().unwrap();
        l.push(s);
    }
    l
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(96))]

    #[test]
    fn devices_always_end_equal(steps in prop::collection::vec(any_step(), 1..40)) {
        let mut l = three();
        for s in &steps {
            take_step(&mut l, s);
        }
        for _ in 0..2 {
            for (a, b) in [(0, 1), (1, 2), (2, 0), (0, 2), (1, 0), (2, 1)] {
                let (x, y) = two(&mut l, a, b);
                hand_over(x, y);
            }
        }
        prop_assert_eq!(dump(&l[0]), dump(&l[1]));
        prop_assert_eq!(dump(&l[1]), dump(&l[2]));
    }

    #[test]
    fn any_order_and_any_repeat_end_equal(
        steps in prop::collection::vec(any_step(), 1..30),
        order in prop::collection::vec(any::<prop::sample::Index>(), 1..60),
    ) {
        let mut l = three();
        for s in &steps {
            take_step(&mut l, s);
        }
        let mut all = Vec::new();
        for s in &l {
            all.extend(s.changes_after(&Seen::new(), ALL).unwrap().changes);
        }
        let (mut x, mut y) = pair();
        x.apply_changes(&all, later()).unwrap();
        if !all.is_empty() {
            for i in &order {
                y.apply_changes(&[i.get(&all).clone()], later()).unwrap();
            }
        }
        for c in all.iter().rev() {
            y.apply_changes(std::slice::from_ref(c), later()).unwrap();
        }
        prop_assert_eq!(dump(&x), dump(&y));
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn sets_from_both_devices_are_all_kept(
        a in prop::collection::vec(1..200u32, 0..8),
        b in prop::collection::vec(1..200u32, 0..8),
    ) {
        let (mut x, mut y) = pair();
        for (s, l) in [(&mut x, &a), (&mut y, &b)] {
            s.add_exercise("Lift 0").unwrap();
            for n in l {
                s.save(&gym_set(0, *n)).unwrap();
            }
        }
        meet(&mut x, &mut y);
        prop_assert_eq!(x.all::<GymSet>().unwrap().len(), a.len() + b.len());
        prop_assert_eq!(y.all::<Exercise>().unwrap().len(), 1);
        prop_assert_eq!(dump(&x), dump(&y));
    }

    #[test]
    fn the_newest_weight_of_a_day_wins(l in prop::collection::vec((any::<bool>(), 200..4000u32), 1..10)) {
        let (mut x, mut y) = pair();
        for (on_x, n) in &l {
            let s = if *on_x { &mut x } else { &mut y };
            s.save(&weight(0, *n)).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        meet(&mut x, &mut y);
        let last = weight(0, l[l.len() - 1].1);
        prop_assert_eq!(x.all::<Weight>().unwrap(), vec![last.clone()]);
        prop_assert_eq!(y.all::<Weight>().unwrap(), vec![last]);
    }
}

#[test]
fn a_meal_logged_on_both_devices_is_one_meal() {
    let (mut a, mut b) = pair();
    a.save(&eaten(0, 2)).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(2));
    b.save(&eaten(0, 3)).unwrap();
    meet(&mut a, &mut b);
    for s in [&a, &b] {
        assert_eq!(s.all::<FoodLog>().unwrap(), [eaten(0, 3)]);
    }
    a.remove(&eaten(0, 3)).unwrap();
    meet(&mut a, &mut b);
    assert!(a.all::<FoodLog>().unwrap().is_empty() && b.all::<FoodLog>().unwrap().is_empty());
}

#[test]
fn a_meal_taken_back_elsewhere_does_not_lose_mine() {
    let (mut a, mut b) = pair();
    a.save(&eaten(0, 2)).unwrap();
    b.save(&eaten(0, 3)).unwrap();
    b.remove(&eaten(0, 3)).unwrap();
    meet(&mut a, &mut b);
    assert_eq!(a.all::<FoodLog>().unwrap(), [eaten(0, 2)]);
    assert_eq!(b.all::<FoodLog>().unwrap(), [eaten(0, 2)]);
}

#[test]
fn a_new_phone_keeps_the_foods_of_the_pc() {
    let (mut pc, mut phone) = (
        Store::open_in_memory().unwrap(),
        Store::open_in_memory().unwrap(),
    );
    pc.save(&food(0, 200)).unwrap();
    pc.join().unwrap();
    phone.save(&food(0, 300)).unwrap();
    phone.save(&eaten(0, 2)).unwrap();
    hand_over(&pc, &mut phone);
    phone.join().unwrap();
    hand_over(&phone, &mut pc);
    assert_eq!(phone.all::<Food>().unwrap(), [food(0, 200)]);
    assert_eq!(pc.all::<Food>().unwrap(), [food(0, 200)]);
    assert_eq!(pc.all::<FoodLog>().unwrap().len(), 1);
}

#[test]
fn hostile_foods_and_meals_are_refused() {
    let (mut a, mut b) = pair();
    a.save(&food(0, 200)).unwrap();
    a.save(&meal(0, 2)).unwrap();
    a.save(&eaten(0, 2)).unwrap();
    let l = a.changes_after(&Seen::new(), ALL).unwrap().changes;
    for (k, from, to) in [
        (0, "\"kcal\":100.0", "\"kcal\":-1.0"),
        (0, "\"kcal\":100.0", "\"kcal\":\"lots\""),
        (0, "Food 0", "Food\\n0"),
        (1, "dinner", "tea"),
        (1, "food-0", "food 0"),
        (1, "[{\\\"food", "[{\\\"sql\\\":1,\\\"food"),
        (2, "\\\"qty\\\":1", "\\\"qty\\\":1e9"),
    ] {
        let mut x = l[k].clone();
        assert!(x.json.contains(from), "{} in {}", from, x.json);
        x.json = x.json.replace(from, to);
        assert!(b.apply_changes(&[x], later()).is_err(), "{to}");
    }
    assert!(b.seen().unwrap().is_empty());
}

#[test]
fn hostile_weights_and_sets_are_refused() {
    let (mut a, mut b) = pair();
    a.save(&weight(0, 736)).unwrap();
    a.save(&gym_set(0, 10)).unwrap();
    let l = a.changes_after(&Seen::new(), ALL).unwrap().changes;
    for (k, from, to) in [
        (0, "73.6", "73.65"),
        (0, "73.6", "7360.0"),
        (0, "73.6", "\"73.6\""),
        (1, "\"reps\":10", "\"reps\":0"),
        (1, "\"kg\":40.0", "\"kg\":-40.0"),
        (1, "\"kg\":40.0", "\"kg\":1e300"),
    ] {
        let mut x = l[k].clone();
        assert!(x.json.contains(from), "{}", x.json);
        x.json = x.json.replace(from, to);
        assert!(b.apply_changes(&[x], later()).is_err(), "{to}");
    }
    assert!(b.seen().unwrap().is_empty());
}

#[test]
fn done_stays_done_when_both_sides_change_it() {
    let (mut a, mut b) = pair();
    a.save(&log("x", Pour::Full)).unwrap();
    b.save(&log("x", Pour::Half)).unwrap();
    meet(&mut a, &mut b);
    assert_eq!((value(&a, "x"), value(&b, "x")), (Pour::Full, Pour::Full));
}

#[test]
fn a_real_undo_wins() {
    let (mut a, mut b) = pair();
    a.save(&log("x", Pour::Full)).unwrap();
    b.save(&log("x", Pour::Half)).unwrap();
    meet(&mut a, &mut b);
    b.save(&log("x", Pour::Nothing)).unwrap();
    meet(&mut a, &mut b);
    assert_eq!(value(&a, "x"), Pour::Nothing);
    assert_eq!(value(&b, "x"), Pour::Nothing);
}

#[test]
fn an_undo_that_never_saw_the_other_pour_loses() {
    let (mut a, mut b) = pair();
    a.save(&log("x", Pour::Half)).unwrap();
    meet(&mut a, &mut b);
    a.save(&log("x", Pour::Full)).unwrap();
    b.save(&log("x", Pour::Nothing)).unwrap();
    meet(&mut a, &mut b);
    assert_eq!(value(&a, "x"), Pour::Full);
    assert_eq!(value(&b, "x"), Pour::Full);
}

#[test]
fn the_first_claim_wins_and_keeps_its_countdown_state() {
    let (mut a, mut b) = pair();
    b.save(&claim(10, "first")).unwrap();
    b.end_reward(Tier::Week, "2030-09-02").unwrap();
    a.save(&claim(20, "second")).unwrap();
    meet(&mut a, &mut b);
    for s in [&a, &b] {
        let l = s.all::<RewardClaim>().unwrap();
        assert_eq!((l.len(), l[0].name.as_str()), (1, "first"));
        assert_eq!(l[0].ends, None);
    }
}

#[test]
fn waiting_logs_count_down_to_zero() {
    let (mut a, mut b) = pair();
    a.save(&log("x", Pour::Half)).unwrap();
    a.save(&log("x", Pour::Full)).unwrap();
    a.save(&log("y", Pour::Full)).unwrap();
    a.save(&goal(1, 1)).unwrap();
    assert_eq!(a.waiting_logs(&b.seen().unwrap()).unwrap(), 2);
    meet(&mut a, &mut b);
    assert_eq!(a.waiting_logs(&b.seen().unwrap()).unwrap(), 0);
}

#[test]
fn a_clock_far_ahead_is_refused_whole() {
    let (mut a, mut b) = pair();
    a.save(&goal(1, 1)).unwrap();
    a.save(&log("x", Pour::Full)).unwrap();
    let l = a.changes_after(&Seen::new(), ALL).unwrap().changes;
    let early = wall_millis() - 11 * 60_000;
    assert!(matches!(b.apply_changes(&l, early), Err(Error::Ahead)));
    assert!(b.seen().unwrap().is_empty());
}

#[test]
fn hostile_changes_are_refused_and_change_nothing() {
    let (mut a, mut b) = pair();
    a.save(&goal(1, 1)).unwrap();
    let good = a
        .changes_after(&Seen::new(), ALL)
        .unwrap()
        .changes
        .remove(0);
    let mut l = Vec::new();
    let mut x = good.clone();
    x.table = "meta".into();
    l.push(x);
    let mut x = good.clone();
    x.row = "[\"goal-2\"]".into();
    l.push(x);
    let mut x = good.clone();
    x.json = x
        .json
        .replace("\"name\"", "\"name\\\" = 1; DROP TABLE log; --\"");
    l.push(x);
    let mut x = good.clone();
    x.json = x.json.replace("name 1", &"n".repeat(300));
    l.push(x);
    let mut x = good.clone();
    x.json = "[".repeat(100_000);
    l.push(x);
    let mut x = good.clone();
    x.device = new_id();
    l.push(x);
    let mut x = good.clone();
    x.hlc = "soon".into();
    l.push(x);
    let mut x = good.clone();
    x.hlc = "é".repeat(30);
    l.push(x);
    let mut x = good.clone();
    x.replaced = Some("never".into());
    l.push(x);
    for x in l {
        assert!(b.apply_changes(&[good.clone(), x], later()).is_err());
        assert!(b.seen().unwrap().is_empty());
    }
    let s = Setting {
        key: "nudge_minutes".into(),
        value: "5".into(),
        local: true,
    };
    let mut f = serde_json::to_value(&s).unwrap();
    f["deleted"] = 0.into();
    let mut x = good;
    x.table = "setting".into();
    x.row = "[\"nudge_minutes\"]".into();
    x.json = f.to_string();
    assert!(b.apply_changes(&[x], later()).is_err());
}

#[test]
fn a_new_phone_gives_way_to_what_the_pc_already_has() {
    let p = include_bytes!("../../../../tests/fixtures/profile.json");
    let mut pc = Store::open_in_memory().unwrap();
    let mut phone = Store::open_in_memory().unwrap();
    let d = day("2030-09-02");
    pc.import_profile(p, &Default::default(), d).unwrap();
    let mut l = pc.all::<HabitRow>().unwrap();
    for h in &mut l {
        h.done_count = 1;
        pc.save(h).unwrap();
    }
    pc.join().unwrap();
    phone.import_profile(p, &Default::default(), d).unwrap();
    phone.save(&wish("Only on the phone")).unwrap();
    hand_over(&pc, &mut phone);
    phone.join().unwrap();
    hand_over(&phone, &mut pc);
    for h in phone.all::<HabitRow>().unwrap() {
        assert_eq!(h.done_count, 1);
    }
    let (mut a, mut b) = (Vec::new(), Vec::new());
    for w in pc.all::<Wish>().unwrap() {
        a.push(w.name);
    }
    for w in phone.all::<Wish>().unwrap() {
        b.push(w.name);
    }
    a.sort();
    b.sort();
    assert_eq!(a, b);
    assert!(a.contains(&"Only on the phone".to_string()));
    a.dedup();
    assert_eq!(a.len(), b.len());
}

#[test]
fn peers_are_kept_and_removed() {
    let mut s = Store::open_in_memory().unwrap();
    let p = Peer {
        device: new_id(),
        name: "Phone".into(),
        key_ref: "sync-1".into(),
        seen: s.seen().unwrap(),
        address: Some("192.168.1.4:47613".into()),
        synced: Some(Moment::from_millis(5_000)),
    };
    s.save_peer(&p).unwrap();
    assert_eq!(s.peer(&p.device).unwrap(), Some(p.clone()));
    s.remove_peer(&p.device).unwrap();
    assert!(s.peers().unwrap().is_empty());
}
