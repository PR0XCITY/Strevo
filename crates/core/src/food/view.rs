use super::kinds::*;
use super::suggest::{
    breaks_rules, eaten_on, has_fried, last_logged, open_usuals, suggest_meals, usual_meal, Idea,
    Question,
};
use super::update::ChangeLine;
use super::words::{amounts, join_and, num, slot_list, soft, whole};
use crate::Day;
use serde::Serialize;
use std::cmp::Reverse;
use std::collections::BTreeMap;

const MOST_CHIPS: usize = 12;
const MOST_IDEAS: usize = 30;
const REPORT_DAYS: i64 = 14;
const SHOWN: usize = 3;
const MOST_OF_FIBRE: f64 = 0.6;
const ESTIMATES: &str = "All numbers are estimates.";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FoodView {
    pub is_empty: bool,
    pub is_open: bool,
    pub title: String,
    pub line: String,
    pub slots: Vec<SlotView>,
    pub next: Option<Slot>,
    pub heading: String,
    pub ideas: Vec<IdeaView>,
    pub quiet: Option<String>,
    pub sums_title: String,
    pub sums: Vec<SumView>,
    pub floor: Option<String>,
    pub offer: Option<Offer>,
    pub chips: Vec<ChipView>,
    pub foods: Vec<FoodRow>,
    pub meals: Vec<MealRow>,
    pub targets: TargetsView,
    pub note: String,
    pub found: Option<FoundView>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Pick {
    pub key: String,
    pub qty: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SlotView {
    pub slot: Slot,
    pub name: &'static str,
    pub detail: String,
    pub is_full: bool,
    pub energy: Option<String>,
    pub usual: Option<Vec<Pick>>,
    pub items: Vec<ItemView>,
}

#[derive(Debug, Serialize)]
pub struct ItemView {
    pub key: String,
    pub name: String,
    pub unit: String,
    pub step: f64,
    pub qty: f64,
}

#[derive(Debug, Serialize)]
pub struct IdeaView {
    pub id: String,
    pub name: String,
    pub slot: Slot,
    pub reason: String,
    pub foods: String,
    pub numbers: String,
    pub picks: Vec<Pick>,
}

#[derive(Debug, Serialize)]
pub struct SumView {
    pub name: &'static str,
    pub now: String,
    pub of: String,
    pub percent: u32,
}

#[derive(Debug, Serialize)]
pub struct Offer {
    pub line: String,
    pub idea: Option<IdeaView>,
}

#[derive(Debug, Serialize)]
pub struct ChipView {
    pub name: String,
    pub picks: Vec<Pick>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FoodRow {
    pub id: String,
    pub name: String,
    pub aka: Vec<String>,
    pub unit: String,
    pub step: f64,
    pub kcal: f64,
    pub protein: f64,
    pub fat: f64,
    pub carb: f64,
    pub fibre: f64,
    pub tags: Vec<String>,
    pub had: bool,
    pub is_estimate: bool,
    pub line: String,
}

#[derive(Debug, Serialize)]
pub struct MealRow {
    pub id: String,
    pub name: String,
    pub slot: Slot,
    pub line: String,
    pub picks: Vec<Pick>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetsView {
    pub is_home: bool,
    pub place: String,
    pub college: Option<Target>,
    pub home: Option<Target>,
    pub least_kcal: f64,
}

#[derive(Debug, Serialize)]
pub struct FoundView {
    pub id: String,
    pub title: String,
    pub changes: Vec<ChangeLine>,
    pub problem: Option<String>,
    pub more: usize,
}

#[derive(Debug, Serialize)]
pub struct MealVerdict {
    pub total: String,
    pub hint: Option<String>,
}

pub fn picks_of(l: &[FoodItem]) -> Vec<Pick> {
    let mut r = Vec::new();
    for x in l {
        r.push(Pick {
            key: x.key(),
            qty: x.qty,
        });
    }
    r
}

fn question<'a>(p: &'a Pantry, d: Day, slot: Slot) -> Question<'a> {
    let place = p.place(d);
    Question {
        date: d,
        slot,
        place,
        target: p.targets.at(place),
        rules: &p.rules,
        foods: &p.foods,
        meals: &p.meals,
        logs: &p.logs,
    }
}

fn open_slots(p: &Pantry, d: Day) -> Vec<Slot> {
    let last = last_logged(&p.logs, d);
    let mut r = Vec::new();
    for s in Slot::ALL {
        if Some(s) > last {
            r.push(s);
        }
    }
    if r.is_empty() && p.log(d, Slot::Dinner).is_none() {
        r.push(Slot::Dinner);
    }
    r
}

fn next_slot(p: &Pantry, d: Day) -> Option<Slot> {
    open_slots(p, d).first().copied()
}

fn detail_of(p: &Pantry, log: &FoodLog) -> String {
    let mut had = Vec::new();
    for x in &log.items {
        had.push(x.food.clone().unwrap_or_default());
    }
    had.sort();
    for m in &p.meals {
        let mut l = Vec::new();
        for x in &m.items {
            l.push(x.food.clone());
        }
        l.sort();
        if m.slot == log.slot && l == had {
            return soft(&m.name);
        }
    }
    let mut r = Vec::new();
    for x in &log.items {
        r.push(soft(&x.name));
    }
    if r.len() == 2 {
        join_and(&r)
    } else {
        r.join(", ")
    }
}

fn usual_picks(p: &Pantry, m: Option<&Meal>) -> Option<Vec<Pick>> {
    Some(picks_of(&p.foods_in(m?)?))
}

fn meal_name(m: &Meal) -> String {
    m.name.clone()
}

type Worth = (bool, bool, f64);

fn offered(x: (Worth, IdeaView)) -> IdeaView {
    x.1
}

fn slot_view(p: &Pantry, d: Day, s: Slot, today: Day) -> SlotView {
    if let Some(l) = p.log(d, s) {
        let mut items = Vec::new();
        for x in &l.items {
            items.push(ItemView {
                key: x.key(),
                name: x.name.clone(),
                unit: x.unit.clone(),
                step: x.step,
                qty: x.qty,
            });
        }
        return SlotView {
            slot: s,
            name: s.name(),
            detail: detail_of(p, l),
            is_full: true,
            energy: Some(format!("{} kcal", whole(Sum::of(&l.items).kcal))),
            usual: None,
            items,
        };
    }
    let is_ahead = d == today && Some(s) > last_logged(&p.logs, d);
    let usual = if is_ahead {
        usual_meal(&p.meals, &p.foods, s, p.place(d))
    } else {
        None
    };
    SlotView {
        slot: s,
        name: s.name(),
        detail: match usual {
            Some(m) => format!("your {}", soft(&m.name)),
            None => "not logged yet".into(),
        },
        is_full: false,
        energy: None,
        usual: usual_picks(p, usual),
        items: Vec::new(),
    }
}

fn idea_view(x: &Idea) -> IdeaView {
    IdeaView {
        id: x.meal.id.clone(),
        name: x.meal.name.clone(),
        slot: x.meal.slot,
        reason: x.reason.clone(),
        foods: amounts(&x.items),
        numbers: x.sum.text(),
        picks: picks_of(&x.items),
    }
}

fn title_of(p: &Pantry, d: Day, today: Day) -> String {
    if d != today {
        return format!("What you had on {}", d.label());
    }
    let mut l = Vec::new();
    for s in open_slots(p, d) {
        let m = usual_meal(&p.meals, &p.foods, s, p.place(d));
        l.push((s, m.map(meal_name)));
    }
    match l.len() {
        0 => "Your meals are in".into(),
        5 => "Start with breakfast".into(),
        1 => format!("{} is left", slot_list(&l)),
        2 | 3 => format!("{} are left", slot_list(&l)),
        _ => format!("{} is next", l[0].0.name()),
    }
}

fn protein_line(t: Option<&Target>, sum: Sum, ideas: &[Idea]) -> String {
    let Some(t) = t else {
        return String::new();
    };
    let left = (t.protein - sum.protein).round();
    if left < 1.0 {
        return format!("{} g of protein today.", whole(sum.protein));
    }
    let shown = &ideas[..ideas.len().min(SHOWN)];
    let mut n = 0;
    for x in shown {
        n += usize::from(x.reaches);
    }
    let end = match (n, shown.len()) {
        (3, 3) => " Any of these three gets you there.",
        (2, 2) => " Either of these gets you there.",
        (1, 1) => " This one gets you there.",
        _ if n > 0 && shown[0].reaches => " The first one gets you there.",
        _ => "",
    };
    format!("{} g of protein to go.{end}", whole(left))
}

fn spoken(s: Slot) -> &'static str {
    if s == Slot::Night {
        "the night"
    } else {
        s.word()
    }
}

fn percent(x: f64, of: f64) -> u32 {
    (x / of * 100.0).clamp(0.0, 100.0).round() as u32
}

fn sum_views(t: Option<&Target>, s: Sum) -> Vec<SumView> {
    let mut r = Vec::new();
    let fibre = match t {
        Some(t) => t.fibre,
        None => None,
    };
    for (name, x, of, about, unit) in [
        ("Protein", s.protein, t.map(protein_target), "of", "g"),
        ("Energy", s.kcal, t.map(kcal_target), "of about", "kcal"),
        ("Fibre", s.fibre, fibre, "of", "g"),
    ] {
        r.push(SumView {
            name,
            now: whole(x),
            of: match of {
                Some(n) => format!("{about} {} {unit}", whole(n)),
                None => unit.into(),
            },
            percent: match of {
                Some(n) => percent(x, n),
                None => 0,
            },
        });
    }
    r
}

fn protein_target(t: &Target) -> f64 {
    t.protein
}

fn kcal_target(t: &Target) -> f64 {
    t.kcal
}

fn offer(p: &Pantry, d: Day, sum: Sum) -> Option<Offer> {
    if last_logged(&p.logs, d)? < Slot::Dinner || next_slot(p, d) == Some(Slot::Dinner) {
        return None;
    }
    let place = p.place(d);
    let least = p.targets.at(place)?.least?;
    let end = sum.plus(open_usuals(&question(p, d, Slot::Dinner)));
    if end.kcal >= least {
        return None;
    }
    let day = eaten_on(&p.logs, d);
    let mut best: Option<(Worth, IdeaView)> = None;
    for m in &p.meals {
        if !matches!(m.slot, Slot::Snack | Slot::Night) || !m.place.fits(place) {
            continue;
        }
        let Some(items) = p.foods_in(m) else { continue };
        let had = match p.log(d, m.slot) {
            Some(l) => l.items.clone(),
            None => Vec::new(),
        };
        let is_counted = m.is_usual() && had.is_empty() && m.slot == Slot::Night;
        if is_counted || breaks_rules(&p.rules, &had, &day, &items) {
            continue;
        }
        let s = Sum::of(&items);
        let closes = end.kcal + s.kcal >= least;
        let worth = (
            closes,
            !has_fried(&items),
            if closes { s.protein } else { s.kcal },
        );
        let is_better = match &best {
            Some((w, _)) => worth > *w,
            None => true,
        };
        if is_better {
            let v = IdeaView {
                id: m.id.clone(),
                name: m.name.clone(),
                slot: m.slot,
                reason: String::new(),
                foods: amounts(&items),
                numbers: s.text(),
                picks: add_picks(&had, &items),
            };
            best = Some((worth, v));
        }
    }
    let line = format!(
        "Today looks set to end under {} kcal. {}",
        whole(least),
        match best {
            Some(_) => "There is room for this:",
            None => "There is room for a little more.",
        }
    );
    Some(Offer {
        line,
        idea: best.map(offered),
    })
}

fn add_picks(had: &[FoodItem], add: &[FoodItem]) -> Vec<Pick> {
    let mut r = picks_of(had);
    for x in picks_of(add) {
        let mut is_new = true;
        for o in &mut r {
            if o.key == x.key {
                o.qty += x.qty;
                is_new = false;
            }
        }
        if is_new {
            r.push(x);
        }
    }
    r
}

fn chip_views(p: &Pantry, d: Day) -> Vec<ChipView> {
    let mut r = Vec::new();
    for m in &p.meals {
        if m.is_usual() && m.place.fits(p.place(d)) {
            if let Some(l) = p.foods_in(m) {
                r.push(ChipView {
                    name: m.name.clone(),
                    picks: picks_of(&l),
                });
            }
        }
    }
    let mut times: BTreeMap<&str, usize> = BTreeMap::new();
    for l in &p.logs {
        for x in &l.items {
            if let Some(s) = &x.food {
                *times.entry(s).or_default() += 1;
            }
        }
    }
    let mut l = Vec::new();
    for f in p.foods.values() {
        let n = times.get(f.id.as_str()).copied().unwrap_or(0);
        if n > 0 || f.had {
            let is_usual = has_tag(&f.tags, USUAL);
            l.push((Reverse(n), !is_usual, f.name.as_str(), f));
        }
    }
    l.sort_by_key(chip_order);
    for (_, _, _, f) in l {
        r.push(ChipView {
            name: f.name.clone(),
            picks: vec![Pick {
                key: f.id.clone(),
                qty: 1.0,
            }],
        });
    }
    r.truncate(MOST_CHIPS);
    r
}

type Chip<'a> = (Reverse<usize>, bool, &'a str, &'a Food);

fn chip_order<'a>(c: &Chip<'a>) -> (Reverse<usize>, bool, &'a str) {
    (c.0, c.1, c.2)
}

