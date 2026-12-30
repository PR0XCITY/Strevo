use crate::store::{Find, FindState};
use crate::{Day, Error, Result};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs::{DirEntry, File};
use std::io::Read;
use std::path::Path;
use std::time::SystemTime;

pub const IDEA: &str = "idea";
pub const KINDS: [&str; 5] = ["internship", "job", "mail", "event", "other"];
pub const MOST_TITLE: usize = 120;
pub const MOST_DETAIL: usize = 400;
pub const MOST_LINK: usize = 500;
pub const MOST_SOURCE: usize = 60;
pub const LEAST_HOURS: f64 = 0.5;
pub const MOST_HOURS: f64 = 20.0;
pub const MOST_FILE_BYTES: u64 = 16 * 1024;
pub const MOST_FILES_PER_PASS: usize = 50;
const MOST_LISTED: usize = 5000;
const DAYS_AHEAD: i64 = 366;
const SCHEMA: u32 = 1;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FindFile {
    schema: u32,
    kind: String,
    title: String,
    #[serde(default)]
    detail: String,
    link: Option<String>,
    due: Option<Day>,
    hours: Option<f64>,
    source: String,
}

#[derive(Debug, PartialEq)]
pub enum Reading {
    Good(Find),
    Past,
    Bad,
}

pub fn read_find(b: &[u8], today: Day) -> Reading {
    if b.len() as u64 > MOST_FILE_BYTES {
        return Reading::Bad;
    }
    let Ok(f) = serde_json::from_slice::<FindFile>(b) else {
        return Reading::Bad;
    };
    if f.schema != SCHEMA {
        return Reading::Bad;
    }
    let r = new_find(Found {
        kind: f.kind,
        title: f.title,
        detail: f.detail,
        link: f.link,
        due: f.due,
        hours: f.hours,
        source: f.source,
    });
    match r {
        Ok(x) if x.kind == IDEA => Reading::Bad,
        Ok(x) => match x.due {
            Some(d) if d < today => Reading::Past,
            Some(d) if check_due(d, today).is_err() => Reading::Bad,
            _ => Reading::Good(x),
        },
        Err(_) => Reading::Bad,
    }
}

pub struct Found {
    pub kind: String,
    pub title: String,
    pub detail: String,
    pub link: Option<String>,
    pub due: Option<Day>,
    pub hours: Option<f64>,
    pub source: String,
}

pub fn new_find(f: Found) -> Result<Find> {
    let title = f.title.trim().to_string();
    let r = Find {
        id: hash_text(f.link.as_deref().unwrap_or(&title)),
        kind: f.kind,
        title,
        detail: f.detail.trim().into(),
        source: f.source.trim().into(),
        link: f.link,
        due: f.due,
        hours: f.hours,
        state: FindState::New,
    };
    check_find(&r)?;
    Ok(r)
}

fn hash_text(s: &str) -> String {
    let mut r = String::new();
    for b in Sha256::digest(s.trim().to_lowercase()) {
        r.push_str(&format!("{b:02x}"));
    }
    r
}

pub fn check_due(d: Day, today: Day) -> Result<()> {
    if d < today || d.days_since(today) > DAYS_AHEAD {
        return Err(refuse("The due date must be from today to one year ahead."));
    }
    Ok(())
}

pub fn check_find(f: &Find) -> Result<()> {
    if f.id.len() != 64 || !f.id.bytes().all(is_hex) {
        return Err(refuse("That find has a wrong id."));
    }
    if f.kind != IDEA && !KINDS.contains(&f.kind.as_str()) {
        return Err(refuse(
            "The kind must be internship, job, mail, event or other.",
        ));
    }
    check_line(&f.title, 1, MOST_TITLE, "title")?;
    check_line(&f.source, 1, MOST_SOURCE, "source")?;
    check_text(&f.detail, MOST_DETAIL)?;
    if let Some(l) = &f.link {
        if !is_plain_link(l) {
            return Err(refuse("The link must be a plain https address."));
        }
    }
    if let Some(h) = f.hours {
        if !(LEAST_HOURS..=MOST_HOURS).contains(&h) {
            return Err(refuse("The hours must be from 0.5 to 20."));
        }
    }
    Ok(())
}

fn refuse(s: &str) -> Error {
    Error::Invalid(s.into())
}

