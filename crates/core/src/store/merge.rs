use super::clock::{is_ahead, parse_stamp, read_meta, see_stamp, write_meta};
use super::export::{parse_row, STAMPS};
use super::rows::*;
use super::{key_filter, read_cells, to_cell, upsert, Cell, Fields, Store};
use crate::food::{Food, FoodLog, Meal};
use crate::planner::{Cancel, CustomTask, Log, TaskChange, TaskSkip};
use crate::{Error, Result};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub type Seen = BTreeMap<String, String>;

const JOINED: &str = "joined";
const MAX_REPLACED: usize = 32;
const YIELDING: [&str; 6] = [
    "profile_doc",
    "habit_state",
    "setting",
    "wish_pick",
    "food",
    "meal",
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Change {
    pub hlc: String,
    pub device: String,
    pub table: String,
    pub row: String,
    pub json: String,
    pub replaced: Option<String>,
}

#[derive(Debug, Default, PartialEq)]
pub struct Batch {
    pub changes: Vec<Change>,
    pub more: bool,
}

struct Version {
    hlc: String,
    fields: Fields,
    replaced: Option<String>,
}

macro_rules! with_table {
    ($n:expr, $f:ident($($a:expr),*)) => {
        match $n {
            ProfileDoc::TABLE => $f::<ProfileDoc>($($a),*),
            DayOverride::TABLE => $f::<DayOverride>($($a),*),
            Cancel::TABLE => $f::<Cancel>($($a),*),
            PaperOverride::TABLE => $f::<PaperOverride>($($a),*),
            CustomTask::TABLE => $f::<CustomTask>($($a),*),
            TaskSkip::TABLE => $f::<TaskSkip>($($a),*),
            TaskChange::TABLE => $f::<TaskChange>($($a),*),
            HabitRow::TABLE => $f::<HabitRow>($($a),*),
            DeadlineRow::TABLE => $f::<DeadlineRow>($($a),*),
            Log::TABLE => $f::<Log>($($a),*),
            FocusSession::TABLE => $f::<FocusSession>($($a),*),
            WorkoutPlan::TABLE => $f::<WorkoutPlan>($($a),*),
            WorkoutLog::TABLE => $f::<WorkoutLog>($($a),*),
            Weight::TABLE => $f::<Weight>($($a),*),
            Exercise::TABLE => $f::<Exercise>($($a),*),
            GymSet::TABLE => $f::<GymSet>($($a),*),
            Food::TABLE => $f::<Food>($($a),*),
            Meal::TABLE => $f::<Meal>($($a),*),
            FoodLog::TABLE => $f::<FoodLog>($($a),*),
            RewardRow::TABLE => $f::<RewardRow>($($a),*),
            Wish::TABLE => $f::<Wish>($($a),*),
            WishPick::TABLE => $f::<WishPick>($($a),*),
            RewardClaim::TABLE => $f::<RewardClaim>($($a),*),
            GoalRow::TABLE => $f::<GoalRow>($($a),*),
            Idea::TABLE => $f::<Idea>($($a),*),
            Find::TABLE => $f::<Find>($($a),*),
            Proposal::TABLE => $f::<Proposal>($($a),*),
            Review::TABLE => $f::<Review>($($a),*),
            Setting::TABLE => $f::<Setting>($($a),*),
            _ => Err(damaged()),
        }
    };
}

fn has_seen(l: &Seen, device: &str, hlc: &str) -> bool {
    match l.get(device) {
        Some(s) => s.as_str() >= hlc,
        None => false,
    }
}

fn damaged() -> Error {
    Error::Invalid("The other device sent something Strevo cannot read.".into())
}

fn is_poured(table: &str) -> bool {
    table == Log::TABLE || table == WorkoutLog::TABLE || table == FoodLog::TABLE
}

pub(super) fn replaced_by_next(
    c: &Connection,
    table: &str,
    row: &str,
    old: Option<String>,
) -> Result<Option<String>> {
    if !is_poured(table) {
        return Ok(old);
    }
    let l = read_versions(c, table, row)?;
    let mut h = Vec::new();
    for v in open_heads(&l) {
        h.push(v.hlc.as_str());
    }
    Ok(if h.is_empty() { old } else { Some(h.join(" ")) })
}

fn read_versions(c: &Connection, table: &str, row: &str) -> Result<Vec<Version>> {
    let mut s = c.prepare_cached(
        "SELECT hlc, json, replaced FROM change
         WHERE table_name = ?1 AND row_id = ?2 ORDER BY hlc",
    )?;
    let mut l = s.query(params![table, row])?;
    let mut r = Vec::new();
    while let Some(x) = l.next()? {
        r.push(Version {
            hlc: x.get(0)?,
            fields: serde_json::from_str(&x.get::<_, String>(1)?)?,
            replaced: x.get(2)?,
        });
    }
    Ok(r)
}

fn open_heads(l: &[Version]) -> Vec<&Version> {
    let mut covered = BTreeSet::new();
    for v in l {
        for s in stamps_in(&v.replaced) {
            if s < v.hlc.as_str() {
                covered.insert(s);
            }
        }
    }
    let mut r = Vec::new();
    for v in l {
        if !covered.contains(v.hlc.as_str()) {
            r.push(v);
        }
    }
    r
}

fn stamps_in(v: &Option<String>) -> std::str::Split<'_, char> {
    v.as_deref().unwrap_or_default().split(' ')
}

