use crate::state::{Desk, Reply};
use base64::prelude::{Engine, BASE64_STANDARD};
use serde::{Deserialize, Serialize};
use strevo_core::remind::{Reminder, REMINDER_CHOICES};
use strevo_core::sync::Key;
use tauri::plugin::mobile::PluginInvokeError;
use tauri::plugin::{Builder, PluginHandle, TauriPlugin};
use tauri::{AppHandle, Manager, Wry};

type Asked<T> = Result<T, PluginInvokeError>;

struct Phone(PluginHandle<Wry>);

#[derive(Deserialize)]
struct Found<T> {
    value: T,
}

#[derive(Serialize)]
struct Secret<'a> {
    name: &'a str,
    value: String,
}

#[derive(Serialize)]
struct Reminders<'a> {
    list: &'a [Reminder],
}

#[derive(Serialize)]
struct Address<'a> {
    address: &'a str,
}

pub fn plugin() -> TauriPlugin<Wry> {
    Builder::new("phone")
        .setup(|a, api| {
            let h = api.register_android_plugin("io.github.pr0xcity.strevo", "PhonePlugin")?;
            a.manage(Phone(h));
            Ok(())
        })
        .build()
}

fn ask<T: serde::de::DeserializeOwned>(a: &AppHandle, what: &str, x: impl Serialize) -> Asked<T> {
    let r: Found<T> = a.state::<Phone>().0.run_mobile_plugin(what, x)?;
    Ok(r.value)
}

pub fn write_secret(a: &AppHandle, name: &str, k: &Key) -> Asked<()> {
    let value = BASE64_STANDARD.encode(k);
    ask::<bool>(a, "writeSecret", Secret { name, value })?;
    Ok(())
}

pub fn read_secret(a: &AppHandle, name: &str) -> Asked<Option<Vec<u8>>> {
    let value = String::new();
    let s: String = ask(a, "readSecret", Secret { name, value })?;
    if s.is_empty() {
        return Ok(None);
    }
    Ok(BASE64_STANDARD.decode(s).ok())
}

pub fn delete_secret(a: &AppHandle, name: &str) -> Asked<()> {
    let value = String::new();
    ask::<bool>(a, "deleteSecret", Secret { name, value })?;
    Ok(())
}

pub fn device_name(a: &AppHandle) -> String {
    ask(a, "deviceName", ()).unwrap_or_default()
}

pub fn set_reminders(a: &AppHandle, list: &[Reminder]) -> Asked<()> {
    ask::<bool>(a, "setReminders", Reminders { list })?;
    Ok(())
}

pub fn ask_network(a: &AppHandle) -> Asked<bool> {
    ask(a, "askNetwork", ())
}

pub fn open_address(a: &AppHandle, address: &str) -> bool {
    ask(a, "openAddress", Address { address }).unwrap_or(false)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PhoneView {
    name: String,
    colour: String,
    reminder: String,
    choices: [&'static str; 4],
    is_muted: bool,
    top: f64,
}

fn describe(a: &AppHandle) -> Reply<PhoneView> {
    let k = a.state::<Desk>();
    let (name, colour, reminder) = {
        let mut o = k.open()?;
        let s = o.store()?;
        let name = match k.check(s.profile())? {
            Some(p) => p.name.trim().to_string(),
            None => String::new(),
        };
        (name, k.check(s.colour())?, k.check(s.reminder())?)
    };
    Ok(PhoneView {
        name,
        colour,
        reminder,
        choices: REMINDER_CHOICES,
        is_muted: ask(a, "isMuted", ()).unwrap_or(false),
        top: ask(a, "topInset", ()).unwrap_or(0.0),
    })
}

#[tauri::command(async)]
pub fn read_phone(a: AppHandle) -> Reply<PhoneView> {
    describe(&a)
}

#[tauri::command(async)]
pub fn set_phone(
    a: AppHandle,
    colour: Option<String>,
    reminder: Option<String>,
) -> Reply<PhoneView> {
    let k = a.state::<Desk>();
    if let Some(c) = colour {
        k.check(k.open()?.store()?.set_colour(&c))?;
    }
    if let Some(r) = reminder {
        k.check(k.open()?.store()?.set_reminder(&r))?;
        k.tell(crate::jobs::Job::Look);
    }
    describe(&a)
}

#[tauri::command(async)]
pub fn ask_notifications(a: AppHandle) -> Reply<PhoneView> {
    let _ = ask::<bool>(&a, "askNotifications", ());
    describe(&a)
}

#[tauri::command(async)]
pub fn leave_app(a: AppHandle) {
    let _ = ask::<bool>(&a, "leave", ());
}
