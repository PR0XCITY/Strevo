use crate::food::FoodDesk;
use crate::jobs::Job;
use crate::log::LogFile;
use serde::{Serialize, Serializer};
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::sync::{Mutex, MutexGuard, PoisonError};
use strevo_core::full::{build_full_view, FullView};
use strevo_core::glance::{build_glance, Glance};
use strevo_core::store::{erase_data, Export, Store};
use strevo_core::{Day, Moment};

pub type Reply<T> = Result<T, Problem>;

#[derive(Debug)]
pub struct Problem(pub String);

impl Serialize for Problem {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.0)
    }
}

pub enum Staged {
    Profile(Vec<u8>),
    Pack(Vec<u8>),
    Export(Box<Export>),
}

pub struct Desk {
    pub data: PathBuf,
    log: LogFile,
    store: Mutex<Option<Store>>,
    pub staged: Mutex<Option<Staged>>,
    pub food: Mutex<FoodDesk>,
    backed_up: Mutex<Option<Day>>,
    line: Sender<Job>,
}

pub struct Open<'a>(MutexGuard<'a, Option<Store>>);

impl Open<'_> {
    pub fn store(&mut self) -> Reply<&mut Store> {
        match self.0.as_mut() {
            Some(s) => Ok(s),
            None => Err(Problem("Strevo could not open your data.".into())),
        }
    }
}

impl Desk {
    pub fn new(data: PathBuf, log: PathBuf, line: Sender<Job>) -> Desk {
        Desk {
            data,
            log: LogFile::new(log),
            store: Mutex::new(None),
            staged: Mutex::new(None),
            food: Mutex::default(),
            backed_up: Mutex::new(None),
            line,
        }
    }

    pub fn open(&self) -> Reply<Open<'_>> {
        let mut g = self.store.lock().unwrap_or_else(PoisonError::into_inner);
        if g.is_none() {
            *g = Some(self.check(Store::open(&self.data.join("strevo.db")))?);
        }
        Ok(Open(g))
    }

    pub fn check<T>(&self, r: strevo_core::Result<T>) -> Reply<T> {
        match r {
            Ok(x) => Ok(x),
            Err(e) => {
                self.log.write(&e.trace());
                Err(Problem(e.to_string()))
            }
        }
    }

    pub fn view(&self, s: &Store, d: Option<Day>) -> Reply<FullView> {
        self.back_up_once(s);
        self.tell(Job::Look);
        self.check(build_full_view(s, today(), d, Moment::now()))
    }

    pub fn glance(&self, s: &Store, d: Day, now: Moment) -> Reply<Glance> {
        self.back_up_once(s);
        self.check(build_glance(s, d, now))
    }

    pub fn tell(&self, j: Job) {
        let _ = self.line.send(j);
    }

    pub fn note(&self, s: &str) {
        self.log.write(s);
    }

    pub fn backups(&self) -> PathBuf {
        self.data.join("backups")
    }

    pub fn erase(&self) -> Reply<()> {
        let mut g = self.store.lock().unwrap_or_else(PoisonError::into_inner);
        *g = None;
        self.check(erase_data(&self.data, &self.backups()))?;
        self.log.clear();
        *self.staged.lock().unwrap_or_else(PoisonError::into_inner) = None;
        *self.food.lock().unwrap_or_else(PoisonError::into_inner) = FoodDesk::default();
        *self
            .backed_up
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = None;
        Ok(())
    }

    pub fn recent_notes(&self) -> String {
        self.log.read_end()
    }

    fn back_up_once(&self, s: &Store) {
        let mut b = self
            .backed_up
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if *b != Some(today())
            && self
                .check(s.back_up(&self.backups(), today(), false))
                .is_ok()
        {
            *b = Some(today());
        }
    }
}

#[cfg(debug_assertions)]
pub fn today() -> Day {
    match std::env::var("STREVO_TODAY") {
        Ok(s) => Day::try_from(s).unwrap_or(strevo_core::today()),
        Err(_) => strevo_core::today(),
    }
}

#[cfg(not(debug_assertions))]
pub fn today() -> Day {
    strevo_core::today()
}

pub fn own_folder() -> Option<PathBuf> {
    if !cfg!(debug_assertions) {
        return None;
    }
    Some(std::env::var_os("STREVO_DATA")?.into())
}

pub fn data_folder(usual: PathBuf) -> PathBuf {
    match own_folder() {
        Some(d) => d,
        None if cfg!(debug_assertions) => usual.join("dev"),
        None => usual,
    }
}

pub fn log_folder(usual: PathBuf) -> PathBuf {
    match own_folder() {
        Some(d) => d.join("logs"),
        None if cfg!(debug_assertions) => usual.join("dev"),
        None => usual,
    }
}

#[cfg(desktop)]
pub fn write_whole(p: &Path, s: &str) -> std::io::Result<()> {
    let n = p.with_extension("part");
    std::fs::write(&n, s)?;
    std::fs::rename(n, p)
}
