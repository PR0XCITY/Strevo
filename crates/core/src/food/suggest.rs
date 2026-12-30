use super::kinds::{
    foods_in, Food, FoodItem, FoodLog, Meal, Rules, Slot, Spot, Sum, Target, FRIED,
};
use super::words::whole;
use crate::Day;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

const RECENT_DAYS: i64 = 3;
const BANDS: f64 = 50.0;

pub struct Question<'a> {
    pub date: Day,
    pub slot: Slot,
    pub place: Spot,
    pub target: Option<&'a Target>,
    pub rules: &'a Rules,
    pub foods: &'a BTreeMap<String, Food>,
    pub meals: &'a [Meal],
    pub logs: &'a [FoodLog],
}

#[derive(Clone, Debug, PartialEq)]
pub struct Idea {
    pub meal: Meal,
    pub items: Vec<FoodItem>,
    pub sum: Sum,
    pub reason: String,
    pub reaches: bool,
}

struct Ranked {
    idea: Idea,
    is_usual: bool,
    was_yesterday: bool,
    is_fried_again: bool,
    reach: i64,
    fibre: i64,
    times: usize,
}

pub fn eaten_on(l: &[FoodLog], d: Day) -> Vec<FoodItem> {
    let mut r = Vec::new();
    for x in l {
        if x.date == d {
            r.extend(x.items.iter().cloned());
        }
    }
    r
}

pub fn last_logged(l: &[FoodLog], d: Day) -> Option<Slot> {
    let mut r = None;
    for x in l {
        if x.date == d {
            r = r.max(Some(x.slot));
        }
    }
    r
}

pub fn usual_meal<'a>(
    meals: &'a [Meal],
    foods: &BTreeMap<String, Food>,
    s: Slot,
    p: Spot,
) -> Option<&'a Meal> {
    for m in meals {
        if m.slot == s && m.place.fits(p) && m.is_usual() && foods_in(foods, m).is_some() {
            return Some(m);
        }
    }
    None
}

pub fn open_usuals(q: &Question) -> Sum {
    let last = last_logged(q.logs, q.date);
    let mut r = Sum::default();
    for s in Slot::ALL {
        if s == q.slot || Some(s) <= last {
            continue;
        }
        if let Some(m) = usual_meal(q.meals, q.foods, s, q.place) {
            r.add(&foods_in(q.foods, m).unwrap_or_default());
        }
    }
    r
}

pub fn breaks_rules(rules: &Rules, slot: &[FoodItem], day: &[FoodItem], add: &[FoodItem]) -> bool {
    let (mut whites, mut yolks) = (0.0, 0.0);
    for x in slot {
        whites += x.whites();
    }
    for x in day {
        yolks += x.yolks();
    }
    let (mut more_whites, mut more_yolks) = (0.0, 0.0);
    for x in add {
        more_whites += x.whites();
        more_yolks += x.yolks();
    }
    is_over(whites, more_whites, rules.egg_whites_per_meal)
        || is_over(yolks, more_yolks, rules.yolks_per_day)
}

fn is_over(n: f64, more: f64, most: Option<u32>) -> bool {
    match most {
        Some(m) => more > 0.0 && n + more > f64::from(m),
        None => false,
    }
}

fn is_eaten(l: &FoodLog, m: &Meal) -> bool {
    let mut had = BTreeSet::new();
    for x in &l.items {
        had.extend(x.food.as_ref());
    }
    for x in &m.items {
        if !had.contains(&x.food) {
            return false;
        }
    }
    true
}

pub fn has_fried(l: &[FoodItem]) -> bool {
    for x in l {
        if x.has(FRIED) {
            return true;
        }
    }
    false
}

fn reach_of(t: Option<&Target>, s: Sum) -> i64 {
    match t {
        Some(t) => {
            let a = (s.protein / t.protein).min(1.0) + (s.kcal / t.kcal).min(1.0);
            (a * BANDS).round() as i64
        }
        None => 0,
    }
}

fn rank(r: &Ranked) -> impl Ord {
    (
        Reverse(r.is_usual),
        r.was_yesterday || r.is_fried_again,
        Reverse(r.reach),
        Reverse(r.fibre),
        r.times,
        r.idea.meal.name.clone(),
        r.idea.meal.id.clone(),
    )
}

fn grade(q: &Question, m: &Meal, day: &[FoodItem], later: Sum) -> Option<Ranked> {
    let items = foods_in(q.foods, m)?;
    let mut now = Vec::new();
    for l in q.logs {
        if l.date == q.date && l.slot == q.slot {
            now.extend(l.items.iter().cloned());
        }
    }
    if breaks_rules(q.rules, &now, day, &items) {
        return None;
    }
    let is_usual = m.is_usual();
    let (mut was_yesterday, mut times) = (false, 0);
    for l in q.logs {
        let back = q.date.days_since(l.date);
        if (1..=RECENT_DAYS).contains(&back) && is_eaten(l, m) {
            times += 1;
            was_yesterday |= back == 1 && !is_usual;
        }
    }
    let sum = Sum::of(&items);
    let total = Sum::of(day).plus(later).plus(sum);
    Some(Ranked {
        is_usual,
        was_yesterday,
        is_fried_again: !is_usual && has_fried(&items) && has_fried(day),
        reach: reach_of(q.target, total),
        fibre: (sum.fibre * 10.0).round() as i64,
        times,
        idea: Idea {
            meal: m.clone(),
            items,
            sum,
            reason: String::new(),
            reaches: match q.target {
                Some(t) => total.protein >= t.protein,
                None => false,
            },
        },
    })
}

fn most(l: &[Ranked], f: fn(&Sum) -> f64) -> f64 {
    let mut n = 0.0;
    for r in l {
        n = f64::max(n, f(&r.idea.sum));
    }
    n
}

fn fibre_of(s: &Sum) -> f64 {
    s.fibre
}

fn protein_of(s: &Sum) -> f64 {
    s.protein
}

fn explain(r: &Ranked, protein: f64, fibre: f64) -> String {
    let s = &r.idea.sum;
    if r.is_usual {
        "Your usual".into()
    } else if r.was_yesterday {
        "You had this yesterday".into()
    } else if r.is_fried_again {
        "You already had something fried today".into()
    } else if s.protein == protein && protein > 0.0 {
        "The most protein".into()
    } else if s.fibre == fibre && fibre > 0.0 {
        "The most fibre".into()
    } else if r.idea.reaches {
        "Gets you to your protein".into()
    } else if s.fibre >= 1.0 {
        format!("{} g of fibre", whole(s.fibre))
    } else {
        format!("{} g of protein", whole(s.protein))
    }
}

pub fn suggest_meals(q: &Question) -> Vec<Idea> {
    let day = eaten_on(q.logs, q.date);
    let later = open_usuals(q);
    let mut l = Vec::new();
    for m in q.meals {
        if m.slot == q.slot && m.place.fits(q.place) {
            l.extend(grade(q, m, &day, later));
        }
    }
    l.sort_by_cached_key(rank);
    let (protein, fibre) = (most(&l, protein_of), most(&l, fibre_of));
    let mut r = Vec::new();
    for mut x in l {
        x.idea.reason = explain(&x, protein, fibre);
        r.push(x.idea);
    }
    r
}
