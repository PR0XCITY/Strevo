use super::web::build_agent;
use crate::link::SIDE;
use crate::state::{today, Desk, Reply};
use strevo_core::count::{App, CountView};
use tauri::{AppHandle, Manager, State};

const ADDRESS: Option<&str> = option_env!("STREVO_COUNTER");
const SAFE: &str = "https://";
const APP: App = App {
    version: env!("CARGO_PKG_VERSION"),
    system: std::env::consts::OS,
    side: SIDE,
};

#[cfg(debug_assertions)]
fn find_address() -> Option<String> {
    match std::env::var("STREVO_COUNTER") {
        Ok(s) => Some(s),
        Err(_) => built_in_address(),
    }
}

#[cfg(not(debug_assertions))]
fn find_address() -> Option<String> {
    built_in_address()
}

fn built_in_address() -> Option<String> {
    match ADDRESS {
        Some(s) if s.starts_with(SAFE) => Some(s.into()),
        _ => None,
    }
}

pub fn note_use(k: &Desk) {
    if find_address().is_none() {
        return;
    }
    if let Ok(mut o) = k.open() {
        if let Ok(s) = o.store() {
            let _ = k.check(s.note_use(today()));
        }
    }
}

fn take_message(k: &Desk) -> Reply<Option<String>> {
    let mut o = k.open()?;
    k.check(o.store()?.take_count_message(today(), APP))
}

pub fn send_if_due(a: &AppHandle) {
    let Some(to) = find_address() else {
        return;
    };
    let k = a.state::<Desk>();
    let Ok(Some(m)) = take_message(&k) else {
        return;
    };
    let _ = build_agent(!cfg!(debug_assertions))
        .post(&to)
        .header("User-Agent", "Strevo")
        .header("Content-Type", "application/json")
        .send(m);
}

fn describe(k: &Desk) -> Reply<Option<CountView>> {
    if find_address().is_none() {
        return Ok(None);
    }
    let mut o = k.open()?;
    k.check(o.store()?.count_view(today(), APP))
}

#[tauri::command]
pub fn read_count(k: State<Desk>) -> Reply<Option<CountView>> {
    describe(&k)
}

#[tauri::command]
pub fn set_count(k: State<Desk>, on: bool) -> Reply<Option<CountView>> {
    k.check(k.open()?.store()?.set_counting(on))?;
    describe(&k)
}

#[tauri::command]
pub fn take_count_question(k: State<Desk>) -> Reply<bool> {
    if find_address().is_none() {
        return Ok(false);
    }
    let mut o = k.open()?;
    k.check(o.store()?.take_count_question(SIDE))
}
