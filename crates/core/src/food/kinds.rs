use super::words::{num, whole};
use super::{HOME_UNTIL, NOTE, RULES, TARGETS};
use crate::inbox::check_line;
use crate::store::{as_text, flag, Record};
use crate::{Day, Error, Result};
use serde::{Deserialize, Serialize, Serializer};
use std::collections::BTreeMap;

pub const MOST_FOODS: usize = 500;
pub const MOST_MEALS: usize = 200;
pub const MOST_ITEMS: usize = 30;
pub const MOST_FOOD_NAME: usize = 80;
pub const MOST_UNIT: usize = 30;
pub const MOST_QTY: f64 = 100.0;
pub const LEAST_KCAL_TARGET: f64 = 1500.0;
pub const MOST_KCAL_TARGET: f64 = 8000.0;
const MOST_KCAL: f64 = 5000.0;
const MOST_GRAMS: f64 = 500.0;
const MOST_FIBRE_TARGET: f64 = 150.0;
const MOST_WORDS: usize = 20;
const MOST_WORD: usize = 60;
const MOST_ID: usize = 80;
const MOST_NOTE: usize = 400;
const MOST_EGGS: u32 = 50;
const YOLK_FAT: f64 = 5.0;
const USUAL_START: &str = "usual-";
pub const EGG: &str = "egg";
pub const LEAN: &str = "lean";
pub const FRIED: &str = "fried";
pub const USUAL: &str = "usual";
pub const ESTIMATE: &str = "estimate";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Slot {
    Breakfast,
    Lunch,
    Snack,
    Dinner,
    Night,
}

impl Slot {
    pub const ALL: [Slot; 5] = [
        Slot::Breakfast,
        Slot::Lunch,
        Slot::Snack,
        Slot::Dinner,
        Slot::Night,
    ];

