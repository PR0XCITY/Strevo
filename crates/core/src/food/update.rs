use super::kinds::*;
use super::plain::Page;
use super::words::{amounts, num};
use super::{HOME_UNTIL, NOTE, RULES, TARGETS};
use crate::store::Setting;
use crate::{Day, Error, Result};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::value::RawValue;
use std::collections::{BTreeMap, BTreeSet};

pub const MOST_FILE_BYTES: usize = 1_000_000;
pub const MOST_FILE_LOGS: usize = 400;
const SCHEMA: u32 = 1;

pub type Given<T> = Option<Option<T>>;

fn given<'a, T: Deserialize<'a>, D: Deserializer<'a>>(
    d: D,
) -> std::result::Result<Given<T>, D::Error> {
    Ok(Some(Option::deserialize(d)?))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Parts<'a> {
    schema: Option<u32>,
    #[serde(default, deserialize_with = "given")]
    note: Given<String>,
    #[serde(borrow)]
    targets: Option<&'a RawValue>,
    #[serde(borrow)]
    rules: Option<&'a RawValue>,
    #[serde(default, deserialize_with = "given")]
    home_until: Given<Day>,
    slots: Option<Vec<Slot>>,
    #[serde(borrow)]
    foods: Option<Vec<&'a RawValue>>,
    #[serde(borrow)]
    meals: Option<Vec<&'a RawValue>>,
    #[serde(borrow)]
    logs: Option<Vec<&'a RawValue>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TargetSets<'a> {
    #[serde(borrow, alias = "away")]
    college: Option<&'a RawValue>,
    #[serde(borrow)]
    home: Option<&'a RawValue>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct TargetPatch {
    kcal: Option<f64>,
    #[serde(default, deserialize_with = "given")]
    least: Given<f64>,
    protein: Option<f64>,
    #[serde(default, deserialize_with = "given")]
    protein_top: Given<f64>,
    #[serde(default, deserialize_with = "given")]
    fat: Given<f64>,
    #[serde(default, deserialize_with = "given")]
    fibre: Given<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RulePatch {
    #[serde(default, deserialize_with = "given")]
    egg_whites_per_meal: Given<u32>,
    #[serde(default, deserialize_with = "given")]
    yolks_per_day: Given<u32>,
}

#[derive(Deserialize)]
struct Named {
    id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FoodPatch {
    id: String,
    #[serde(default)]
    remove: bool,
    name: Option<String>,
    aka: Option<Vec<String>>,
    unit: Option<String>,
    step: Option<f64>,
    kcal: Option<f64>,
    protein: Option<f64>,
    fat: Option<f64>,
    carb: Option<f64>,
    fibre: Option<f64>,
    tags: Option<Vec<String>>,
    had: Option<bool>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MealPatch<'a> {
    id: String,
    #[serde(default)]
    remove: bool,
    name: Option<String>,
    slot: Option<Slot>,
    place: Option<Spot>,
    #[serde(borrow)]
    items: Option<Vec<&'a RawValue>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LogPatch<'a> {
    date: Day,
    slot: Slot,
    #[serde(default)]
    remove: bool,
    #[serde(borrow)]
    items: Option<Vec<&'a RawValue>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ItemPatch {
    food: Option<String>,
    name: Option<String>,
    unit: Option<String>,
    step: Option<f64>,
    qty: f64,
    kcal: Option<f64>,
    protein: Option<f64>,
    fat: Option<f64>,
    carb: Option<f64>,
    fibre: Option<f64>,
    tags: Option<Vec<String>>,
}

pub struct FoodFile<'a> {
    page: Page<'a>,
    parts: Parts<'a>,
}

impl FoodFile<'_> {
    pub fn is_one_log(&self) -> bool {
        self.has_only(false) && count(&self.parts.logs) == 1
    }

    pub fn is_meals(&self, most: usize) -> bool {
        self.has_only(true) && (1..=most).contains(&count(&self.parts.meals))
    }

    fn has_only(&self, meals: bool) -> bool {
        let p = &self.parts;
        p.note.is_none()
            && p.targets.is_none()
            && p.rules.is_none()
            && p.home_until.is_none()
            && p.foods.is_none()
            && (if meals {
                p.logs.is_none()
            } else {
                p.meals.is_none()
            })
    }
}

fn count<T>(l: &Option<Vec<T>>) -> usize {
    match l {
        Some(l) => l.len(),
        None => 0,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ChangeKind {
    New,
    Changed,
    Removed,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Part {
    pub label: &'static str,
    pub old: String,
    pub new: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ChangeLine {
    pub group: &'static str,
    pub name: String,
    pub kind: ChangeKind,
    pub detail: String,
    pub parts: Vec<Part>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Row {
    Food(Food),
    Meal(Meal),
    Log(FoodLog),
    Setting(Setting),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Put {
    pub row: Row,
    pub is_gone: bool,
}

#[derive(Debug, Default)]
pub struct Update {
    pub changes: Vec<ChangeLine>,
    pub puts: Vec<Put>,
}

impl Update {
    fn put(&mut self, row: Row, is_gone: bool) {
        self.puts.push(Put { row, is_gone });
    }

    fn note(&mut self, group: &'static str, name: &str, kind: ChangeKind, detail: String) {
        self.changes.push(ChangeLine {
            group,
            name: name.into(),
            kind,
            detail,
            parts: Vec::new(),
        });
    }

    fn compare(&mut self, group: &'static str, name: &str, l: &[(&'static str, String, String)]) {
        let mut parts = Vec::new();
        for (label, old, new) in l {
            if old != new {
                parts.push(Part {
                    label,
                    old: old.clone(),
                    new: new.clone(),
                });
            }
        }
        if !parts.is_empty() {
            self.changes.push(ChangeLine {
                group,
                name: name.into(),
                kind: ChangeKind::Changed,
                detail: String::new(),
                parts,
            });
        }
    }
}

pub(crate) fn setting(key: &str, value: String) -> Row {
    Row::Setting(Setting {
        key: key.into(),
        value,
        local: false,
    })
}

fn invalid<T>(s: &str) -> Result<T> {
    Err(Error::Invalid(s.into()))
}

fn inside_fence(s: &str) -> &str {
    let s = s.trim_start_matches('\u{feff}').trim();
    let Some(r) = s.strip_prefix("```") else {
        return s;
    };
    let r = match r.split_once('\n') {
        Some((_, r)) => r,
        None => r,
    };
    r.trim_end().trim_end_matches("```").trim()
}

pub fn read_food_file(s: &str) -> Result<FoodFile<'_>> {
    if s.len() > MOST_FILE_BYTES {
        return invalid("That is larger than 1 MB. Give a smaller part.");
    }
    let page = Page::new(s);
    let t = inside_fence(s);
    if t.is_empty() {
        return invalid("There is nothing in it.");
    }
    let parts: Parts = page.read(t, "")?;
    if parts.schema.unwrap_or(SCHEMA) != SCHEMA {
        return Err(page.wrong(t, "schema", "", "This is for a newer Strevo."));
    }
    if parts.slots.as_ref().is_some_and(is_other_slots) {
        let m = "The slots are breakfast, lunch, snack, dinner and night. Take this out.";
        return Err(page.wrong(t, "slots", "", m));
    }
    if let Some(Some(n)) = &parts.note {
        if let Err(f) = check_note(n) {
            return Err(page.wrong(t, f.field, "", &f.text));
        }
    }
    for (k, n, most) in [
        ("foods", count(&parts.foods), MOST_FOODS),
        ("meals", count(&parts.meals), MOST_MEALS),
        ("logs", count(&parts.logs), MOST_FILE_LOGS),
    ] {
        if n > most {
            let m = format!("That is too many at once. Give at most {most}.");
            return Err(page.wrong(t, k, "", &m));
        }
    }
    Ok(FoodFile { page, parts })
}

fn is_other_slots(l: &Vec<Slot>) -> bool {
    l.as_slice() != Slot::ALL
}

pub fn plan_update(f: &FoodFile, p: &Pantry, today: Day) -> Result<Update> {
    let mut u = Update::default();
    plan_settings(f, p, &mut u)?;
    let foods = plan_foods(f, p, &mut u)?;
    plan_meals(f, p, &foods, &mut u)?;
    check_use(f, p, &foods, &u)?;
    plan_logs(f, p, &foods, today, &mut u)?;
    Ok(u)
}

fn plan_settings(f: &FoodFile, p: &Pantry, u: &mut Update) -> Result<()> {
    let x = &f.parts;
    if let Some(r) = x.targets {
        let s: TargetSets = f.page.read(r.get(), "targets")?;
        let mut t = p.targets.clone();
        for (raw, slot, name) in [
            (s.college, &mut t.college, "Away from home"),
            (s.home, &mut t.home, "At home"),
        ] {
            if let Some(raw) = raw {
                *slot = Some(patch_target(f, raw.get(), slot.as_ref(), name, u)?);
            }
        }
        if t != p.targets {
            u.put(setting(TARGETS, serde_json::to_string(&t)?), false);
        }
    }
    if let Some(r) = x.rules {
        let s: RulePatch = f.page.read(r.get(), "rules")?;
        let n = Rules {
            egg_whites_per_meal: s.egg_whites_per_meal.unwrap_or(p.rules.egg_whites_per_meal),
            yolks_per_day: s.yolks_per_day.unwrap_or(p.rules.yolks_per_day),
        };
        if let Err(e) = check_rules(&n) {
            return Err(f.page.wrong(r.get(), e.field, "rules", &e.text));
        }
        u.compare(
            "Rules",
            "Eggs",
            &[
                (
                    "Whites in a meal",
                    count_text(p.rules.egg_whites_per_meal),
                    count_text(n.egg_whites_per_meal),
                ),
                (
                    "Yolks in a day",
                    count_text(p.rules.yolks_per_day),
                    count_text(n.yolks_per_day),
                ),
            ],
        );
        if n != p.rules {
            u.put(setting(RULES, serde_json::to_string(&n)?), false);
        }
    }
    if let Some(d) = x.home_until {
        u.compare(
            "Rules",
            "At home until",
            &[("", day_text(p.home_until), day_text(d))],
        );
        if d != p.home_until {
            u.put(
                setting(HOME_UNTIL, d.map(String::from).unwrap_or_default()),
                false,
            );
        }
    }
    if let Some(n) = &x.note {
        let n = n.clone().unwrap_or_default();
        u.compare("Rules", "Note", &[("", or_none(&p.note), or_none(&n))]);
        if n != p.note {
            u.put(setting(NOTE, n), false);
        }
    }
    Ok(())
}

fn day_text(d: Option<Day>) -> String {
    match d {
        Some(d) => format!("{} {}", d.long_label(), d.year()),
        None => "not set".into(),
    }
}

fn or_none(s: &str) -> String {
    if s.is_empty() { "none" } else { s }.into()
}

fn count_text(n: Option<u32>) -> String {
    match n {
        Some(n) => format!("up to {n}"),
        None => "no rule".into(),
    }
}

fn grams(n: Option<f64>) -> String {
    match n {
        Some(n) => format!("{} g", num(n)),
        None => "not set".into(),
    }
}

fn energy(n: Option<f64>) -> String {
    match n {
        Some(n) => format!("{} kcal", num(n)),
        None => "not set".into(),
    }
}

fn patch_target<'a>(
    f: &FoodFile<'a>,
    raw: &'a str,
    old: Option<&Target>,
    name: &'static str,
    u: &mut Update,
) -> Result<Target> {
    let who = format!("targets {}", name.to_lowercase());
    let x: TargetPatch = f.page.read(raw, &who)?;
    let Some(kcal) = x.kcal.or(old.map(kcal_of)) else {
        return Err(f.page.wrong(raw, "", &who, "\"kcal\" is missing."));
    };
    let Some(protein) = x.protein.or(old.map(protein_of)) else {
        return Err(f.page.wrong(raw, "", &who, "\"protein\" is missing."));
    };
    let (mut least, mut top, mut fat, mut fibre) = (None, None, None, None);
    if let Some(o) = old {
        (least, top, fat, fibre) = (o.least, o.protein_top, o.fat, o.fibre);
    }
    let n = Target {
        kcal,
        least: x.least.unwrap_or(least),
        protein,
        protein_top: x.protein_top.unwrap_or(top),
        fat: x.fat.unwrap_or(fat),
        fibre: x.fibre.unwrap_or(fibre),
    };
    if let Err(e) = check_target(&n) {
        return Err(f.page.wrong(raw, e.field, &who, &e.text));
    }
    note_target(old, &n, name, u);
    Ok(n)
}

fn note_target(old: Option<&Target>, n: &Target, name: &str, u: &mut Update) {
    let Some(o) = old else {
        let s = format!("{} kcal, {} g protein", num(n.kcal), num(n.protein));
        return u.note("Targets", name, ChangeKind::New, s);
    };
    u.compare(
        "Targets",
        name,
        &[
            ("Calories", energy(Some(o.kcal)), energy(Some(n.kcal))),
            ("At least", energy(o.least), energy(n.least)),
            ("Protein", grams(Some(o.protein)), grams(Some(n.protein))),
            ("Protein, top", grams(o.protein_top), grams(n.protein_top)),
            ("Fat", grams(o.fat), grams(n.fat)),
            ("Fibre", grams(o.fibre), grams(n.fibre)),
        ],
    );
}

fn kcal_of(t: &Target) -> f64 {
    t.kcal
}

fn protein_of(t: &Target) -> f64 {
    t.protein
}

fn name_of(raw: &str) -> String {
    match serde_json::from_str::<Named>(raw) {
        Ok(n) if !n.id.is_empty() => n.id.chars().take(MOST_FOOD_NAME).collect(),
        _ => String::new(),
    }
}

fn first_time(
    f: &FoodFile,
    seen: &mut BTreeSet<String>,
    id: &str,
    raw: &str,
    who: &str,
) -> Result<()> {
    if seen.insert(id.into()) {
        return Ok(());
    }
    Err(f.page.wrong(raw, "id", who, "This is there twice."))
}

fn plan_foods(f: &FoodFile, p: &Pantry, u: &mut Update) -> Result<BTreeMap<String, Food>> {
    let mut foods = p.foods.clone();
    let mut seen = BTreeSet::new();
    for r in f.parts.foods.iter().flatten() {
        let raw = r.get();
        let who = name_of(raw);
        let x: FoodPatch = f.page.read(raw, &who)?;
        first_time(f, &mut seen, &x.id, raw, &who)?;
        let old = p.foods.get(&x.id);
        if x.remove {
            let Some(o) = old else { continue };
            foods.remove(&x.id);
            u.note("Foods", &o.name, ChangeKind::Removed, food_text(o));
            u.put(Row::Food(o.clone()), true);
            continue;
        }
        let n = match patch_food(x, old) {
            Ok(n) => n,
            Err(m) => return Err(f.page.wrong(raw, "", &who, m)),
        };
        if let Err(e) = check_food(&n) {
            return Err(f.page.wrong(raw, e.field, &who, &e.text));
        }
        note_food(old, &n, u);
        foods.insert(n.id.clone(), n);
    }
    if foods.len() > MOST_FOODS.max(p.foods.len()) {
        return invalid("That is a long list of foods. Remove some first.");
    }
    Ok(foods)
}

fn patch_food(x: FoodPatch, old: Option<&Food>) -> std::result::Result<Food, &'static str> {
    let mut n = match old {
        Some(o) => o.clone(),
        None => Food {
            id: x.id,
            name: x.name.clone().ok_or("\"name\" is missing.")?,
            aka: Vec::new(),
            unit: x.unit.clone().ok_or("\"unit\" is missing.")?,
            step: 1.0,
            kcal: x.kcal.ok_or("\"kcal\" is missing.")?,
            protein: 0.0,
            fat: 0.0,
            carb: 0.0,
            fibre: 0.0,
            tags: Vec::new(),
            had: false,
        },
    };
    for (o, v) in [
        (&mut n.step, x.step),
        (&mut n.kcal, x.kcal),
        (&mut n.protein, x.protein),
        (&mut n.fat, x.fat),
        (&mut n.carb, x.carb),
        (&mut n.fibre, x.fibre),
    ] {
        *o = v.unwrap_or(*o);
    }
    n.name = x.name.unwrap_or(n.name);
    n.unit = x.unit.unwrap_or(n.unit);
    n.aka = x.aka.unwrap_or(n.aka);
    n.tags = x.tags.unwrap_or(n.tags);
    n.had = x.had.unwrap_or(n.had);
    Ok(n)
}

fn food_text(f: &Food) -> String {
    format!(
        "{}, {} kcal, {} g protein",
        f.unit,
        num(f.kcal),
        num(f.protein)
    )
}

fn yes_no(b: bool) -> String {
    if b { "yes" } else { "no" }.into()
}

pub(crate) fn note_food(old: Option<&Food>, n: &Food, u: &mut Update) {
    let Some(o) = old else {
        u.note("Foods", &n.name, ChangeKind::New, food_text(n));
        u.put(Row::Food(n.clone()), false);
        return;
    };
    if o == n {
        return;
    }
    let mut l = vec![
        ("Name", o.name.clone(), n.name.clone()),
        ("Unit", o.unit.clone(), n.unit.clone()),
        ("Step", num(o.step), num(n.step)),
        ("Calories", energy(Some(o.kcal)), energy(Some(n.kcal))),
    ];
    for (k, a, b) in [
        ("Protein", o.protein, n.protein),
        ("Fat", o.fat, n.fat),
        ("Carbs", o.carb, n.carb),
        ("Fibre", o.fibre, n.fibre),
    ] {
        l.push((k, grams(Some(a)), grams(Some(b))));
    }
    l.push((
        "Tags",
        or_none(&o.tags.join(", ")),
        or_none(&n.tags.join(", ")),
    ));
    l.push((
        "Other names",
        or_none(&o.aka.join(", ")),
        or_none(&n.aka.join(", ")),
    ));
    l.push(("Had before", yes_no(o.had), yes_no(n.had)));
    u.compare("Foods", &o.name, &l);
    u.put(Row::Food(n.clone()), false);
}

fn plan_meals(
    f: &FoodFile,
    p: &Pantry,
    foods: &BTreeMap<String, Food>,
    u: &mut Update,
) -> Result<()> {
    let mut seen = BTreeSet::new();
    let mut n = p.meals.len();
    for r in f.parts.meals.iter().flatten() {
        let raw = r.get();
        let who = name_of(raw);
        let x: MealPatch = f.page.read(raw, &who)?;
        first_time(f, &mut seen, &x.id, raw, &who)?;
        let old = p.meal(&x.id);
        if x.remove {
            let Some(o) = old else { continue };
            n -= 1;
            u.note(
                "Meals",
                &o.name,
                ChangeKind::Removed,
                meal_text(o, &p.foods),
            );
            u.put(Row::Meal(o.clone()), true);
            continue;
        }
        let m = patch_meal(f, raw, &who, x, old, foods)?;
        n += usize::from(old.is_none());
        note_meal(old, &m, &p.foods, foods, u);
    }
    if n > MOST_MEALS.max(p.meals.len()) {
        return invalid("That is a long list of meals. Remove some first.");
    }
    Ok(())
}

fn patch_meal<'a>(
    f: &FoodFile<'a>,
    raw: &'a str,
    who: &str,
    x: MealPatch<'a>,
    old: Option<&Meal>,
    foods: &BTreeMap<String, Food>,
) -> Result<Meal> {
    let mut items = Vec::new();
    for r in x.items.iter().flatten() {
        let i: MealItem = f.page.read(r.get(), who)?;
        if !foods.contains_key(&i.food) {
            return Err(f.page.wrong(r.get(), "food", who, &unknown_food(&i.food)));
        }
        items.push(i);
    }
    let m = match old {
        Some(o) => Meal {
            id: x.id,
            name: x.name.unwrap_or(o.name.clone()),
            slot: x.slot.unwrap_or(o.slot),
            place: x.place.unwrap_or(o.place),
            items: if x.items.is_some() {
                items
            } else {
                o.items.clone()
            },
        },
        None => {
            let (Some(name), Some(slot), true) = (x.name, x.slot, x.items.is_some()) else {
                let m = "A new meal needs a name, a slot and items.";
                return Err(f.page.wrong(raw, "", who, m));
            };
            Meal {
                id: x.id,
                name,
                slot,
                place: x.place.unwrap_or(Spot::Any),
                items,
            }
        }
    };
    if let Err(e) = check_meal(&m) {
        return Err(f.page.wrong(raw, e.field, who, &e.text));
    }
    Ok(m)
}

fn unknown_food(id: &str) -> String {
    let id: String = id.chars().take(MOST_FOOD_NAME).collect();
    format!("There is no food with the id \"{id}\". Add it under foods first.")
}

fn meal_text(m: &Meal, foods: &BTreeMap<String, Food>) -> String {
    let mut r = Vec::new();
    for x in &m.items {
        r.push(match foods.get(&x.food) {
            Some(f) => amounts(&[FoodItem::of(f, x.qty)]),
            None => format!("{} {}", num(x.qty), x.food),
        });
    }
    r.join(", ")
}

pub(crate) fn note_meal(
    old: Option<&Meal>,
    m: &Meal,
    before: &BTreeMap<String, Food>,
    after: &BTreeMap<String, Food>,
    u: &mut Update,
) {
    let Some(o) = old else {
        let s = format!("{}. {}", m.slot.name(), meal_text(m, after));
        u.note("Meals", &m.name, ChangeKind::New, s);
        u.put(Row::Meal(m.clone()), false);
        return;
    };
    if o == m {
        return;
    }
    let is_same = o.items == m.items;
    let (a, b) = (meal_text(o, before), meal_text(m, after));
    u.compare(
        "Meals",
        &o.name,
        &[
            ("Name", o.name.clone(), m.name.clone()),
            ("For", o.slot.word().into(), m.slot.word().into()),
            ("Place", o.place.text().into(), m.place.text().into()),
            ("Foods", a.clone(), if is_same { a } else { b }),
        ],
    );
    u.put(Row::Meal(m.clone()), false);
}

fn check_use(f: &FoodFile, p: &Pantry, foods: &BTreeMap<String, Food>, u: &Update) -> Result<()> {
    let mut meals = BTreeMap::new();
    for m in &p.meals {
        meals.insert(&m.id, m);
    }
    for x in &u.puts {
        if let Row::Meal(m) = &x.row {
            if x.is_gone {
                meals.remove(&m.id);
            } else {
                meals.insert(&m.id, m);
            }
        }
    }
    for r in f.parts.foods.iter().flatten() {
        let id = name_of(r.get());
        if foods.contains_key(&id) || !p.foods.contains_key(&id) {
            continue;
        }
        if let Some(n) = meal_with(meals.values().copied(), &id) {
            let m = format!("The meal \"{n}\" uses it. Change or remove that meal too.");
            return Err(f.page.wrong(r.get(), "remove", &id, &m));
        }
    }
    Ok(())
}

pub(crate) fn meal_with<'a>(l: impl Iterator<Item = &'a Meal>, food: &str) -> Option<&'a str> {
    for m in l {
        for x in &m.items {
            if x.food == food {
                return Some(&m.name);
            }
        }
    }
    None
}