fn poured_value(v: &Version) -> f64 {
    if v.fields.get("deleted") != Some(&Value::from(0)) {
        return 0.0;
    }
    match v.fields.get("value") {
        Some(x) => x.as_f64().unwrap_or(0.0),
        None => f64::from(u8::from(v.fields.contains_key("items"))),
    }
}

fn most_poured(l: &[Version]) -> Option<&Version> {
    let mut b: Option<&Version> = None;
    for v in open_heads(l) {
        match b {
            Some(x) if poured_value(v) < poured_value(x) => {}
            _ => b = Some(v),
        }
    }
    b
}

fn claimed_at(v: &Version) -> &str {
    match v.fields.get("claimed_at") {
        Some(Value::String(s)) => s,
        _ => "",
    }
}

fn first_claimed(l: &[Version]) -> Option<&Version> {
    let mut b: Option<&Version> = None;
    for v in l {
        match b {
            Some(x) if claimed_at(v) > claimed_at(x) => {}
            _ => b = Some(v),
        }
    }
    b
}

fn pick_winner<'a>(table: &str, l: &'a [Version]) -> Option<&'a Version> {
    if is_poured(table) {
        most_poured(l)
    } else if table == RewardClaim::TABLE {
        first_claimed(l)
    } else {
        l.last()
    }
}

fn read_change<R: Record>(x: &Change) -> Result<Fields> {
    let f: Fields = serde_json::from_str(&x.json).or(Err(damaged()))?;
    let is_dead = match f.get("deleted").and_then(Value::as_u64) {
        Some(0) => false,
        Some(1) => true,
        _ => return Err(damaged()),
    };
    let r: R = parse_row(&f, !is_dead)?;
    let Value::Object(mut n) = serde_json::to_value(&r)? else {
        return Err(damaged());
    };
    for k in f.keys() {
        if !n.contains_key(k) && !STAMPS.contains(&k.as_str()) {
            return Err(damaged());
        }
    }
    let mut k = Vec::new();
    for s in R::KEYS {
        k.push(n[*s].clone());
    }
    let row = Value::Array(k).to_string();
    if !r.is_shared() || row != x.row {
        return Err(damaged());
    }
    n.insert("updated".into(), x.hlc.clone().into());
    n.insert("device".into(), x.device.clone().into());
    n.insert("deleted".into(), u8::from(is_dead).into());
    Ok(n)
}

fn check_stamps(x: &Change, now: u64) -> Result<()> {
    let s = parse_stamp(&x.hlc).ok_or_else(damaged)?;
    if s.device != x.device {
        return Err(damaged());
    }
    for (n, r) in stamps_in(&x.replaced).enumerate() {
        let is_missing = x.replaced.is_none();
        if n >= MAX_REPLACED || (!is_missing && parse_stamp(r).is_none()) {
            return Err(damaged());
        }
    }
    if is_ahead(&s, now) {
        return Err(Error::Ahead);
    }
    Ok(())
}

