use crate::jobs::{Ask, Job};
use crate::popups::{fit_panel, Shell};
use crate::state::{today, Desk, Problem, Reply};
use crate::system::{has_startup_entry, open_notification_page, toast};
use serde::Serialize;
use strevo_core::glance::Glance;
use strevo_core::store::{NUDGE_CHOICES, STARTUP};
use strevo_core::Moment;
use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Manager, State, WebviewWindow, Wry};
use tauri_plugin_autostart::{Builder, ManagerExt};

pub const TRAY_ONLY: &str = "--tray";

#[cfg(debug_assertions)]
const ENTRY: &str = "Strevo dev";
#[cfg(not(debug_assertions))]
const ENTRY: &str = "Strevo";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Startup {
    is_on: bool,
    is_muted: bool,
    minutes: u32,
    choices: [u32; 3],
    name: String,
    colour: String,
}

#[derive(Serialize)]
pub struct PanelView {
    #[serde(flatten)]
    glance: Glance,
    colour: String,
}

pub fn plugin() -> TauriPlugin<Wry> {
    Builder::new().arg(TRAY_ONLY).app_name(ENTRY).build()
}

pub fn keep_wish(a: &AppHandle) {
    if cfg!(debug_assertions) || has_startup_entry(ENTRY) {
        return;
    }
    let k = a.state::<Desk>();
    let Ok(mut o) = k.open() else {
        return;
    };
    let Ok(s) = o.store() else {
        return;
    };
    if matches!(k.check(s.wants_startup()), Ok(true)) {
        if let Err(e) = a.autolaunch().enable() {
            k.note(&format!("{e:?}"));
        }
    }
}

pub fn forget_wish(a: &AppHandle) {
    if has_startup_entry(ENTRY) {
        let _ = a.autolaunch().disable();
    }
}

#[cfg(debug_assertions)]
pub fn test_delay() -> Option<u32> {
    std::env::var("STREVO_NUDGE").ok()?.parse().ok()
}

#[cfg(not(debug_assertions))]
pub fn test_delay() -> Option<u32> {
    None
}

fn describe(a: &AppHandle, k: &Desk) -> Reply<Startup> {
    let mut o = k.open()?;
    let s = o.store()?;
    Ok(Startup {
        is_on: a.autolaunch().is_enabled().unwrap_or(false),
        is_muted: toast::is_off(a),
        minutes: k.check(s.nudge_minutes())?,
        choices: NUDGE_CHOICES,
        name: k.check(s.user_name())?,
        colour: k.check(s.colour())?,
    })
}

#[tauri::command]
pub fn read_startup(a: AppHandle, k: State<Desk>) -> Reply<Startup> {
    describe(&a, &k)
}

#[tauri::command]
pub fn set_startup(
    a: AppHandle,
    k: State<Desk>,
    on: Option<bool>,
    colour: Option<String>,
) -> Reply<Startup> {
    if let Some(c) = colour {
        k.check(k.open()?.store()?.set_colour(&c))?;
    }
    if let Some(on) = on {
        switch_startup(&a, &k, on)?;
    }
    describe(&a, &k)
}

fn switch_startup(a: &AppHandle, k: &Desk, on: bool) -> Reply<()> {
    let m = a.autolaunch();
    let r = if on { m.enable() } else { m.disable() };
    if let Err(e) = r {
        k.note(&format!("{e:?}"));
        return Err(Problem("Windows did not allow that change.".into()));
    }
    k.check(k.open()?.store()?.set_flag(STARTUP, on, true))
}

#[tauri::command]
pub fn set_nudge_minutes(a: AppHandle, k: State<Desk>, minutes: u32) -> Reply<Startup> {
    k.check(k.open()?.store()?.set_nudge_minutes(minutes))?;
    k.tell(Job::Look);
    describe(&a, &k)
}

#[tauri::command]
pub fn open_notification_settings() -> Reply<()> {
    if open_notification_page() {
        return Ok(());
    }
    Err(Problem("Windows did not open its settings.".into()))
}

#[tauri::command]
pub fn take_ask(s: State<Shell>) -> Option<Ask> {
    s.take_ask()
}

#[tauri::command]
pub fn load_panel(k: State<Desk>) -> Reply<PanelView> {
    let mut o = k.open()?;
    let s = o.store()?;
    Ok(PanelView {
        glance: k.glance(s, today(), Moment::now())?,
        colour: k.check(s.colour())?,
    })
}

#[tauri::command]
pub fn popup_ready(w: WebviewWindow, k: State<Desk>, height: f64) -> Reply<()> {
    if let Err(e) = fit_panel(&w, height) {
        k.note(&format!("{e:?}"));
    }
    Ok(())
}

#[tauri::command]
pub fn open_main(k: State<Desk>) {
    k.tell(Job::Open(None));
}
