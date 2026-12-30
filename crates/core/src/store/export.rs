use super::rows::*;
use super::wishes::move_rewards;
use super::{key_filter, read_cells, to_cell, write, Cell, Fields, Store};
use crate::food::{Food, FoodLog, Meal};
use crate::planner::{Cancel, CustomTask, Log, TaskChange, TaskSkip};
use crate::{Day, Error, Result};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub const MAX_EXPORT_BYTES: usize = 20_000_000;
const FORMAT: &str = "strevo-export";
const VERSION: u32 = 4;
pub(super) const STAMPS: [&str; 3] = ["updated", "device", "deleted"];

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Export {
    format: String,
    version: u32,
    pub made: Day,
    tables: BTreeMap<String, Vec<Fields>>,
}

impl Export {
    pub fn log_count(&self) -> usize {
        match self.tables.get(Log::TABLE) {
            Some(l) => l.len(),
            None => 0,
        }
    }
}

macro_rules! for_each_table {
    ($f:ident($($a:expr),*)) => {
        $f::<ProfileDoc>($($a),*)?;
        $f::<DayOverride>($($a),*)?;
        $f::<Cancel>($($a),*)?;
        $f::<PaperOverride>($($a),*)?;
        $f::<CustomTask>($($a),*)?;
        $f::<TaskSkip>($($a),*)?;
        $f::<TaskChange>($($a),*)?;
        $f::<HabitRow>($($a),*)?;
        $f::<DeadlineRow>($($a),*)?;
        $f::<Log>($($a),*)?;
        $f::<FocusSession>($($a),*)?;
        $f::<WorkoutPlan>($($a),*)?;
        $f::<WorkoutLog>($($a),*)?;
        $f::<Weight>($($a),*)?;
        $f::<Exercise>($($a),*)?;
        $f::<GymSet>($($a),*)?;
        $f::<Food>($($a),*)?;
        $f::<Meal>($($a),*)?;
        $f::<FoodLog>($($a),*)?;
        $f::<RewardRow>($($a),*)?;
        $f::<Wish>($($a),*)?;
        $f::<WishPick>($($a),*)?;
        $f::<RewardClaim>($($a),*)?;
        $f::<GoalRow>($($a),*)?;
        $f::<Idea>($($a),*)?;
        $f::<Find>($($a),*)?;
        $f::<Proposal>($($a),*)?;
        $f::<Review>($($a),*)?;
        $f::<Setting>($($a),*)?;
    };
}

fn not_an_export() -> Error {
    Error::Invalid("This is not a Strevo file.".into())
}

pub fn read_export(b: &[u8]) -> Result<Export> {
    if b.len() > MAX_EXPORT_BYTES {
        return Err(Error::Invalid("The file is larger than 20 MB.".into()));
    }
    let e: Export = serde_json::from_slice(b).or(Err(not_an_export()))?;
    if e.format != FORMAT {
        return Err(not_an_export());
    }
    if e.version > VERSION {
        return Err(Error::Newer);
    }
    for_each_table!(check_table(&e.tables));
    Ok(e)
}

fn check_table<R: Record>(m: &BTreeMap<String, Vec<Fields>>) -> Result<()> {
    for f in m.get(R::TABLE).into_iter().flatten() {
        parse_row::<R>(f, true)?;
    }
    Ok(())
}

pub(super) fn parse_row<R: Record>(f: &Fields, is_live: bool) -> Result<R> {
    let mut f = f.clone();
    for k in STAMPS {
        f.remove(k);
    }
    let Ok(r) = serde_json::from_value::<R>(Value::Object(f)) else {
        let m = format!("There is a damaged {} row.", R::TABLE);
        return Err(Error::Invalid(m));
    };
    if is_live {
        r.check()?;
    }
    Ok(r)
}

impl Store {
    pub fn export(&self, today: Day) -> Result<String> {
        let mut m = BTreeMap::new();
        for_each_table!(add_table(&self.c, &mut m));
        let e = Export {
            format: FORMAT.into(),
            version: VERSION,
            made: today,
            tables: m,
        };
        Ok(serde_json::to_string_pretty(&e)?)
    }

    pub fn restore(&mut self, e: &Export) -> Result<()> {
        let t = self.c.transaction()?;
        for_each_table!(restore_table(&t, &self.device, &e.tables));
        move_rewards(&t, &self.device)?;
        t.commit()?;
        Ok(())
    }
}

fn add_table<R: Record>(c: &Connection, m: &mut BTreeMap<String, Vec<Fields>>) -> Result<()> {
    let q = format!(
        "SELECT * FROM \"{}\" WHERE deleted = 0 ORDER BY updated",
        R::TABLE
    );
    let mut l = Vec::new();
    for f in read_cells(c, &q, &[])? {
        if f.get("local") != Some(&Value::from(1)) {
            l.push(f);
        }
    }
    m.insert(R::TABLE.into(), l);
    Ok(())
}

fn restore_table<R: Record>(
    c: &Connection,
    device: &str,
    m: &BTreeMap<String, Vec<Fields>>,
) -> Result<()> {
    let q = format!(
        "SELECT * FROM \"{}\" WHERE {}",
        R::TABLE,
        key_filter(R::KEYS)
    );
    for f in m.get(R::TABLE).into_iter().flatten() {
        let r = parse_row::<R>(f, true)?;
        if !r.is_shared() {
            continue;
        }
        let mut k: Vec<Cell> = Vec::new();
        for s in R::KEYS {
            k.push(to_cell(&f[*s]));
        }
        let old = read_cells(c, &q, &k)?.pop();
        if is_newer(f, old.as_ref()) {
            write(c, device, &r, false)?;
        }
    }
    Ok(())
}

fn is_newer(f: &Fields, old: Option<&Fields>) -> bool {
    let Some(o) = old else {
        return true;
    };
    match (f.get("updated"), o.get("updated")) {
        (Some(Value::String(a)), Some(Value::String(b))) => a > b,
        _ => false,
    }
}
