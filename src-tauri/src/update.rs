use crate::state::{today, Desk, Problem, Reply};
use serde::Serialize;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_updater::{Error, Update, UpdaterExt};

const LONGEST_CHECK: Duration = Duration::from_secs(20);
const LONGEST_DOWNLOAD: Duration = Duration::from_secs(600);

#[derive(Default)]
pub struct Updates {
    ready: Mutex<Option<Update>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateView {
    found: Option<String>,
    is_weekly: bool,
}

fn failed(k: &Desk, e: &Error, text: &str) -> Problem {
    k.note(&format!("update {e:?}"));
    Problem(text.into())
}

fn describe(a: &AppHandle) -> Reply<UpdateView> {
    let k = a.state::<Desk>();
    let mut o = k.open()?;
    let s = o.store()?;
    Ok(UpdateView {
        found: k.check(s.update_found(&a.package_info().version.to_string()))?,
        is_weekly: k.check(s.checks_weekly())?,
    })
}

async fn look(a: &AppHandle) -> Reply<Option<Update>> {
    let k = a.state::<Desk>();
    let r = match a.updater_builder().timeout(LONGEST_CHECK).build() {
        Ok(u) => u.check().await,
        Err(e) => Err(e),
    };
    let u = match r {
        Ok(u) => u,
        Err(e) => return Err(failed(&k, &e, "Strevo could not check for updates.")),
    };
    if let Some(u) = &u {
        k.check(k.open()?.store()?.set_update_found(&u.version))?;
    }
    Ok(u)
}

fn keep(a: &AppHandle, u: Option<Update>) {
    *a.state::<Updates>()
        .ready
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = u;
}

fn take(a: &AppHandle) -> Option<Update> {
    a.state::<Updates>()
        .ready
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take()
}

fn wants_check(k: &Desk) -> Reply<bool> {
    let mut o = k.open()?;
    k.check(o.store()?.take_update_check(today()))
}

pub fn check_weekly(a: &AppHandle) {
    if !matches!(wants_check(&a.state::<Desk>()), Ok(true)) {
        return;
    }
    if let Ok(u) = tauri::async_runtime::block_on(look(a)) {
        keep(a, u);
    }
}

#[tauri::command]
pub fn read_updates(a: AppHandle) -> Reply<UpdateView> {
    describe(&a)
}

#[tauri::command]
pub fn set_weekly_check(a: AppHandle, k: State<Desk>, on: bool) -> Reply<UpdateView> {
    k.check(k.open()?.store()?.set_weekly_check(on))?;
    describe(&a)
}

#[tauri::command]
pub async fn check_updates(a: AppHandle) -> Reply<UpdateView> {
    let u = look(&a).await?;
    keep(&a, u);
    describe(&a)
}

#[tauri::command]
pub async fn install_update(a: AppHandle) -> Reply<UpdateView> {
    let u = match take(&a) {
        Some(u) => Some(u),
        None => look(&a).await?,
    };
    let Some(mut u) = u else {
        return describe(&a);
    };
    u.timeout = Some(LONGEST_DOWNLOAD);
    let k = a.state::<Desk>();
    let b = match u.download(skip_progress, skip_end).await {
        Ok(b) => b,
        Err(
            e @ (Error::Minisign(_)
            | Error::SignatureUtf8(_)
            | Error::MissingSignedVersion
            | Error::SignedVersionMismatch { .. }),
        ) => {
            return Err(failed(
                &k,
                &e,
                "That update did not carry Strevo's signature. Nothing was installed.",
            ))
        }
        Err(e) => return Err(failed(&k, &e, "The download did not finish. Try again.")),
    };
    k.check(k.open()?.store()?.back_up(&k.backups(), today(), true))?;
    if let Err(e) = u.install(b) {
        return Err(failed(&k, &e, "The update could not be installed."));
    }
    describe(&a)
}

fn skip_progress(_n: usize, _all: Option<u64>) {}

fn skip_end() {}