    pub fn name(self) -> &'static str {
        ["Breakfast", "Lunch", "Snack", "Dinner", "Night"][self as usize]
    }

    pub fn word(self) -> &'static str {
        ["breakfast", "lunch", "snack", "dinner", "night"][self as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Spot {
    Any,
    #[serde(alias = "away")]
    College,
    Home,
}

impl Spot {
    pub fn text(self) -> &'static str {
        match self {
            Spot::Any => "anywhere",
            Spot::College => "away from home",
            Spot::Home => "at home",
        }
    }

    pub fn fits(self, at: Spot) -> bool {
        self == Spot::Any || self == at
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Food {
    pub id: String,
    pub name: String,
    #[serde(with = "as_text")]
    pub aka: Vec<String>,
    pub unit: String,
    pub step: f64,
    pub kcal: f64,
    pub protein: f64,
    pub fat: f64,
    pub carb: f64,
    pub fibre: f64,
    #[serde(with = "as_text")]
    pub tags: Vec<String>,
    #[serde(with = "flag")]
    pub had: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MealItem {
    pub food: String,
    #[serde(serialize_with = "tidy")]
    pub qty: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Meal {
    pub id: String,
    pub name: String,
    pub slot: Slot,
    pub place: Spot,
    #[serde(with = "as_text")]
    pub items: Vec<MealItem>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FoodItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub food: Option<String>,
    pub name: String,
    pub unit: String,
    #[serde(serialize_with = "tidy")]
    pub step: f64,
    #[serde(serialize_with = "tidy")]
    pub qty: f64,
    #[serde(serialize_with = "tidy")]
    pub kcal: f64,
    #[serde(serialize_with = "tidy")]
    pub protein: f64,
    #[serde(serialize_with = "tidy")]
    pub fat: f64,
    #[serde(serialize_with = "tidy")]
    pub carb: f64,
    #[serde(serialize_with = "tidy")]
    pub fibre: f64,
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FoodLog {
    pub date: Day,
    pub slot: Slot,
    #[serde(with = "as_text")]
    pub items: Vec<FoodItem>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Target {
    #[serde(serialize_with = "tidy")]
    pub kcal: f64,
    #[serde(serialize_with = "tidy_maybe", skip_serializing_if = "Option::is_none")]
    pub least: Option<f64>,
    #[serde(serialize_with = "tidy")]
    pub protein: f64,
    #[serde(serialize_with = "tidy_maybe", skip_serializing_if = "Option::is_none")]
    pub protein_top: Option<f64>,
    #[serde(serialize_with = "tidy_maybe", skip_serializing_if = "Option::is_none")]
    pub fat: Option<f64>,
    #[serde(serialize_with = "tidy_maybe", skip_serializing_if = "Option::is_none")]
    pub fibre: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Targets {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub college: Option<Target>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub home: Option<Target>,
}

impl Targets {
    pub fn at(&self, p: Spot) -> Option<&Target> {
        match p {
            Spot::Home => self.home.as_ref().or(self.college.as_ref()),
            _ => self.college.as_ref().or(self.home.as_ref()),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Rules {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub egg_whites_per_meal: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub yolks_per_day: Option<u32>,
}

#[derive(Clone, Debug, Default)]
pub struct Pantry {
    pub foods: BTreeMap<String, Food>,
    pub meals: Vec<Meal>,
    pub logs: Vec<FoodLog>,
    pub targets: Targets,
    pub rules: Rules,
    pub home_until: Option<Day>,
    pub note: String,
    pub is_at_home: bool,
}

impl Pantry {
    pub fn place(&self, d: Day) -> Spot {
        if self.is_at_home || self.home_until >= Some(d) {
            Spot::Home
        } else {
            Spot::College
        }
    }

    pub fn log(&self, d: Day, s: Slot) -> Option<&FoodLog> {
        for l in &self.logs {
            if l.date == d && l.slot == s {
                return Some(l);
            }
        }
        None
    }

    pub fn meal(&self, id: &str) -> Option<&Meal> {
        for m in &self.meals {
            if m.id == id {
                return Some(m);
            }
        }
        None
    }

    pub fn foods_in(&self, m: &Meal) -> Option<Vec<FoodItem>> {
        foods_in(&self.foods, m)
    }
}

pub fn foods_in(foods: &BTreeMap<String, Food>, m: &Meal) -> Option<Vec<FoodItem>> {
    let mut r = Vec::new();
    for x in &m.items {
        r.push(FoodItem::of(foods.get(&x.food)?, x.qty));
    }
    Some(r)
}

impl Meal {
    pub fn is_usual(&self) -> bool {
        self.id.starts_with(USUAL_START)
    }
}

impl FoodItem {
    pub fn of(f: &Food, qty: f64) -> FoodItem {
        FoodItem {
            food: Some(f.id.clone()),
            name: f.name.clone(),
            unit: f.unit.clone(),
            step: f.step,
            qty,
            kcal: f.kcal,
            protein: f.protein,
            fat: f.fat,
            carb: f.carb,
            fibre: f.fibre,
            tags: f.tags.clone(),
        }
    }

    pub fn key(&self) -> String {
        match &self.food {
            Some(s) => s.clone(),
            None => format!("name:{}", self.name),
        }
    }

    pub fn has(&self, tag: &str) -> bool {
        has_tag(&self.tags, tag)
    }

    pub fn whites(&self) -> f64 {
        if self.has(EGG) && self.has(LEAN) {
            self.qty
        } else {
            0.0
        }
    }

    pub fn yolks(&self) -> f64 {
        if self.has(EGG) && !self.has(LEAN) {
            self.qty * (self.fat / YOLK_FAT).floor().max(1.0)
        } else {
            0.0
        }
    }
}

pub fn has_tag(l: &[String], tag: &str) -> bool {
    for s in l {
        if s == tag {
            return true;
        }
    }
    false
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sum {
    pub kcal: f64,
    pub protein: f64,
    pub fibre: f64,
}

impl Sum {
    pub fn of(l: &[FoodItem]) -> Sum {
        let mut r = Sum::default();
        r.add(l);
        r
    }

    pub fn add(&mut self, l: &[FoodItem]) {
        for x in l {
            self.kcal += x.kcal * x.qty;
            self.protein += x.protein * x.qty;
            self.fibre += x.fibre * x.qty;
        }
    }

    pub fn plus(self, o: Sum) -> Sum {
        Sum {
            kcal: self.kcal + o.kcal,
            protein: self.protein + o.protein,
            fibre: self.fibre + o.fibre,
        }
    }

    pub fn text(self) -> String {
        format!(
            "{} kcal, {} g protein",
            whole(self.kcal),
            whole(self.protein)
        )
    }
}

pub struct Fault {
    pub field: &'static str,
    pub text: String,
}

pub type Checked = std::result::Result<(), Fault>;

impl From<Fault> for Error {
    fn from(f: Fault) -> Error {
        Error::Invalid(f.text)
    }
}

fn fault(field: &'static str, text: impl Into<String>) -> Checked {
    Err(Fault {
        field,
        text: text.into(),
    })
}

fn check_words(field: &'static str, s: &str, most: usize, what: &str) -> Checked {
    if s.trim() != s || s.is_empty() {
        return fault(field, format!("Give the {what}, without spaces around it."));
    }
    match check_line(s, 1, most, what) {
        Ok(()) => Ok(()),
        Err(e) => fault(field, e.to_string()),
    }
}

fn check_range(field: &'static str, x: f64, least: f64, most: f64, what: &str) -> Checked {
    if !(least..=most).contains(&x) {
        return fault(
            field,
            format!("The {what} must be from {} to {}.", num(least), num(most)),
        );
    }
    Ok(())
}

fn check_id(field: &'static str, s: &str) -> Checked {
    if s.is_empty() || s.chars().count() > MOST_ID || !s.chars().all(is_id_char) {
        return fault(
            field,
            format!("An id is up to {MOST_ID} letters, numbers and dashes, such as brown-bread."),
        );
    }
    Ok(())
}

fn is_id_char(c: char) -> bool {
    c.is_alphanumeric() || c == '-' || c == '_'
}

fn check_list(field: &'static str, l: &[String], what: &str) -> Checked {
    if l.len() > MOST_WORDS {
        return fault(field, format!("Give at most {MOST_WORDS} {what}s."));
    }
    for s in l {
        check_words(field, s, MOST_WORD, what)?;
    }
    Ok(())
}

struct Numbers<'a> {
    name: &'a str,
    unit: &'a str,
    step: f64,
    kcal: f64,
    protein: f64,
    fat: f64,
    carb: f64,
    fibre: f64,
    tags: &'a [String],
}

fn check_numbers(x: &Numbers) -> Checked {
    check_words("name", x.name, MOST_FOOD_NAME, "food name")?;
    check_words("unit", x.unit, MOST_UNIT, "unit")?;
    check_range("step", x.step, 0.01, MOST_QTY, "step")?;
    check_range("kcal", x.kcal, 0.0, MOST_KCAL, "calories")?;
    for (k, n, what) in [
        ("protein", x.protein, "protein in grams"),
        ("fat", x.fat, "fat in grams"),
        ("carb", x.carb, "carbs in grams"),
        ("fibre", x.fibre, "fibre in grams"),
    ] {
        check_range(k, n, 0.0, MOST_GRAMS, what)?;
    }
    check_list("tags", x.tags, "tag")
}

fn check_qty(x: f64) -> Checked {
    if !(0.01..=MOST_QTY).contains(&x) {
        return fault(
            "qty",
            format!("An amount must be from 0.01 to {}.", num(MOST_QTY)),
        );
    }
    Ok(())
}

pub fn check_food(f: &Food) -> Checked {
    check_id("id", &f.id)?;
    check_list("aka", &f.aka, "other name")?;
    check_numbers(&Numbers {
        name: &f.name,
        unit: &f.unit,
        step: f.step,
        kcal: f.kcal,
        protein: f.protein,
        fat: f.fat,
        carb: f.carb,
        fibre: f.fibre,
        tags: &f.tags,
    })
}

pub fn check_item(x: &FoodItem) -> Checked {
    if let Some(s) = &x.food {
        check_id("food", s)?;
    }
    check_qty(x.qty)?;
    check_numbers(&Numbers {
        name: &x.name,
        unit: &x.unit,
        step: x.step,
        kcal: x.kcal,
        protein: x.protein,
        fat: x.fat,
        carb: x.carb,
        fibre: x.fibre,
        tags: &x.tags,
    })
}

pub fn check_meal(m: &Meal) -> Checked {
    check_id("id", &m.id)?;
    check_words("name", &m.name, MOST_FOOD_NAME, "meal name")?;
    if m.items.is_empty() || m.items.len() > MOST_ITEMS {
        return fault("items", format!("A meal has 1 to {MOST_ITEMS} foods."));
    }
    let mut seen = Vec::new();
    for x in &m.items {
        check_id("food", &x.food)?;
        check_qty(x.qty)?;
        if seen.contains(&&x.food) {
            return fault("items", twice(&x.food));
        }
        seen.push(&x.food);
    }
    Ok(())
}

pub fn check_log(l: &FoodLog) -> Checked {
    if l.items.is_empty() || l.items.len() > MOST_ITEMS {
        return fault("items", format!("A meal has 1 to {MOST_ITEMS} foods."));
    }
    let mut seen = Vec::new();
    for x in &l.items {
        check_item(x)?;
        let k = x.key();
        if seen.contains(&k) {
            return fault("items", twice(&x.name));
        }
        seen.push(k);
    }
    Ok(())
}

fn twice(s: &str) -> String {
    format!("{s} is there twice. Put it once, with the whole amount.")
}

pub fn check_target(t: &Target) -> Checked {
    check_range(
        "kcal",
        t.kcal,
        LEAST_KCAL_TARGET,
        MOST_KCAL_TARGET,
        "daily calories",
    )?;
    if let Some(n) = t.least {
        check_range(
            "least",
            n,
            LEAST_KCAL_TARGET,
            t.kcal,
            "least calories a day",
        )?;
    }
    check_range("protein", t.protein, 1.0, MOST_GRAMS, "protein in grams")?;
    if let Some(n) = t.protein_top {
        check_range("proteinTop", n, t.protein, MOST_GRAMS, "top protein")?;
    }
    if let Some(n) = t.fat {
        check_range("fat", n, 1.0, MOST_GRAMS, "fat in grams")?;
    }
    if let Some(n) = t.fibre {
        check_range("fibre", n, 1.0, MOST_FIBRE_TARGET, "fibre in grams")?;
    }
    Ok(())
}

pub fn check_rules(r: &Rules) -> Checked {
    for (k, n) in [
        ("eggWhitesPerMeal", r.egg_whites_per_meal),
        ("yolksPerDay", r.yolks_per_day),
    ] {
        if n.unwrap_or(0) > MOST_EGGS {
            return fault(k, format!("The {k} rule must be from 0 to {MOST_EGGS}."));
        }
    }
    Ok(())
}

pub fn check_note(s: &str) -> Checked {
    match check_line(s, 0, MOST_NOTE, "note") {
        Ok(()) => Ok(()),
        Err(e) => fault("note", e.to_string()),
    }
}

pub fn check_setting(key: &str, value: &str) -> Result<()> {
    if value.is_empty() {
        return Ok(());
    }
    match key {
        TARGETS => {
            let t: Targets = serde_json::from_str(value)?;
            for x in [&t.college, &t.home].into_iter().flatten() {
                check_target(x)?;
            }
        }
        RULES => check_rules(&serde_json::from_str(value)?)?,
        HOME_UNTIL => {
            if Day::try_from(value.to_string()).is_err() {
                return Err(Error::Invalid("That is not a date.".into()));
            }
        }
        NOTE => check_note(value)?,
        _ => {}
    }
    Ok(())
}

impl Record for Food {
    const TABLE: &'static str = "food";
    const KEYS: &'static [&'static str] = &["id"];

    fn check(&self) -> Result<()> {
        Ok(check_food(self)?)
    }
}

impl Record for Meal {
    const TABLE: &'static str = "meal";
    const KEYS: &'static [&'static str] = &["id"];

    fn check(&self) -> Result<()> {
        Ok(check_meal(self)?)
    }
}

impl Record for FoodLog {
    const TABLE: &'static str = "food_log";
    const KEYS: &'static [&'static str] = &["date", "slot"];

    fn check(&self) -> Result<()> {
        Ok(check_log(self)?)
    }
}

pub fn tidy<S: Serializer>(x: &f64, s: S) -> std::result::Result<S::Ok, S::Error> {
    if x.fract() == 0.0 && x.abs() < 1e12 {
        s.serialize_i64(*x as i64)
    } else {
        s.serialize_f64(*x)
    }
}

fn tidy_maybe<S: Serializer>(x: &Option<f64>, s: S) -> std::result::Result<S::Ok, S::Error> {
    match x {
        Some(n) => tidy(n, s),
        None => s.serialize_none(),
    }
}
