mod actions;
mod body;
mod changes;
mod claims;
mod clock;
mod deadlines;
mod export;
mod finds;
mod focus;
mod merge;
mod migrate;
mod nudges;
mod rows;
mod wishes;

pub use actions::{list_backups, AT_HOME, SETUP_DONE, WEIGHTS_OPEN};
pub(crate) use body::is_same_exercise;
pub use body::SetDraft;
pub use claims::{claim_period, find_claim};
pub use clock::{new_id, wall_millis};
pub use deadlines::DeadlineDraft;
pub use export::{read_export, Export, MAX_EXPORT_BYTES};
pub use finds::{Kept, CLAUDE};
pub use merge::{Batch, Change, Peer, Seen};
pub use nudges::{NUDGE_CHOICES, STARTUP};
pub use rows::*;
pub use wishes::{find_wish, has_places, live_wishes, named_reward, WishDraft};

use crate::planner::{Cancel, CustomTask, HabitState, Input, Log, Override, Setup};
use crate::profile::{read_profile, Habit, Profile};
use crate::{Day, Error, Result};
use clock::{ensure_device, next_stamp};
use rusqlite::types::{Value as Cell, ValueRef};
use rusqlite::{params_from_iter, Connection, OpenFlags, OptionalExtension, TransactionBehavior};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

const PROFILE_ID: &str = "profile";
const WEEK_SETTING: &str = "week";

type Fields = Map<String, Value>;

pub struct Store {
    c: Connection,
    device: String,
}

impl Store {
    pub fn open(p: &Path) -> Result<Store> {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        Store::prepare(Connection::open(p)?, Some(p))
    }

    pub fn open_in_memory() -> Result<Store> {
        Store::prepare(Connection::open_in_memory()?, None)
    }

    fn prepare(mut c: Connection, p: Option<&Path>) -> Result<Store> {
        c.busy_timeout(Duration::from_secs(5))?;
        c.set_transaction_behavior(TransactionBehavior::Immediate);
        c.pragma_update(None, "journal_mode", "WAL")?;
        c.pragma_update(None, "synchronous", "FULL")?;
        migrate::migrate(&mut c, p, migrate::MIGRATIONS)?;
        let device = ensure_device(&c)?;
        let t = c.transaction()?;
        wishes::move_rewards(&t, &device)?;
        t.commit()?;
        Ok(Store { c, device })
    }

