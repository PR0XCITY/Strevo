use super::actions::AT_HOME;
use super::rows::*;
use super::{find_row, new_id, read_rows, write, Cell, Record, Store};
use crate::claude::check_food_proposal;
use crate::food::{
    check_target, common_foods, meal_with, note_food, note_log, note_meal, plan_update,
    read_food_file, setting, ChangeKind, ChangeLine, Food, FoodItem, FoodLog, Meal, MealItem,
    Pantry, Put, Row, Slot, Spot, Target, Targets, Update, ESTIMATE, FOOD_LOG, FOOD_MEALS, FOOD_ON,
    HOME_UNTIL, MOST_FOODS, MOST_MEALS, NOTE, RULES, TARGETS,
};
use crate::{Day, Error, Result};
use rusqlite::Connection;
use serde::Deserialize;
use serde_json::json;
use std::collections::BTreeMap;

const LOOK_BACK_DAYS: i64 = 60;
const NO: &str = "no";

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PickDraft {
    pub key: String,
    pub qty: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FoodDraft {
    pub id: Option<String>,
    pub name: String,
    pub unit: String,
    pub step: f64,
    pub kcal: f64,
    pub protein: f64,
    pub fat: f64,
    pub carb: f64,
    pub fibre: f64,
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MealDraft {
    pub name: String,
    pub slot: Slot,
    #[serde(default = "anywhere")]
    pub place: Spot,
    pub items: Vec<MealItem>,
}

fn anywhere() -> Spot {
    Spot::Any
}

fn same_meal<'a>(p: &'a Pantry, name: &str, s: Slot) -> Option<&'a Meal> {
    for x in &p.meals {
        if x.slot == s && name_words(&x.name) == name_words(name) {
            return Some(x);
        }
    }
    None
}

fn invalid<T>(s: &str) -> Result<T> {
    Err(Error::Invalid(s.into()))
}

fn name_words(s: &str) -> String {
    let mut l = Vec::new();
    for w in s.split_whitespace() {
        l.push(w.to_lowercase());
    }
    l.join(" ")
}

fn id_from(name: &str) -> String {
    let mut l = Vec::new();
    for w in name.split(is_gap) {
        if !w.is_empty() {
            l.push(w.to_lowercase());
        }
    }
    l.join("-").chars().take(60).collect()
}

fn is_gap(c: char) -> bool {
    !c.is_alphanumeric()
}

fn before(c: &Connection, p: &Put) -> Result<Put> {
    let old = match &p.row {
        Row::Food(x) => find_row::<Food>(c, &[&x.id])?.map(Row::Food),
        Row::Meal(x) => find_row::<Meal>(c, &[&x.id])?.map(Row::Meal),
        Row::Log(x) => find_row::<FoodLog>(c, &[&x.date.to_string(), x.slot.word()])?.map(Row::Log),
        Row::Setting(x) => find_row::<Setting>(c, &[&x.key])?.map(Row::Setting),
    };
    Ok(match old {
        Some(row) => Put {
            row,
            is_gone: false,
        },
        None => Put {
            row: p.row.clone(),
            is_gone: true,
        },
    })
}

fn put_rows(c: &Connection, device: &str, l: &[Put]) -> Result<Vec<Put>> {
    let mut back = Vec::new();
    for p in l {
        back.push(before(c, p)?);
        match &p.row {
            Row::Food(x) => write(c, device, x, p.is_gone)?,
            Row::Meal(x) => write(c, device, x, p.is_gone)?,
            Row::Log(x) => write(c, device, x, p.is_gone)?,
            Row::Setting(x) => write(c, device, x, p.is_gone)?,
        }
    }
    back.reverse();
    Ok(back)
}

impl Store {
    pub fn is_food_on(&self) -> Result<bool> {
        if self.find::<Setting>(&[FOOD_ON])?.is_some() {
            return self.flag(FOOD_ON);
        }
        Ok(match self.profile()? {
            Some(p) => super::has_habits(&p),
            None => false,
        })
    }