pub(super) fn settle_row<R: Record>(c: &Connection, row: &str) -> Result<()> {
    let l = read_versions(c, R::TABLE, row)?;
    if let Some(v) = pick_winner(R::TABLE, &l) {
        upsert(c, R::TABLE, R::KEYS, &v.fields)?;
        return Ok(());
    }
    let k: Vec<Value> = serde_json::from_str(row)?;
    let mut p = Vec::new();
    for x in &k {
        p.push(to_cell(x));
    }
    let q = format!("DELETE FROM \"{}\" WHERE {}", R::TABLE, key_filter(R::KEYS));
    c.execute(&q, rusqlite::params_from_iter(p))?;
    Ok(())
}

fn is_known(c: &Connection, hlc: &str) -> Result<bool> {
    let mut s = c.prepare_cached("SELECT 1 FROM change WHERE hlc = ?1")?;
    Ok(s.exists(params![hlc])?)
}

fn forget_own(c: &Connection, device: &str, table: &str, row: &str) -> Result<()> {
    c.execute(
        "DELETE FROM change WHERE table_name = ?1 AND row_id = ?2 AND device = ?3",
        params![table, row, device],
    )?;
    Ok(())
}

fn forget_twins(
    c: &Connection,
    device: &str,
    table: &str,
    alike: &str,
    keys: &[&str],
) -> Result<()> {
    let q = format!(
        "SELECT a.id AS id FROM \"{table}\" a JOIN \"{table}\" b ON {alike}
         WHERE a.device = ?1 AND b.device <> ?1 AND a.deleted = 0 AND b.deleted = 0"
    );
    for f in read_cells(c, &q, &[Cell::Text(device.into())])? {
        let k = Value::Array(vec![f["id"].clone()]).to_string();
        forget_own(c, device, table, &k)?;
        let q = format!("DELETE FROM \"{table}\" WHERE {}", key_filter(keys));
        c.execute(&q, [f["id"].as_str().unwrap_or_default()])?;
    }
    Ok(())
}

impl Store {
    pub fn seen(&self) -> Result<Seen> {
        let mut s = self
            .c
            .prepare_cached("SELECT device, max(hlc) FROM change GROUP BY device")?;
        let mut l = s.query([])?;
        let mut r = Seen::new();
        while let Some(x) = l.next()? {
            r.insert(x.get(0)?, x.get(1)?);
        }
        Ok(r)
    }

    pub fn changes_after(&self, seen: &Seen, most_bytes: usize) -> Result<Batch> {
        let mut s = self.c.prepare_cached(
            "SELECT hlc, device, table_name, row_id, json, replaced FROM change ORDER BY hlc",
        )?;
        let mut l = s.query([])?;
        let mut r = Batch::default();
        let mut n = 0;
        while let Some(x) = l.next()? {
            let (hlc, device): (String, String) = (x.get(0)?, x.get(1)?);
            if has_seen(seen, &device, &hlc) {
                continue;
            }
            let c = Change {
                hlc,
                device,
                table: x.get(2)?,
                row: x.get(3)?,
                json: x.get(4)?,
                replaced: x.get(5)?,
            };
            n += c.json.len() + c.row.len();
            if n > most_bytes && !r.changes.is_empty() {
                r.more = true;
                break;
            }
            r.changes.push(c);
        }
        Ok(r)
    }

