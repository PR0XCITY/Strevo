use crate::{Error, Result};
use rusqlite::{params, Connection, OptionalExtension};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

const MOST_AHEAD_MILLIS: u64 = 10 * 60_000;

pub fn new_id() -> String {
    Uuid::now_v7().to_string()
}

pub fn read_meta(c: &Connection, k: &str) -> Result<Option<String>> {
    let q = "SELECT value FROM meta WHERE key = ?1";
    Ok(c.query_row(q, params![k], first_text).optional()?)
}

fn first_text(r: &rusqlite::Row) -> rusqlite::Result<String> {
    r.get(0)
}

pub fn write_meta(c: &Connection, k: &str, v: &str) -> Result<()> {
    c.execute(
        "INSERT INTO meta (key, value) VALUES (?1, ?2)
         ON CONFLICT (key) DO UPDATE SET value = excluded.value",
        params![k, v],
    )?;
    Ok(())
}

pub fn ensure_device(c: &Connection) -> Result<String> {
    if let Some(d) = read_meta(c, "device")? {
        return Ok(d);
    }
    let d = new_id();
    write_meta(c, "device", &d)?;
    Ok(d)
}

pub fn wall_millis() -> u64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(t) => t.as_millis() as u64,
        Err(_) => 0,
    }
}

pub fn next_stamp(c: &Connection, device: &str) -> Result<String> {
    let l = read_meta(c, "clock")?.unwrap_or_else(first_stamp);
    let (m, n) = split_stamp(&l)?;
    let w = wall_millis();
    let (m, n) = if w > m { (w, 0) } else { (m, n + 1) };
    let s = format!("{m:015}-{n:06}");
    write_meta(c, "clock", &s)?;
    Ok(format!("{s}-{device}"))
}

fn first_stamp() -> String {
    "0-0".into()
}

fn split_stamp(s: &str) -> Result<(u64, u32)> {
    if let Some((m, n)) = s.split_once('-') {
        if let (Ok(m), Ok(n)) = (m.parse(), n.parse()) {
            return Ok((m, n));
        }
    }
    Err(Error::Invalid("The saved clock could not be read.".into()))
}

pub struct Stamp<'a> {
    millis: u64,
    count: u32,
    pub device: &'a str,
}

pub fn parse_stamp(s: &str) -> Option<Stamp<'_>> {
    let (m, n, d) = (s.get(..15)?, s.get(16..22)?, s.get(23..)?);
    let is_plain = s.as_bytes()[15] == b'-' && s.as_bytes()[22] == b'-';
    if !is_plain || !is_digits(m) || !is_digits(n) || Uuid::try_parse(d).is_err() {
        return None;
    }
    Some(Stamp {
        millis: m.parse().ok()?,
        count: n.parse().ok()?,
        device: d,
    })
}

fn is_digits(s: &str) -> bool {
    for b in s.bytes() {
        if !b.is_ascii_digit() {
            return false;
        }
    }
    true
}

pub fn is_ahead(s: &Stamp, now: u64) -> bool {
    s.millis > now + MOST_AHEAD_MILLIS
}

pub fn see_stamp(c: &Connection, s: &str) -> Result<()> {
    let Some(x) = parse_stamp(s) else {
        return Ok(());
    };
    let l = read_meta(c, "clock")?.unwrap_or_else(first_stamp);
    if (x.millis, x.count) > split_stamp(&l)? {
        write_meta(c, "clock", &format!("{:015}-{:06}", x.millis, x.count))?;
    }
    Ok(())
}