    pub fn pantry(&self, from: Option<Day>) -> Result<Pantry> {
        let mut foods = BTreeMap::new();
        for f in self.all::<Food>()? {
            foods.insert(f.id.clone(), f);
        }
        let mut meals: Vec<Meal> = self.all()?;
        meals.sort_by_cached_key(meal_id);
        let q = "SELECT * FROM food_log WHERE deleted = 0 AND date >= ?1 ORDER BY date, slot";
        let from = match from {
            Some(d) => d.to_string(),
            None => String::new(),
        };
        let mut logs: Vec<FoodLog> = read_rows(&self.c, q, &[Cell::Text(from)])?;
        logs.sort_by_key(log_key);
        Ok(Pantry {
            foods,
            meals,
            logs,
            targets: self.food_setting(TARGETS)?.unwrap_or_default(),
            rules: self.food_setting(RULES)?.unwrap_or_default(),
            home_until: match self.food_text(HOME_UNTIL)? {
                s if s.is_empty() => None,
                s => Day::try_from(s).ok(),
            },
            note: self.food_text(NOTE)?,
            is_at_home: self.flag(AT_HOME)?,
        })
    }

    pub fn pantry_at(&self, d: Day) -> Result<Pantry> {
        self.pantry(Some(d.plus(-LOOK_BACK_DAYS)))
    }

    fn food_text(&self, k: &str) -> Result<String> {
        Ok(match self.find::<Setting>(&[k])? {
            Some(s) => s.value,
            None => String::new(),
        })
    }

    fn food_setting<T: serde::de::DeserializeOwned>(&self, k: &str) -> Result<Option<T>> {
        let s = self.food_text(k)?;
        if s.is_empty() {
            return Ok(None);
        }
        Ok(Some(serde_json::from_str(&s)?))
    }

    pub fn put_food(&mut self, l: &[Put]) -> Result<Vec<Put>> {
        let t = self.c.transaction()?;
        let back = put_rows(&t, &self.device, l)?;
        t.commit()?;
        Ok(back)
    }

    pub fn set_food(&mut self, on: bool) -> Result<Vec<Put>> {
        let mut l = vec![Put {
            row: setting(FOOD_ON, if on { "yes" } else { NO }.into()),
            is_gone: false,
        }];
        if on && !self.has_foods_ever()? {
            for f in common_foods() {
                l.push(Put {
                    row: Row::Food(f),
                    is_gone: false,
                });
            }
        }
        self.put_food(&l)
    }

    fn has_foods_ever(&self) -> Result<bool> {
        let q = format!("SELECT 1 FROM {}", Food::TABLE);
        Ok(self.c.prepare(&q)?.exists([])?)
    }

    pub fn plan_food(&self, text: &str, today: Day) -> Result<Update> {
        let mut u = plan_update(&read_food_file(text)?, &self.pantry(None)?, today)?;
        if !self.is_food_on()? {
            u.changes.push(ChangeLine {
                group: "Food",
                name: "The Food tab".into(),
                kind: ChangeKind::New,
                detail: "It switches on".into(),
                parts: Vec::new(),
            });
            u.puts.push(Put {
                row: setting(FOOD_ON, "yes".into()),
                is_gone: false,
            });
        }
        Ok(u)
    }

    fn picked_items(&self, p: &Pantry, d: Day, s: Slot, l: &[PickDraft]) -> Result<Vec<FoodItem>> {
        let mut r = Vec::new();
        for x in l {
            let mut hit = None;
            if let Some(o) = p.log(d, s) {
                for i in &o.items {
                    if i.key() == x.key {
                        hit = Some(FoodItem {
                            qty: x.qty,
                            ..i.clone()
                        });
                    }
                }
            }
            if let (None, Some(f)) = (&hit, p.foods.get(&x.key)) {
                hit = Some(FoodItem::of(f, x.qty));
            }
            match hit {
                Some(i) => r.push(i),
                None => return invalid("One of those foods is gone. Pick it again."),
            }
        }
        Ok(r)
    }

    pub fn weigh_meal(&self, d: Day, s: Slot, l: &[PickDraft]) -> Result<crate::food::MealVerdict> {
        let p = self.pantry_at(d)?;
        let items = self.picked_items(&p, d, s, l)?;
        Ok(crate::food::judge_meal(&p, d, s, &items))
    }