    pub fn apply_changes(&mut self, l: &[Change], now: u64) -> Result<usize> {
        let gives_way = !self.has_joined()?;
        let t = self.c.transaction()?;
        let mut rows = BTreeSet::new();
        let mut n = 0;
        for x in l {
            check_stamps(x, now)?;
            let f = with_table!(x.table.as_str(), read_change(x))?;
            if is_known(&t, &x.hlc)? {
                continue;
            }
            if gives_way && YIELDING.contains(&x.table.as_str()) {
                forget_own(&t, &self.device, &x.table, &x.row)?;
            }
            t.execute(
                "INSERT INTO change (hlc, device, table_name, row_id, json, replaced)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    x.hlc,
                    x.device,
                    x.table,
                    x.row,
                    Value::Object(f).to_string(),
                    x.replaced
                ],
            )?;
            see_stamp(&t, &x.hlc)?;
            rows.insert((x.table.as_str(), x.row.as_str()));
            n += 1;
        }
        for (table, row) in rows {
            with_table!(table, settle_row(&t, row))?;
        }
        t.commit()?;
        Ok(n)
    }

    pub fn has_joined(&self) -> Result<bool> {
        Ok(read_meta(&self.c, JOINED)?.is_some())
    }

    pub fn join(&mut self) -> Result<()> {
        if self.has_joined()? {
            return Ok(());
        }
        let t = self.c.transaction()?;
        let same = "a.tier = b.tier AND a.name = b.name AND a.place = b.place";
        forget_twins(&t, &self.device, Wish::TABLE, same, Wish::KEYS)?;
        forget_twins(&t, &self.device, Idea::TABLE, "a.name = b.name", Idea::KEYS)?;
        write_meta(&t, JOINED, "yes")?;
        t.commit()?;
        Ok(())
    }

    pub fn waiting_logs(&self, seen: &Seen) -> Result<usize> {
        let mut s = self
            .c
            .prepare_cached(
            "SELECT device, hlc, row_id FROM change WHERE table_name IN ('log', 'weight', 'gym_set', 'food_log')",
        )?;
        let mut l = s.query([])?;
        let mut r = BTreeSet::new();
        while let Some(x) = l.next()? {
            let (d, h): (String, String) = (x.get(0)?, x.get(1)?);
            if !has_seen(seen, &d, &h) {
                r.insert(x.get::<_, String>(2)?);
            }
        }
        Ok(r.len())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Peer {
    pub device: String,
    pub name: String,
    pub key_ref: String,
    pub seen: Seen,
    pub address: Option<String>,
    pub synced: Option<crate::Moment>,
}

impl Store {
    pub fn peers(&self) -> Result<Vec<Peer>> {
        let q = "SELECT * FROM peer ORDER BY device_id";
        let mut r = Vec::new();
        for f in read_cells(&self.c, q, &[])? {
            let seen = match text_in(&f, "last_seen_hlc") {
                Some(s) => serde_json::from_str(&s)?,
                None => Seen::new(),
            };
            r.push(Peer {
                device: text_in(&f, "device_id").unwrap_or_default(),
                name: text_in(&f, "name").unwrap_or_default(),
                key_ref: text_in(&f, "key_ref").unwrap_or_default(),
                seen,
                address: text_in(&f, "address"),
                synced: text_in(&f, "synced").and_then(moment_from),
            });
        }
        Ok(r)
    }

    pub fn peer(&self, device: &str) -> Result<Option<Peer>> {
        for p in self.peers()? {
            if p.device == device {
                return Ok(Some(p));
            }
        }
        Ok(None)
    }

    pub fn save_peer(&mut self, p: &Peer) -> Result<()> {
        self.c.execute(
            "INSERT OR REPLACE INTO peer (device_id, name, key_ref, last_seen_hlc, address, synced)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                p.device,
                p.name,
                p.key_ref,
                serde_json::to_string(&p.seen)?,
                p.address,
                p.synced.map(String::from)
            ],
        )?;
        Ok(())
    }

    pub fn remove_peer(&mut self, device: &str) -> Result<()> {
        self.c
            .execute("DELETE FROM peer WHERE device_id = ?1", params![device])?;
        Ok(())
    }

    pub fn schema(&self) -> Result<u32> {
        Ok(read_meta(&self.c, "schema")?
            .and_then(number_from)
            .unwrap_or(0))
    }
}

fn number_from(s: String) -> Option<u32> {
    s.parse().ok()
}

fn moment_from(s: String) -> Option<crate::Moment> {
    crate::Moment::try_from(s).ok()
}

fn text_in(f: &Fields, k: &str) -> Option<String> {
    Some(f.get(k)?.as_str()?.into())
}