fn food_rows(p: &Pantry) -> Vec<FoodRow> {
    let mut r = Vec::new();
    for f in p.foods.values() {
        r.push(FoodRow {
            id: f.id.clone(),
            name: f.name.clone(),
            aka: f.aka.clone(),
            unit: f.unit.clone(),
            step: f.step,
            kcal: f.kcal,
            protein: f.protein,
            fat: f.fat,
            carb: f.carb,
            fibre: f.fibre,
            tags: f.tags.clone(),
            had: f.had,
            is_estimate: has_tag(&f.tags, ESTIMATE),
            line: format!("{}, {} kcal", unit_text(&f.unit), num(f.kcal)),
        });
    }
    r.sort_by_cached_key(row_name);
    r
}

fn row_name(f: &FoodRow) -> String {
    f.name.to_lowercase()
}

fn unit_text(s: &str) -> &str {
    if s == "1" {
        "each"
    } else {
        s
    }
}

fn meal_rows(p: &Pantry) -> Vec<MealRow> {
    let mut l = Vec::new();
    for m in &p.meals {
        l.push((m.slot, m.name.to_lowercase(), m));
    }
    l.sort_by_key(meal_order);
    let mut r = Vec::new();
    for (_, _, m) in l {
        let items = p.foods_in(m).unwrap_or_default();
        r.push(MealRow {
            id: m.id.clone(),
            name: m.name.clone(),
            slot: m.slot,
            line: if items.is_empty() {
                "One of its foods is gone.".into()
            } else {
                format!("{}. {}", m.slot.name(), Sum::of(&items).text())
            },
            picks: picks_of(&items),
        });
    }
    r
}