    pub fn save_food_log(
        &mut self,
        today: Day,
        d: Day,
        s: Slot,
        l: &[PickDraft],
    ) -> Result<Vec<Put>> {
        if d > today {
            return invalid("That day has not started yet.");
        }
        let p = self.pantry_at(d)?;
        let old = p.log(d, s);
        let mut u = Update::default();
        if l.is_empty() {
            let Some(o) = old else {
                return invalid("Pick what you ate first.");
            };
            u.puts.push(Put {
                row: Row::Log(o.clone()),
                is_gone: true,
            });
        } else {
            let n = FoodLog {
                date: d,
                slot: s,
                items: self.picked_items(&p, d, s, l)?,
            };
            note_log(old, &n, &mut u);
        }
        self.put_food(&u.puts)
    }

    pub fn save_meal(&mut self, name: &str, s: Slot, l: &[PickDraft]) -> Result<Vec<Put>> {
        let p = self.pantry(Some(crate::today()))?;
        let mut items = Vec::new();
        for x in l {
            if !p.foods.contains_key(&x.key) {
                return invalid("One of these is not in your foods. Add it as a new food first.");
            }
            items.push(MealItem {
                food: x.key.clone(),
                qty: x.qty,
            });
        }
        let name = name.trim();
        let old = same_meal(&p, name, s);
        let m = Meal {
            id: self.meal_id(old, name)?,
            name: name.into(),
            slot: s,
            place: match old {
                Some(x) => x.place,
                None => Spot::Any,
            },
            items,
        };
        if old.is_none() && p.meals.len() >= MOST_MEALS {
            return invalid("That is a long list of meals. Remove one first.");
        }
        let mut u = Update::default();
        note_meal(old, &m, &p.foods, &p.foods, &mut u);
        self.put_food(&u.puts)
    }

    fn meal_id(&self, old: Option<&Meal>, name: &str) -> Result<String> {
        match old {
            Some(x) => Ok(x.id.clone()),
            None => self.free_id::<Meal>(name),
        }
    }

    pub fn propose_meals(&mut self, l: &[MealDraft], today: Day) -> Result<Vec<String>> {
        let p = self.pantry(Some(today))?;
        let mut meals = Vec::new();
        for x in l {
            let name = x.name.trim();
            meals.push(json!({
                "id": self.meal_id(same_meal(&p, name, x.slot), name)?,
                "name": name,
                "slot": x.slot,
                "place": x.place,
                "items": x.items,
            }));
        }
        self.propose_food(FOOD_MEALS, &json!({ "meals": meals }).to_string(), today)
    }

    fn free_id<R: Record>(&self, name: &str) -> Result<String> {
        let id = id_from(name);
        if id.is_empty() || self.find::<R>(&[&id])?.is_some() {
            return Ok(new_id());
        }
        Ok(id)
    }

    pub fn save_food(&mut self, x: &FoodDraft) -> Result<Vec<Put>> {
        let p = self.pantry(Some(crate::today()))?;
        let name = x.name.trim();
        for f in p.foods.values() {
            if Some(&f.id) != x.id.as_ref() && name_words(&f.name) == name_words(name) {
                return invalid("That one is already in your foods.");
            }
        }
        let old = match &x.id {
            Some(id) => match p.foods.get(id) {
                Some(f) => Some(f),
                None => return invalid("That food is gone."),
            },
            None => None,
        };
        if old.is_none() && p.foods.len() >= MOST_FOODS {
            return invalid("That is a long list of foods. Remove one first.");
        }
        let mut n = Food {
            id: match &x.id {
                Some(id) => id.clone(),
                None => self.free_id::<Food>(name)?,
            },
            name: name.into(),
            aka: Vec::new(),
            unit: x.unit.trim().into(),
            step: x.step,
            kcal: x.kcal,
            protein: x.protein,
            fat: x.fat,
            carb: x.carb,
            fibre: x.fibre,
            tags: x.tags.clone(),
            had: true,
        };
        if let Some(o) = old {
            n.aka = o.aka.clone();
            n.had = o.had;
            if n != *o {
                n.tags.retain(is_not_estimate);
            }
        }
        let mut u = Update::default();
        note_food(old, &n, &mut u);
        self.put_food(&u.puts)
    }