    pub fn open_existing(p: &Path) -> Result<Store> {
        let mut c = Connection::open_with_flags(p, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        c.busy_timeout(Duration::from_secs(5))?;
        c.set_transaction_behavior(TransactionBehavior::Immediate);
        c.pragma_update(None, "synchronous", "FULL")?;
        if migrate::read_version(&c)? != migrate::MIGRATIONS.len() {
            return Err(Error::Invalid(
                "Open Strevo once, so it can update its data.".into(),
            ));
        }
        let Some(device) = clock::read_meta(&c, "device")? else {
            return Err(Error::Invalid("Open Strevo once first.".into()));
        };
        Ok(Store { c, device })
    }

    pub fn outside_changes(&self) -> Result<i64> {
        Ok(self
            .c
            .pragma_query_value(None, "data_version", first_number)?)
    }

    pub fn device(&self) -> &str {
        &self.device
    }

    pub fn save<R: Record>(&mut self, r: &R) -> Result<()> {
        let t = self.c.transaction()?;
        write(&t, &self.device, r, false)?;
        t.commit()?;
        Ok(())
    }

    pub(crate) fn save_all<R: Record>(&mut self, l: &[R]) -> Result<()> {
        let t = self.c.transaction()?;
        for r in l {
            write(&t, &self.device, r, false)?;
        }
        t.commit()?;
        Ok(())
    }

    pub fn remove<R: Record>(&mut self, r: &R) -> Result<()> {
        let t = self.c.transaction()?;
        write(&t, &self.device, r, true)?;
        t.commit()?;
        Ok(())
    }

    pub fn all<R: Record>(&self) -> Result<Vec<R>> {
        read_all(&self.c)
    }

    pub fn find<R: Record>(&self, k: &[&str]) -> Result<Option<R>> {
        let q = format!(
            "SELECT * FROM \"{}\" WHERE deleted = 0 AND {}",
            R::TABLE,
            key_filter(R::KEYS)
        );
        let mut p = Vec::new();
        for s in k {
            p.push(Cell::Text((*s).into()));
        }
        Ok(read_rows(&self.c, &q, &p)?.pop())
    }

    pub fn set_day(&mut self, d: Day, o: Option<Override>) -> Result<()> {
        let l: Vec<Cancel> = self.all()?;
        let t = self.c.transaction()?;
        for x in l {
            if x.date == d {
                write(&t, &self.device, &x, true)?;
            }
        }
        let r = DayOverride {
            date: d,
            runs_as: match o {
                Some(Override::Off) => Some(RunsAsDay::Off),
                Some(Override::RunsAs(w)) => Some(RunsAsDay::Weekday(w)),
                _ => None,
            },
            kind: match o {
                Some(Override::Kind(k)) => Some(k),
                _ => None,
            },
        };
        write(&t, &self.device, &r, o.is_none())?;
        t.commit()?;
        Ok(())
    }

    pub fn import_profile(
        &mut self,
        b: &[u8],
        parts: &BTreeMap<String, u32>,
        today: Day,
    ) -> Result<Profile> {
        let p = read_profile(b)?;
        let l: Vec<HabitRow> = self.all()?;
        let t = self.c.transaction()?;
        let r = ProfileDoc {
            id: PROFILE_ID.into(),
            json: serde_json::to_string(&p)?,
            imported_at: today,
        };
        write(&t, &self.device, &r, false)?;
        actions::seed_from_profile(&t, &self.device, &p, today)?;
        for h in &p.habits {
            let Habit::Series {
                id,
                groups,
                per_group,
                done_at_import,
                ..
            } = h
            else {
                continue;
            };
            let n = *parts.get(id).unwrap_or(done_at_import);
            let r = HabitRow {
                habit_id: id.clone(),
                done_count: n.min(groups * per_group),
                as_of: Some(today.plus(-1)),
                paused: is_paused(&l, id),
            };
            write(&t, &self.device, &r, false)?;
        }
        t.commit()?;
        Ok(p)
    }

    pub fn profile(&self) -> Result<Option<Profile>> {
        match self.find::<ProfileDoc>(&[PROFILE_ID])? {
            Some(r) => Ok(Some(serde_json::from_str(&r.json)?)),
            None => Ok(None),
        }
    }

    pub fn save_week_setup(&mut self, w: &crate::planner::WeekSetup) -> Result<()> {
        self.save(&Setting {
            key: WEEK_SETTING.into(),
            value: serde_json::to_string(w)?,
            local: false,
        })
    }

    fn setup(&self) -> Result<Setup> {
        if let Some(p) = self.profile()? {
            return Ok(Setup::Timetable(Box::new(p)));
        }
        match self.find::<Setting>(&[WEEK_SETTING])? {
            Some(r) => Ok(Setup::Week(serde_json::from_str(&r.value)?)),
            None => Ok(Setup::Week(Default::default())),
        }
    }

    pub fn planner_input(&self, today: Day) -> Result<Input> {
        let mut i = Input::new(today, self.setup()?);
        for r in self.all::<DayOverride>()? {
            let o = match (r.runs_as, r.kind) {
                (Some(RunsAsDay::Off), _) => Override::Off,
                (Some(RunsAsDay::Weekday(w)), _) => Override::RunsAs(w),
                (None, Some(k)) => Override::Kind(k),
                (None, None) => continue,
            };
            i.overrides.insert(r.date, o);
        }
        i.cancels = self.all()?;
        for r in self.all::<PaperOverride>()? {
            i.papers.insert(r.date, r.has_paper);
        }
        i.customs = self.all::<CustomTask>()?;
        for r in self.all::<HabitRow>()? {
            let h = HabitState {
                done_count: r.done_count,
                as_of: r.as_of,
                paused: r.paused,
            };
            i.habits.insert(r.habit_id, h);
        }
        for r in self.all::<WorkoutPlan>()? {
            i.workouts.insert(r.weekday, (r.name, r.detail));
        }
        for r in self.all::<DeadlineRow>()? {
            i.deadlines.push(r.into());
        }
        for r in self.all::<Log>()? {
            i.logs.entry(r.date).or_default().push(r);
        }
        i.skips = self.all()?;
        i.changes = self.all()?;
        Ok(i)
    }
}

fn is_paused(l: &[HabitRow], id: &str) -> bool {
    for h in l {
        if h.habit_id == id {
            return h.paused;
        }
    }
    false
}

fn key_filter(k: &[&str]) -> String {
    let mut l = Vec::new();
    for (n, s) in k.iter().enumerate() {
        l.push(format!("\"{s}\" = ?{}", n + 1));
    }
    l.join(" AND ")
}

fn write<R: Record>(c: &Connection, device: &str, r: &R, deleted: bool) -> Result<()> {
    if !deleted {
        r.check()?;
    }
    let Value::Object(mut f) = serde_json::to_value(r)? else {
        unreachable!("records are structs");
    };
    let mut k = Vec::new();
    let mut p = Vec::new();
    for s in R::KEYS {
        k.push(f[*s].clone());
        p.push(to_cell(&f[*s]));
    }
    let q = format!(
        "SELECT updated FROM \"{}\" WHERE {}",
        R::TABLE,
        key_filter(R::KEYS)
    );
    let old: Option<String> = c
        .query_row(&q, params_from_iter(&p), first_text)
        .optional()?;
    let h = next_stamp(c, device)?;
    f.insert("updated".into(), h.clone().into());
    f.insert("device".into(), device.into());
    f.insert("deleted".into(), u8::from(deleted).into());
    upsert(c, R::TABLE, R::KEYS, &f)?;
    if r.is_shared() {
        let row = Value::Array(k).to_string();
        let replaced = merge::replaced_by_next(c, R::TABLE, &row, old)?;
        c.execute(
            "INSERT INTO change (hlc, device, table_name, row_id, json, replaced)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                h,
                device,
                R::TABLE,
                row,
                Value::Object(f).to_string(),
                replaced
            ],
        )?;
        merge::settle_row::<R>(c, &row)?;
    }
    Ok(())
}