fn meal_order(m: &(Slot, String, &Meal)) -> (Slot, String) {
    (m.0, m.1.clone())
}

fn place_text(p: &Pantry, d: Day) -> String {
    match p.home_until {
        Some(u) if u >= d => format!("At home until {}", u.label()),
        _ if p.is_at_home => "At home".into(),
        _ => "Away from home".into(),
    }
}

pub fn food_view(
    p: &Pantry,
    today: Day,
    d: Day,
    is_healing: bool,
    found: Option<FoundView>,
) -> FoodView {
    let next = if d == today { next_slot(p, d) } else { None };
    let target = p.targets.at(p.place(d));
    let sum = Sum::of(&eaten_on(&p.logs, d));
    let ideas = match next {
        Some(s) => suggest_meals(&question(p, d, s)),
        None => Vec::new(),
    };
    let mut slots = Vec::new();
    for s in Slot::ALL {
        slots.push(slot_view(p, d, s, today));
    }
    let mut shown = Vec::new();
    for x in &ideas[..ideas.len().min(MOST_IDEAS)] {
        shown.push(idea_view(x));
    }
    FoodView {
        is_empty: p.foods.is_empty(),
        is_open: d <= today,
        title: title_of(p, d, today),
        line: if d > today {
            "This day has not started yet.".into()
        } else if d < today {
            "Tap a bottle to fix that meal.".into()
        } else {
            protein_line(target, sum, &ideas)
        },
        heading: match next {
            Some(s) => format!("For {}", spoken(s)),
            None => String::new(),
        },
        quiet: match next {
            Some(s) if shown.is_empty() => Some(format!(
                "Nothing saved for {} yet. Log one and save it as a meal, and it shows up here.",
                spoken(s)
            )),
            _ => None,
        },
        slots,
        next,
        ideas: shown,
        sums_title: if d == today {
            "Today so far".into()
        } else {
            "The whole day".into()
        },
        sums: sum_views(target, sum),
        floor: match target {
            Some(Target { least: Some(n), .. }) => Some(if is_healing {
                format!("Stay above {} while you heal.", whole(*n))
            } else {
                format!("Stay above {}.", whole(*n))
            }),
            _ => None,
        },
        offer: if d == today { offer(p, d, sum) } else { None },
        chips: chip_views(p, d),
        foods: food_rows(p),
        meals: meal_rows(p),
        targets: TargetsView {
            is_home: p.place(today) == Spot::Home,
            place: place_text(p, today),
            college: p.targets.college.clone(),
            home: p.targets.home.clone(),
            least_kcal: LEAST_KCAL_TARGET,
        },
        note: if p.note.is_empty() {
            ESTIMATES.into()
        } else {
            p.note.clone()
        },
        found,
    }
}