fn plan_logs(
    f: &FoodFile,
    p: &Pantry,
    foods: &BTreeMap<String, Food>,
    today: Day,
    u: &mut Update,
) -> Result<()> {
    let mut seen = BTreeSet::new();
    for r in f.parts.logs.iter().flatten() {
        let raw = r.get();
        let x: LogPatch = f.page.read(raw, "logs")?;
        let who = format!("{} on {}", x.slot.word(), x.date);
        if x.date > today {
            let m = "That day has not started yet.";
            return Err(f.page.wrong(raw, "date", &who, m));
        }
        if !seen.insert((x.date, x.slot)) {
            return Err(f.page.wrong(raw, "slot", &who, "This meal is there twice."));
        }
        let old = p.log(x.date, x.slot);
        let name = log_name(x.date, x.slot);
        if x.remove {
            if let Some(o) = old {
                u.note("Days", &name, ChangeKind::Removed, log_text(o));
                u.put(Row::Log(o.clone()), true);
            }
            continue;
        }
        let mut items = Vec::new();
        for r in x.items.iter().flatten() {
            items.push(read_item(f, r.get(), &who, foods)?);
        }
        let n = FoodLog {
            date: x.date,
            slot: x.slot,
            items,
        };
        if let Err(e) = check_log(&n) {
            return Err(f.page.wrong(raw, e.field, &who, &e.text));
        }
        note_log(old, &n, u);
    }
    Ok(())
}