    pub fn remove_food(&mut self, id: &str) -> Result<Vec<Put>> {
        let Some(f) = self.find::<Food>(&[id])? else {
            return invalid("That food is gone.");
        };
        if let Some(n) = meal_with(self.all::<Meal>()?.iter(), id) {
            return Err(Error::Invalid(format!(
                "The meal \"{n}\" uses it. Remove that meal first."
            )));
        }
        self.put_food(&[Put {
            row: Row::Food(f),
            is_gone: true,
        }])
    }

    pub fn remove_meal(&mut self, id: &str) -> Result<Vec<Put>> {
        let Some(m) = self.find::<Meal>(&[id])? else {
            return invalid("That meal is gone.");
        };
        self.put_food(&[Put {
            row: Row::Meal(m),
            is_gone: true,
        }])
    }

    pub fn save_target(&mut self, p: Spot, t: &Target) -> Result<Vec<Put>> {
        check_target(t)?;
        let mut l: Targets = self.food_setting(TARGETS)?.unwrap_or_default();
        if p == Spot::Home {
            l.home = Some(t.clone());
        } else {
            l.college = Some(t.clone());
        }
        self.put_food(&[Put {
            row: setting(TARGETS, serde_json::to_string(&l)?),
            is_gone: false,
        }])
    }

    pub fn set_food_place(&mut self, is_home: bool) -> Result<Vec<Put>> {
        let mut l = vec![Put {
            row: setting(AT_HOME, if is_home { "yes" } else { NO }.into()),
            is_gone: false,
        }];
        if !is_home && !self.food_text(HOME_UNTIL)?.is_empty() {
            l.push(Put {
                row: setting(HOME_UNTIL, String::new()),
                is_gone: false,
            });
        }
        self.put_food(&l)
    }

    pub fn propose_food(&mut self, kind: &str, json: &str, today: Day) -> Result<Vec<String>> {
        if !self.is_food_on()? {
            return invalid("Food is switched off in Strevo.");
        }
        check_food_proposal(kind, json)?;
        let u = self.plan_food(json, today)?;
        if u.changes.is_empty() {
            return invalid("That is already how it is in Strevo.");
        }
        self.check_room()?;
        self.save(&Proposal {
            id: new_id(),
            kind: kind.into(),
            json: json.into(),
            state: ProposalState::Open,
        })?;
        let mut r = Vec::new();
        for c in u.changes {
            r.push(c.name);
        }
        Ok(r)
    }

    pub fn food_proposals(&self) -> Result<Vec<Proposal>> {
        let mut r = Vec::new();
        for p in self.open_proposals()? {
            if p.kind == FOOD_LOG || p.kind == FOOD_MEALS {
                r.push(p);
            }
        }
        Ok(r)
    }

    pub fn answer_food(&mut self, id: &str, accept: bool, today: Day) -> Result<Vec<Put>> {
        let mut hit = None;
        for p in self.food_proposals()? {
            if p.id == id {
                hit = Some(p);
            }
        }
        let Some(mut p) = hit else {
            return invalid("That suggestion is gone.");
        };
        if !accept {
            p.state = ProposalState::Rejected;
            self.save(&p)?;
            return Ok(Vec::new());
        }
        let u = self.plan_food(&p.json, today)?;
        p.state = ProposalState::Accepted;
        let t = self.c.transaction()?;
        let back = put_rows(&t, &self.device, &u.puts)?;
        write(&t, &self.device, &p, false)?;
        t.commit()?;
        Ok(back)
    }
}

fn is_not_estimate(s: &String) -> bool {
    s != ESTIMATE
}

fn meal_id(m: &Meal) -> String {
    m.id.clone()
}

fn log_key(l: &FoodLog) -> (Day, Slot) {
    (l.date, l.slot)
}
