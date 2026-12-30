#[cfg(target_os = "android")]
pub mod guest;
#[cfg(desktop)]
pub mod host;

use crate::state::{Desk, Problem, Reply};
use crate::vault::drop_key;
use serde::Serialize;
use std::sync::{Mutex, MutexGuard, PoisonError};
use strevo_core::store::{wall_millis, Batch, Change, Peer, Seen, Store};
use strevo_core::sync::{status_line, Book, Hello, Outcome, Side, StoreBook, SyncError};
use strevo_core::{Error, Moment};
use tauri::{AppHandle, Emitter, Manager};

#[cfg(desktop)]
const SIDE: Side = Side::Pc;
#[cfg(not(desktop))]
const SIDE: Side = Side::Phone;

const LINKED: &str = "linked";
pub const SYNCED: &str = "synced";
const MOST_NAME: usize = 60;

#[derive(Default)]
pub struct Link {
    state: Mutex<LinkState>,
}

#[derive(Default)]
pub struct LinkState {
    pub problem: Option<String>,
    #[cfg(desktop)]
    pub host: host::HostState,
    #[cfg(target_os = "android")]
    pub guest: guest::GuestState,
}

impl Link {
    pub fn lock(&self) -> MutexGuard<'_, LinkState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[derive(Serialize)]
pub struct DeviceView {
    device: String,
    name: String,
    line: String,
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkView {
    line: String,
    devices: Vec<DeviceView>,
    problem: Option<String>,
    offer: Option<OfferView>,
    guest: Option<GuestView>,
    code: Option<String>,
}

#[derive(Serialize)]
pub struct OfferView {
    size: usize,
    cells: Vec<bool>,
    seconds: u64,
}

#[derive(Clone, Serialize)]
pub struct GuestView {
    name: String,
    code: String,
}

pub fn describe(a: &AppHandle) -> Reply<LinkView> {
    let k = a.state::<Desk>();
    let mut o = k.open()?;
    let s = o.store()?;
    let l = a.state::<Link>();
    let g = l.lock();
    let p = g.problem.as_deref();
    let mut devices = Vec::new();
    for x in k.check(s.peers())? {
        let line = k.check(status_line(s, SIDE, &x.seen, x.synced.is_some(), p))?;
        devices.push(DeviceView {
            device: x.device,
            name: x.name,
            line,
        });
    }
    let mut v = LinkView {
        line: match devices.first() {
            Some(d) => d.line.clone(),
            None => "Only on this phone".into(),
        },
        devices,
        problem: g.problem.clone(),
        ..Default::default()
    };
    #[cfg(desktop)]
    host::describe(&g, &mut v);
    #[cfg(target_os = "android")]
    guest::describe(&g, &mut v);
    Ok(v)
}

pub fn announce(a: &AppHandle) {
    let _ = a.emit(LINKED, ());
}

pub fn set_problem(a: &AppHandle, e: Option<&SyncError>) {
    if let Some(e) = e {
        a.state::<Desk>().note(&format!("{e:?}"));
    }
    a.state::<Link>().lock().problem = e.map(ToString::to_string);
    announce(a);
}

pub fn into_problem(a: &AppHandle, e: SyncError) -> Problem {
    a.state::<Desk>().note(&format!("{e:?}"));
    Problem(e.to_string())
}

pub fn key_name(device: &str) -> String {
    format!("sync-{device}")
}

pub fn short_name(s: &str) -> String {
    let n: String = s.trim().chars().take(MOST_NAME).collect();
    if n.is_empty() {
        "Strevo".into()
    } else {
        n
    }
}

pub fn finish_round(a: &AppHandle, device: &str, address: Option<String>, o: &Outcome) {
    let k = a.state::<Desk>();
    if let Ok(mut g) = k.open() {
        if let Ok(s) = g.store() {
            let _ = k.check(remember_round(s, device, address, o));
        }
    }
    set_problem(a, None);
    if o.received > 0 {
        k.tell(crate::jobs::Job::Look);
        let _ = a.emit(SYNCED, ());
    }
}

fn remember_round(
    s: &mut Store,
    device: &str,
    address: Option<String>,
    o: &Outcome,
) -> strevo_core::Result<()> {
    let Some(mut p) = s.peer(device)? else {
        return Ok(());
    };
    p.seen = o.theirs.clone();
    p.synced = Some(Moment::now());
    p.address = address.or(p.address);
    s.save_peer(&p)
}

pub fn add_peer(a: &AppHandle, h: &Hello, address: Option<String>) -> Reply<()> {
    let k = a.state::<Desk>();
    let mut g = k.open()?;
    k.check(g.store()?.save_peer(&Peer {
        device: h.device.clone(),
        name: h.name.clone(),
        key_ref: key_name(&h.device),
        seen: Seen::new(),
        address,
        synced: None,
    }))
}

pub fn forget_peer(a: &AppHandle, device: &str) -> Reply<()> {
    let k = a.state::<Desk>();
    let known = k.check(k.open()?.store()?.peer(device))?;
    let Some(p) = known else {
        return Ok(());
    };
    drop_key(a, &p.key_ref)?;
    k.check(k.open()?.store()?.remove_peer(device))?;
    a.state::<Link>().lock().problem = None;
    announce(a);
    Ok(())
}

pub struct DeskBook<'a> {
    pub desk: &'a Desk,
    pub name: String,
    pub peer: Option<String>,
}

impl DeskBook<'_> {
    fn with<T>(
        &self,
        f: impl FnOnce(&mut StoreBook) -> strevo_core::Result<T>,
    ) -> strevo_core::Result<T> {
        let mut o = self.desk.open().map_err(into_error)?;
        let store = o.store().map_err(into_error)?;
        if let Some(d) = &self.peer {
            if store.peer(d)?.is_none() {
                return Err(Error::Invalid("That device was removed.".into()));
            }
        }
        f(&mut StoreBook {
            store,
            name: &self.name,
        })
    }
}

fn into_error(p: Problem) -> Error {
    Error::Invalid(p.0)
}

impl Book for DeskBook<'_> {
    fn hello(&mut self) -> strevo_core::Result<Hello> {
        self.with(|b| b.hello())
    }

    fn changes_after(&mut self, seen: &Seen, n: usize) -> strevo_core::Result<Batch> {
        self.with(|b| b.changes_after(seen, n))
    }

    fn apply(&mut self, l: &[Change]) -> strevo_core::Result<usize> {
        let dir = self.desk.backups();
        self.with(|b| {
            if !l.is_empty() && !b.store.has_joined()? {
                b.store.back_up(&dir, crate::state::today(), true)?;
            }
            b.store.apply_changes(l, wall_millis())
        })
    }

    fn seen(&mut self) -> strevo_core::Result<Seen> {
        self.with(|b| b.seen())
    }

    fn join(&mut self) -> strevo_core::Result<()> {
        self.with(|b| b.join())
    }
}

#[tauri::command(async)]
pub fn read_link(a: AppHandle) -> Reply<LinkView> {
    #[cfg(desktop)]
    host::keep_listening(&a);
    describe(&a)
}

#[tauri::command(async)]
pub fn remove_device(a: AppHandle, device: String) -> Reply<LinkView> {
    forget_peer(&a, &device)?;
    #[cfg(desktop)]
    host::refresh(&a)?;
    describe(&a)
}