pub fn judge_meal(p: &Pantry, d: Day, s: Slot, items: &[FoodItem]) -> MealVerdict {
    let mut day = Vec::new();
    for l in &p.logs {
        if l.date == d && l.slot != s {
            day.extend(l.items.iter().cloned());
        }
    }
    MealVerdict {
        total: Sum::of(items).text(),
        hint: if items.is_empty() {
            None
        } else {
            fibre_hint(p, d, s, items, &day)
        },
    }
}

fn fibre_hint(p: &Pantry, d: Day, s: Slot, items: &[FoodItem], day: &[FoodItem]) -> Option<String> {
    let target = p.targets.at(p.place(d))?.fibre? * MOST_OF_FIBRE;
    let now = Sum::of(items).plus(Sum::of(day)).fibre;
    if now >= target {
        return None;
    }
    let mut all = day.to_vec();
    all.extend(items.iter().cloned());
    let mut keys = Vec::new();
    for x in items {
        keys.push(x.key());
    }
    let mut best: Option<FoodItem> = None;
    for m in &p.meals {
        if m.slot != s || !m.place.fits(p.place(d)) {
            continue;
        }
        for x in p.foods_in(m).unwrap_or_default() {
            let x = FoodItem { qty: 1.0, ..x };
            let is_best = match &best {
                Some(b) => x.fibre > b.fibre,
                None => true,
            };
            if keys.contains(&x.key())
                || !is_best
                || now + x.fibre < target
                || x.has(FRIED)
                || breaks_rules(&p.rules, items, &all, std::slice::from_ref(&x))
            {
                continue;
            }
            best = Some(x);
        }
    }
    Some(format!(
        "Add {} and you also cover most of the day's fibre.",
        soft(&best?.name)
    ))
}