fn first_text(r: &rusqlite::Row) -> rusqlite::Result<String> {
    r.get(0)
}

fn first_number(r: &rusqlite::Row) -> rusqlite::Result<i64> {
    r.get(0)
}

fn upsert(c: &Connection, table: &str, keys: &[&str], f: &Fields) -> Result<()> {
    let mut n = Vec::new();
    let mut v = Vec::new();
    let mut u = Vec::new();
    let mut p = Vec::new();
    for (k, x) in f {
        n.push(format!("\"{k}\""));
        v.push(format!("?{}", n.len()));
        u.push(format!("\"{k}\" = excluded.\"{k}\""));
        p.push(to_cell(x));
    }
    let q = format!(
        "INSERT INTO \"{table}\" ({}) VALUES ({}) ON CONFLICT ({}) DO UPDATE SET {}",
        n.join(", "),
        v.join(", "),
        keys.join(", "),
        u.join(", ")
    );
    c.execute(&q, params_from_iter(p))?;
    Ok(())
}

fn to_cell(v: &Value) -> Cell {
    match v {
        Value::Null => Cell::Null,
        Value::Bool(b) => Cell::Integer(i64::from(*b)),
        Value::String(s) => Cell::Text(s.clone()),
        Value::Number(n) => match (n.as_i64(), n.as_f64()) {
            (Some(i), _) => Cell::Integer(i),
            (None, Some(f)) => Cell::Real(f),
            (None, None) => Cell::Null,
        },
        other => Cell::Text(other.to_string()),
    }
}

fn from_cell(v: ValueRef) -> Value {
    match v {
        ValueRef::Null => Value::Null,
        ValueRef::Integer(i) => i.into(),
        ValueRef::Real(f) => f.into(),
        ValueRef::Text(b) | ValueRef::Blob(b) => String::from_utf8_lossy(b).into(),
    }
}

fn read_rows<R: Record>(c: &Connection, q: &str, p: &[Cell]) -> Result<Vec<R>> {
    let mut r = Vec::new();
    for f in read_cells(c, q, p)? {
        r.push(serde_json::from_value(Value::Object(f))?);
    }
    Ok(r)
}

fn read_all<R: Record>(c: &Connection) -> Result<Vec<R>> {
    let q = format!(
        "SELECT * FROM \"{}\" WHERE deleted = 0 ORDER BY updated",
        R::TABLE
    );
    read_rows(c, &q, &[])
}

fn read_cells(c: &Connection, q: &str, p: &[Cell]) -> Result<Vec<Fields>> {
    let mut s = c.prepare(q)?;
    let mut n = Vec::new();
    for x in s.column_names() {
        n.push(x.to_string());
    }
    let mut l = s.query(params_from_iter(p))?;
    let mut r = Vec::new();
    while let Some(x) = l.next()? {
        let mut f = Fields::new();
        for (k, s) in n.iter().enumerate() {
            f.insert(s.clone(), from_cell(x.get_ref(k)?));
        }
        r.push(f);
    }
    Ok(r)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod merge_tests;
