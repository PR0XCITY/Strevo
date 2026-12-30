use super::rows::*;
use super::{new_id, read_cells, write, Record, Store};
use crate::{Day, Error, Result};
use rusqlite::Connection;
use serde::Deserialize;
use serde_json::Value;

const MOST_LISTED: usize = 60;
const MOST_DAY_SETS: usize = 40;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetDraft {
    pub id: Option<String>,
    pub date: Day,
    pub exercise: String,
    pub kg: f64,
    pub reps: u32,
}

pub(super) struct Ever {
    row: Exercise,
    is_listed: bool,
}

fn invalid<T>(s: &str) -> Result<T> {
    Err(Error::Invalid(s.into()))
}

fn name_key(s: &str) -> String {
    let mut l = Vec::new();
    for w in s.split_whitespace() {
        l.push(w.to_lowercase());
    }
    l.join(" ")
}

pub(crate) fn is_same_exercise(a: &str, b: &str) -> bool {
    name_key(a) == name_key(b)
}

fn position_of(x: &Exercise) -> u32 {
    x.position
}

fn next_place(l: &[Ever]) -> u32 {
    let mut n = 0;
    for x in l {
        if x.is_listed {
            n = n.max(x.row.position + 1);
        }
    }
    n
}

fn is_listed(l: &[Ever], name: &str) -> bool {
    for x in l {
        if x.is_listed && is_same_exercise(&x.row.name, name) {
            return true;
        }
    }
    false
}

fn listed_row(l: &[Ever], name: &str) -> Exercise {
    let k = name_key(name);
    let mut id = k.clone();
    for x in l {
        if x.row.id == k {
            id = new_id();
        }
    }
    for x in l {
        if !x.is_listed && is_same_exercise(&x.row.name, name) {
            id = x.row.id.clone();
        }
    }
    Exercise {
        id,
        name: name.trim().into(),
        position: next_place(l),
    }
}

pub(super) fn add_planned(
    c: &Connection,
    device: &str,
    mut l: Vec<Ever>,
    week: &[WorkoutPlan],
) -> Result<()> {
    for p in week {
        for x in &p.exercises {
            if is_listed(&l, &x.name) {
                continue;
            }
            let row = listed_row(&l, &x.name);
            write(c, device, &row, false)?;
            l.push(Ever {
                row,
                is_listed: true,
            });
        }
    }
    Ok(())
}

impl Store {
    pub fn save_weight(&mut self, today: Day, date: Day, kg: f64) -> Result<()> {
        if date > today {
            return invalid("That day has not started yet.");
        }
        self.save(&Weight { date, kg })
    }

    pub fn delete_weight(&mut self, date: Day) -> Result<()> {
        match self.find::<Weight>(&[&date.to_string()])? {
            Some(w) => self.remove(&w),
            None => invalid("There is no weight on that day."),
        }
    }

    pub fn exercises(&self) -> Result<Vec<Exercise>> {
        let mut l: Vec<Exercise> = self.all()?;
        l.sort_by_key(position_of);
        Ok(l)
    }

    pub(super) fn exercises_ever(&self) -> Result<Vec<Ever>> {
        let q = format!("SELECT * FROM {} ORDER BY updated", Exercise::TABLE);
        let mut r = Vec::new();
        for f in read_cells(&self.c, &q, &[])? {
            let is_listed = f.get("deleted") == Some(&Value::from(0));
            r.push(Ever {
                row: serde_json::from_value(Value::Object(f))?,
                is_listed,
            });
        }
        Ok(r)
    }

    pub fn all_exercises(&self) -> Result<Vec<Exercise>> {
        let mut r = Vec::new();
        for x in self.exercises_ever()? {
            r.push(x.row);
        }
        Ok(r)
    }

    fn listed_exercise(&self, id: &str) -> Result<Exercise> {
        match self.find::<Exercise>(&[id])? {
            Some(x) => Ok(x),
            None => invalid("That exercise is not on your list."),
        }
    }

    pub fn add_exercise(&mut self, name: &str) -> Result<()> {
        let l = self.exercises_ever()?;
        if is_listed(&l, name) {
            return invalid("That one is already on your list.");
        }
        if self.exercises()?.len() >= MOST_LISTED {
            return invalid("That is a long list. Remove one first.");
        }
        self.save(&listed_row(&l, name))
    }

    pub fn rename_exercise(&mut self, id: &str, name: &str) -> Result<()> {
        let mut x = self.listed_exercise(id)?;
        for o in self.exercises()? {
            if o.id != id && is_same_exercise(&o.name, name) {
                return invalid("That one is already on your list.");
            }
        }
        x.name = name.trim().into();
        self.save(&x)
    }

    pub fn move_exercise(&mut self, id: &str, up: bool) -> Result<()> {
        self.listed_exercise(id)?;
        let mut l = self.exercises()?;
        let mut k = 0;
        for (n, x) in l.iter().enumerate() {
            if x.id == id {
                k = n;
            }
        }
        let n = if up { k.saturating_sub(1) } else { k + 1 };
        if n < l.len() {
            l.swap(k, n);
        }
        for (n, x) in l.iter_mut().enumerate() {
            x.position = n as u32;
        }
        self.save_all(&l)
    }

    pub fn remove_exercise(&mut self, id: &str) -> Result<()> {
        let x = self.listed_exercise(id)?;
        self.remove(&x)
    }

    fn check_open(&self) -> Result<()> {
        if self.are_weights_locked()? {
            return invalid("Weights are locked until your doctor clears you.");
        }
        Ok(())
    }

    fn open_set(&self, id: &str) -> Result<GymSet> {
        self.check_open()?;
        match self.find::<GymSet>(&[id])? {
            Some(x) => Ok(x),
            None => invalid("That set is gone."),
        }
    }

    pub fn save_set(&mut self, today: Day, x: &SetDraft) -> Result<()> {
        if let Some(id) = &x.id {
            let mut r = self.open_set(id)?;
            r.kg = x.kg;
            r.reps = x.reps;
            return self.save(&r);
        }
        self.check_open()?;
        if x.date > today {
            return invalid("That day has not started yet.");
        }
        let e = self.listed_exercise(&x.exercise)?;
        let (mut n, mut position) = (0, 0);
        for s in self.all::<GymSet>()? {
            if s.date == x.date && s.exercise_id == e.id {
                n += 1;
                position = position.max(s.position.saturating_add(1));
            }
        }
        if n >= MOST_DAY_SETS {
            return invalid("That is enough sets for one day.");
        }
        self.save(&GymSet {
            id: new_id(),
            date: x.date,
            exercise_id: e.id,
            position,
            kg: x.kg,
            reps: x.reps,
        })
    }

    pub fn delete_set(&mut self, id: &str) -> Result<()> {
        let x = self.open_set(id)?;
        self.remove(&x)
    }
}