#[derive(Debug, Serialize)]
pub struct FoodReport {
    pub note: String,
    pub rule: &'static str,
    pub place: String,
    pub targets: Targets,
    pub rules: Rules,
    pub foods: Vec<ReportFood>,
    pub meals: Vec<ReportMeal>,
    pub logs: Vec<ReportLog>,
}

#[derive(Debug, Serialize)]
pub struct ReportFood {
    pub id: String,
    pub name: String,
    pub unit: String,
    pub kcal: f64,
    pub protein: f64,
    pub fat: f64,
    pub carb: f64,
    pub fibre: f64,
    pub tags: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct ReportMeal {
    pub id: String,
    pub name: String,
    pub slot: Slot,
    pub place: Spot,
    pub items: Vec<MealItem>,
}

#[derive(Debug, Serialize)]
pub struct ReportLog {
    pub date: Day,
    pub slot: Slot,
    pub items: Vec<FoodItem>,
    pub kcal: f64,
    pub protein: f64,
    pub fibre: f64,
}

pub fn report_food(p: &Pantry, today: Day) -> FoodReport {
    let (mut foods, mut meals, mut logs) = (Vec::new(), Vec::new(), Vec::new());
    for f in p.foods.values() {
        foods.push(ReportFood {
            id: f.id.clone(),
            name: f.name.clone(),
            unit: f.unit.clone(),
            kcal: f.kcal,
            protein: f.protein,
            fat: f.fat,
            carb: f.carb,
            fibre: f.fibre,
            tags: f.tags.clone(),
        });
    }
    for m in &p.meals {
        meals.push(ReportMeal {
            id: m.id.clone(),
            name: m.name.clone(),
            slot: m.slot,
            place: m.place,
            items: m.items.clone(),
        });
    }
    for l in &p.logs {
        if (0..REPORT_DAYS).contains(&today.days_since(l.date)) {
            let s = Sum::of(&l.items);
            logs.push(ReportLog {
                date: l.date,
                slot: l.slot,
                items: l.items.clone(),
                kcal: s.kcal,
                protein: s.protein,
                fibre: s.fibre,
            });
        }
    }
    FoodReport {
        note: ESTIMATES.into(),
        rule: "Amounts are in units of each food. Never suggest going under the least calories, and never push the user to eat less.",
        place: place_text(p, today),
        targets: p.targets.clone(),
        rules: p.rules.clone(),
        foods,
        meals,
        logs,
    }
}