fn log_name(d: Day, s: Slot) -> String {
    format!("{}, {}", s.name(), d.label())
}

fn log_text(l: &FoodLog) -> String {
    format!("{}. {}", amounts(&l.items), Sum::of(&l.items).text())
}

pub(crate) fn note_log(old: Option<&FoodLog>, n: &FoodLog, u: &mut Update) {
    let name = log_name(n.date, n.slot);
    match old {
        Some(o) if o == n => return,
        Some(o) => {
            let l = [
                ("", amounts(&o.items), amounts(&n.items)),
                ("", Sum::of(&o.items).text(), Sum::of(&n.items).text()),
            ];
            let k = u.changes.len();
            u.compare("Days", &name, &l);
            if u.changes.len() == k {
                u.note("Days", &name, ChangeKind::Changed, "Small details".into());
            }
        }
        None => u.note("Days", &name, ChangeKind::New, log_text(n)),
    }
    u.put(Row::Log(n.clone()), false);
}

fn read_item<'a>(
    f: &FoodFile<'a>,
    raw: &'a str,
    who: &str,
    foods: &BTreeMap<String, Food>,
) -> Result<FoodItem> {
    let x: ItemPatch = f.page.read(raw, who)?;
    let known = match &x.food {
        Some(id) => foods.get(id),
        None => None,
    };
    let mut n = match (known, &x.name, x.kcal) {
        (Some(k), _, _) => FoodItem::of(k, x.qty),
        (None, Some(name), Some(kcal)) => FoodItem {
            food: x.food.clone(),
            name: name.clone(),
            unit: "1".into(),
            step: 1.0,
            qty: x.qty,
            kcal,
            protein: 0.0,
            fat: 0.0,
            carb: 0.0,
            fibre: 0.0,
            tags: Vec::new(),
        },
        _ => {
            let (field, m) = match &x.food {
                Some(id) => ("food", unknown_food(id)),
                None => {
                    let m = "Give a known food, or a name with its own kcal.";
                    ("name", m.to_string())
                }
            };
            return Err(f.page.wrong(raw, field, who, &m));
        }
    };
    for (o, v) in [
        (&mut n.step, x.step),
        (&mut n.kcal, x.kcal),
        (&mut n.protein, x.protein),
        (&mut n.fat, x.fat),
        (&mut n.carb, x.carb),
        (&mut n.fibre, x.fibre),
    ] {
        *o = v.unwrap_or(*o);
    }
    n.name = x.name.unwrap_or(n.name);
    n.unit = x.unit.unwrap_or(n.unit);
    n.tags = x.tags.unwrap_or(n.tags);
    if let Err(e) = check_item(&n) {
        return Err(f.page.wrong(raw, e.field, who, &e.text));
    }
    Ok(n)
}
