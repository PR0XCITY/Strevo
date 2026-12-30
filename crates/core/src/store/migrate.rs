use crate::{Error, Result};
use rusqlite::{params, Connection, OptionalExtension};
use std::path::{Path, PathBuf};

pub const MIGRATIONS: &[&str] = &[
    include_str!("001.sql"),
    include_str!("002.sql"),
    include_str!("003.sql"),
    include_str!("004.sql"),
    include_str!("005.sql"),
    include_str!("006.sql"),
    include_str!("007.sql"),
    include_str!("008.sql"),
];

pub fn read_version(c: &Connection) -> Result<usize> {
    let q = "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'meta'";
    if !c.prepare(q)?.exists([])? {
        return Ok(0);
    }
    let v: Option<String> = c
        .query_row(
            "SELECT value FROM meta WHERE key = 'schema'",
            [],
            first_text,
        )
        .optional()?;
    v.unwrap_or_default().parse().or(Err(Error::Newer))
}

fn first_text(r: &rusqlite::Row) -> rusqlite::Result<String> {
    r.get(0)
}

pub fn migrate(c: &mut Connection, p: Option<&Path>, l: &[&str]) -> Result<()> {
    let v = read_version(c)?;
    if v > l.len() {
        return Err(Error::Newer);
    }
    if v == l.len() {
        return Ok(());
    }
    if let (Some(p), true) = (p, v > 0) {
        back_up(c, &backup_path(p, v))?;
    }
    let t = c.transaction()?;
    for s in &l[v..] {
        t.execute_batch(s)?;
    }
    t.execute(
        "INSERT INTO meta (key, value) VALUES ('schema', ?1)
         ON CONFLICT (key) DO UPDATE SET value = excluded.value",
        params![l.len().to_string()],
    )?;
    t.commit()?;
    Ok(())
}

pub fn backup_path(p: &Path, v: usize) -> PathBuf {
    p.with_extension(format!("before-{}.db", v + 1))
}

fn back_up(c: &Connection, p: &Path) -> Result<()> {
    let n = p.with_extension("part");
    if n.exists() {
        std::fs::remove_file(&n)?;
    }
    c.execute("VACUUM INTO ?1", params![n.to_string_lossy()])?;
    std::fs::rename(&n, p)?;
    Ok(())
}
