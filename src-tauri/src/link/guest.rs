use super::*;
use crate::jobs::Job;
use crate::phone;
use crate::vault::{keep_key, read_key};
use base64::prelude::{Engine, BASE64_STANDARD};
use std::net::SocketAddr;
use std::sync::mpsc::Receiver;
use strevo_core::remind::{list_reminders, Reminder};
use strevo_core::sync::{
    broadcast_addresses, connect, find_pc, join_pc, read_qr, run_round, Key, Offer, Purpose, PORT,
};

const MOST_ROUNDS: usize = 20;

#[derive(Default)]
pub struct GuestState {
    code: Option<String>,
}

pub fn describe(g: &LinkState, v: &mut LinkView) {
    v.code = g.guest.code.clone();
}

fn book<'a>(a: &AppHandle, k: &'a Desk, peer: Option<String>) -> DeskBook<'a> {
    DeskBook {
        desk: k,
        name: short_name(&phone::device_name(a)),
        peer,
    }
}

pub fn work(a: &AppHandle, jobs: &Receiver<Job>) {
    let mut kept = None;
    while let Ok(j) = jobs.recv() {
        let mut wants_sync = matches!(j, Job::Sync);
        while let Ok(j) = jobs.try_recv() {
            wants_sync |= matches!(j, Job::Sync);
        }
        keep_reminders(a, &mut kept);
        if wants_sync || has_news(a) {
            sync(a);
        }
    }
}

fn keep_reminders(a: &AppHandle, kept: &mut Option<Vec<Reminder>>) {
    let k = a.state::<Desk>();
    let l = match k.open() {
        Ok(mut o) => match o.store() {
            Ok(s) => k.check(list_reminders(s, crate::state::today(), Moment::now())),
            Err(e) => Err(e),
        },
        Err(e) => Err(e),
    };
    let Ok(l) = l else {
        return;
    };
    if kept.as_ref() == Some(&l) {
        return;
    }
    match phone::set_reminders(a, &l) {
        Ok(()) => *kept = Some(l),
        Err(e) => k.note(&format!("{e:?}")),
    }
}

fn read_peers(a: &AppHandle) -> Vec<Peer> {
    let k = a.state::<Desk>();
    let Ok(mut o) = k.open() else {
        return Vec::new();
    };
    match o.store() {
        Ok(s) => k.check(s.peers()).unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

fn has_news(a: &AppHandle) -> bool {
    let k = a.state::<Desk>();
    let Ok(mut o) = k.open() else {
        return false;
    };
    let Ok(s) = o.store() else {
        return false;
    };
    for p in s.peers().unwrap_or_default() {
        match s.changes_after(&p.seen, 1) {
            Ok(b) if b.changes.is_empty() => {}
            _ => return true,
        }
    }
    false
}

fn sync(a: &AppHandle) {
    for p in read_peers(a) {
        let Ok(Some(k)) = read_key(a, &p.key_ref) else {
            set_problem(a, Some(&SyncError::Locked));
            continue;
        };
        for _ in 0..MOST_ROUNDS {
            match sync_with(a, &p, &k) {
                Ok(true) => {}
                Ok(false) => break,
                Err(e) => {
                    set_problem(a, Some(&e));
                    break;
                }
            }
        }
    }
}

fn reach(
    p: &Peer,
    k: &Key,
) -> Result<(SocketAddr, strevo_core::sync::Channel<std::net::TcpStream>), SyncError> {
    let last = p.address.as_deref().and_then(parse_address);
    if let Some(x) = last {
        match connect(x, k, Purpose::Sync) {
            Err(SyncError::Unreachable | SyncError::Io(_)) => {}
            r => return Ok((x, r?)),
        }
    }
    let x = find_pc(k, &broadcast_addresses(), PORT).ok_or(SyncError::Unreachable)?;
    Ok((x, connect(x, k, Purpose::Sync)?))
}

fn sync_with(a: &AppHandle, p: &Peer, k: &Key) -> Result<bool, SyncError> {
    let (x, mut c) = reach(p, k)?;
    let d = a.state::<Desk>();
    let o = run_round(&mut c, &mut book(a, &d, Some(p.device.clone())), &p.device)?;
    finish_round(a, &p.device, Some(x.to_string()), &o);
    Ok(o.more)
}

fn parse_address(s: &str) -> Option<SocketAddr> {
    let s = s.trim();
    if let Ok(x) = s.parse() {
        return Some(x);
    }
    Some(SocketAddr::new(s.parse().ok()?, PORT))
}

#[tauri::command(async)]
pub fn read_frame(width: usize, height: usize, grey: String) -> Option<String> {
    let b = BASE64_STANDARD.decode(grey).ok()?;
    read_qr(width, height, &b)
}

#[tauri::command(async)]
pub fn ask_network(a: AppHandle) -> Reply<bool> {
    match phone::ask_network(&a) {
        Ok(b) => Ok(b),
        Err(e) => {
            a.state::<Desk>().note(&format!("{e:?}"));
            Ok(false)
        }
    }
}

#[tauri::command(async)]
pub fn join_code(a: AppHandle, code: String) -> Reply<LinkView> {
    let r = pair(&a, &code);
    a.state::<Link>().lock().guest.code = None;
    if let Err(e) = r {
        announce(&a);
        return Err(into_problem(&a, e));
    }
    a.state::<Link>().lock().problem = None;
    a.state::<Desk>().tell(Job::Sync);
    super::describe(&a)
}

fn pair(a: &AppHandle, code: &str) -> Result<(), SyncError> {
    let o = Offer::from_text(code)?;
    let d = a.state::<Desk>();
    let own = book(a, &d, None).hello()?;
    let j = join_pc(&o, &own, |c| {
        a.state::<Link>().lock().guest.code = Some(c.into());
        announce(a);
    })?;
    let at = Some(j.address.to_string());
    for p in read_peers(a) {
        if p.device != j.pc.device {
            forget_peer(a, &p.device).map_err(into_error)?;
        }
    }
    keep_key(a, &key_name(&j.pc.device), &j.key).map_err(into_error)?;
    add_peer(a, &j.pc, at).map_err(into_error)?;
    Ok(())
}

#[tauri::command]
pub fn sync_now(k: tauri::State<Desk>) {
    k.tell(Job::Sync);
}

#[tauri::command(async)]
pub fn set_address(a: AppHandle, address: String) -> Reply<LinkView> {
    let Some(x) = parse_address(&address) else {
        return Err(Problem("Type it like 192.168.43.12.".into()));
    };
    let k = a.state::<Desk>();
    for mut p in read_peers(&a) {
        p.address = Some(x.to_string());
        k.check(k.open()?.store()?.save_peer(&p))?;
    }
    k.tell(Job::Sync);
    super::describe(&a)
}
