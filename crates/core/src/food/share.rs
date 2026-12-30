use super::kinds::*;
use crate::{Day, Result};
use serde::Serialize;

pub const SHARE_DAYS: [u32; 2] = [7, 30];

const EXAMPLE: &str = r#"{
  "schema": 1,
  "foods": [
    { "id": "soup", "name": "Tomato soup", "unit": "1 bowl", "step": 0.5, "kcal": 90, "protein": 2, "fat": 3, "carb": 14, "fibre": 2, "tags": [], "aka": [], "had": true }
  ],
  "meals": [
    { "id": "soup-night", "name": "Soup night", "slot": "dinner", "place": "any", "items": [{ "food": "soup", "qty": 2 }] }
  ],
  "logs": [
    { "date": "2030-09-02", "slot": "lunch", "items": [{ "food": "soup", "qty": 1 }, { "name": "Garlic bread", "unit": "1 slice", "qty": 2, "kcal": 110, "protein": 3 }] }
  ]
}"#;

#[derive(Serialize)]
struct FoodOut<'a> {
    id: &'a str,
    name: &'a str,
    unit: &'a str,
    #[serde(serialize_with = "tidy")]
    step: f64,
    #[serde(serialize_with = "tidy")]
    kcal: f64,
    #[serde(serialize_with = "tidy")]
    protein: f64,
    #[serde(serialize_with = "tidy")]
    fat: f64,
    #[serde(serialize_with = "tidy")]
    carb: f64,
    #[serde(serialize_with = "tidy")]
    fibre: f64,
    had: bool,
    tags: &'a [String],
    aka: &'a [String],
}

#[derive(Serialize)]
struct MealOut<'a> {
    id: &'a str,
    name: &'a str,
    slot: Slot,
    place: Spot,
    items: &'a [MealItem],
}

#[derive(Serialize)]
struct LogOut<'a> {
    date: Day,
    slot: Slot,
    items: &'a [FoodItem],
}

fn add_list(parts: &mut Vec<String>, name: &str, l: &[String]) {
    if l.is_empty() {
        return;
    }
    parts.push(format!("  \"{name}\": [\n    {}\n  ]", l.join(",\n    ")));
}

pub fn share_text(p: &Pantry, today: Day, days: u32) -> Result<String> {
    let mut parts = vec!["  \"schema\": 1".to_string()];
    if !p.note.is_empty() {
        parts.push(format!("  \"note\": {}", serde_json::to_string(&p.note)?));
    }
    if p.targets != Targets::default() {
        let mut l = Vec::new();
        for (k, t) in [("college", &p.targets.college), ("home", &p.targets.home)] {
            if let Some(t) = t {
                l.push(format!("    \"{k}\": {}", serde_json::to_string(t)?));
            }
        }
        parts.push(format!("  \"targets\": {{\n{}\n  }}", l.join(",\n")));
    }
    if let Some(d) = p.home_until {
        parts.push(format!("  \"homeUntil\": \"{d}\""));
    }
    if p.rules != Rules::default() {
        parts.push(format!("  \"rules\": {}", serde_json::to_string(&p.rules)?));
    }
    let mut foods = Vec::new();
    for f in p.foods.values() {
        foods.push(serde_json::to_string(&FoodOut {
            id: &f.id,
            name: &f.name,
            unit: &f.unit,
            step: f.step,
            kcal: f.kcal,
            protein: f.protein,
            fat: f.fat,
            carb: f.carb,
            fibre: f.fibre,
            had: f.had,
            tags: &f.tags,
            aka: &f.aka,
        })?);
    }
    add_list(&mut parts, "foods", &foods);
    let mut meals = Vec::new();
    for m in &p.meals {
        if p.foods_in(m).is_some() {
            meals.push(serde_json::to_string(&MealOut {
                id: &m.id,
                name: &m.name,
                slot: m.slot,
                place: m.place,
                items: &m.items,
            })?);
        }
    }
    add_list(&mut parts, "meals", &meals);
    let mut logs = Vec::new();
    for l in &p.logs {
        let back = today.days_since(l.date);
        if (0..i64::from(days)).contains(&back) {
            logs.push(serde_json::to_string(&LogOut {
                date: l.date,
                slot: l.slot,
                items: &l.items,
            })?);
        }
    }
    add_list(&mut parts, "logs", &logs);
    Ok(format!("{{\n{}\n}}\n", parts.join(",\n")))
}

pub fn food_format() -> String {
    format!(
        "Write JSON for the Food tab of an app called Strevo. Give only the JSON, in one block. Put in only what should change: whatever you leave out stays as it is.

- foods: id (letters, numbers and dashes), name, unit (what one is, such as \"100 g\", \"1 slice\" or \"1\"), kcal. Optional: step (how the amount goes up, such as 0.5), protein, fat, carb and fibre in grams, tags, aka (other names), had (true or false). The numbers are for one unit.
- Tags Strevo uses: egg, lean, fried, usual. Egg and lean together mean egg white.
- meals: id, name, slot (breakfast, lunch, snack, dinner or night), place (any, college or home, where college means away from home), items with food (the id of a food) and qty (how many units). An id that starts with usual- marks the meal that is always had there.
- logs: date (YYYY-MM-DD, never later than today), slot, items. An item is a known food and a qty, or a name with its own unit, qty, kcal and the rest. It replaces that one meal of that day.
- targets: college and home, each with kcal, least, protein, proteinTop, fat, fibre for a day. kcal and least are never under {}.
- rules: eggWhitesPerMeal, yolksPerDay. homeUntil: a date. note: one line.
- To change something, give its id and only the new fields. To take a food, a meal or a log out, add \"remove\": true.
- All numbers are estimates. Say so if you are unsure, and ask before you guess an amount.

An example, with made up data:
{EXAMPLE}
",
        LEAST_KCAL_TARGET
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::food::{plan_update, read_food_file};

    #[test]
    fn the_example_can_be_used_as_it_is() {
        let d = Day::try_from("2030-09-03".to_string()).unwrap();
        let f = read_food_file(EXAMPLE).unwrap();
        let u = plan_update(&f, &Pantry::default(), d).unwrap();
        assert_eq!(u.changes.len(), 3);
        assert!(!food_format().contains('\u{2014}'));
    }
}