pub(crate) fn check_line(s: &str, least: usize, most: usize, what: &str) -> Result<()> {
    let n = s.chars().count();
    if n < least || n > most || s.contains(is_hidden) || s.contains('\n') {
        return Err(refuse(&format!(
            "The {what} must be one line of up to {most} characters."
        )));
    }
    Ok(())
}

fn check_text(s: &str, most: usize) -> Result<()> {
    if s.chars().count() > most || s.contains(is_hidden) {
        return Err(refuse(&format!(
            "The detail must be plain text of up to {most} characters."
        )));
    }
    Ok(())
}

fn is_hidden(c: char) -> bool {
    (c.is_control() && c != '\n')
        || matches!(c, '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}')
}

fn is_hex(b: u8) -> bool {
    b.is_ascii_hexdigit()
}

pub fn is_plain_link(s: &str) -> bool {
    let Some(r) = s.strip_prefix("https://") else {
        return false;
    };
    if s.len() > MOST_LINK || !s.bytes().all(is_link_byte) {
        return false;
    }
    let h = r.split(['/', '?', '#']).next().unwrap_or_default();
    let h = match h.split_once(':') {
        Some((h, p)) if p.parse::<u16>().is_ok() => h,
        Some(_) => return false,
        None => h,
    };
    h.contains('.') && !h.starts_with(['.', '-']) && h.bytes().all(is_host_byte)
}

fn is_link_byte(b: u8) -> bool {
    b.is_ascii_graphic()
        && !matches!(
            b,
            b'"' | b'\'' | b'<' | b'>' | b'\\' | b'^' | b'`' | b'{' | b'|' | b'}'
        )
}

fn is_host_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'.' || b == b'-'
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Look {
    size: u64,
    changed: Option<SystemTime>,
}

#[derive(Debug)]
struct Known {
    look: Look,
    is_read: bool,
    is_bad: bool,
}

#[derive(Debug, Default)]
pub struct Watch {
    files: BTreeMap<String, Known>,
}

impl Watch {
    pub fn skipped(&self) -> usize {
        self.files.values().filter(is_bad_file).count()
    }

    pub fn read_folder(&mut self, p: &Path, today: Day) -> std::io::Result<Vec<Find>> {
        let mut l = BTreeMap::new();
        for e in std::fs::read_dir(p)?.take(MOST_LISTED) {
            let e = e?;
            if let Some((n, k)) = look_at(&e) {
                l.insert(n, k);
            }
        }
        let mut old = std::mem::take(&mut self.files);
        let mut r = Vec::new();
        let mut left = MOST_FILES_PER_PASS;
        for (n, k) in l {
            let mut x = match old.remove(&n) {
                Some(x) if x.look == k => x,
                _ => {
                    let x = Known {
                        look: k,
                        is_read: false,
                        is_bad: false,
                    };
                    self.files.insert(n, x);
                    continue;
                }
            };
            if !x.is_read && left > 0 {
                left -= 1;
                match read_file(&p.join(&n), k.size, today) {
                    Ok(Reading::Good(f)) => r.push(f),
                    Ok(Reading::Past) => {}
                    Ok(Reading::Bad) => x.is_bad = true,
                    Err(_) => {
                        self.files.insert(n, x);
                        continue;
                    }
                }
                x.is_read = true;
            }
            self.files.insert(n, x);
        }
        Ok(r)
    }
}

fn is_bad_file(k: &&Known) -> bool {
    k.is_bad
}

fn look_at(e: &DirEntry) -> Option<(String, Look)> {
    let n = e.file_name().into_string().ok()?;
    if !n.starts_with("strevo-") || !n.ends_with(".json") {
        return None;
    }
    let m = std::fs::symlink_metadata(e.path()).ok()?;
    if !m.is_file() {
        return None;
    }
    let k = Look {
        size: m.len(),
        changed: m.modified().ok(),
    };
    Some((n, k))
}

fn read_file(p: &Path, size: u64, today: Day) -> std::io::Result<Reading> {
    if size > MOST_FILE_BYTES {
        return Ok(Reading::Bad);
    }
    let mut b = Vec::new();
    File::open(p)?
        .take(MOST_FILE_BYTES + 1)
        .read_to_end(&mut b)?;
    Ok(read_find(&b, today))
}
