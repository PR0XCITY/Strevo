use crate::state::{Desk, Problem, Reply};
use std::fmt::Debug;
use strevo_core::sync::Key;
use tauri::{AppHandle, Manager};

fn failed<E: Debug>(a: &AppHandle, e: E) -> Problem {
    a.state::<Desk>().note(&format!("{e:?}"));
    Problem("This device did not let Strevo keep its key.".into())
}

#[cfg(windows)]
mod place {
    pub use crate::system::vault::{delete_secret, read_secret, write_secret};
    use tauri::AppHandle;

    pub fn full_name(a: &AppHandle, n: &str) -> String {
        let mark = if cfg!(debug_assertions) { ".dev" } else { "" };
        format!("{}{mark}/{n}", a.config().identifier)
    }
}

#[cfg(windows)]
pub fn keep_key(a: &AppHandle, n: &str, k: &Key) -> Reply<()> {
    match place::write_secret(&place::full_name(a, n), k) {
        Ok(()) => Ok(()),
        Err(e) => Err(failed(a, e)),
    }
}

#[cfg(windows)]
pub fn read_key(a: &AppHandle, n: &str) -> Reply<Option<Key>> {
    match place::read_secret(&place::full_name(a, n)) {
        Ok(Some(b)) => Ok(Key::try_from(b.as_slice()).ok()),
        Ok(None) => Ok(None),
        Err(e) => Err(failed(a, e)),
    }
}

#[cfg(windows)]
pub fn drop_key(a: &AppHandle, n: &str) -> Reply<()> {
    match place::delete_secret(&place::full_name(a, n)) {
        Ok(()) => Ok(()),
        Err(e) => Err(failed(a, e)),
    }
}

#[cfg(target_os = "android")]
pub fn keep_key(a: &AppHandle, n: &str, k: &Key) -> Reply<()> {
    match crate::phone::write_secret(a, n, k) {
        Ok(()) => Ok(()),
        Err(e) => Err(failed(a, e)),
    }
}

#[cfg(target_os = "android")]
pub fn read_key(a: &AppHandle, n: &str) -> Reply<Option<Key>> {
    match crate::phone::read_secret(a, n) {
        Ok(Some(b)) => Ok(Key::try_from(b.as_slice()).ok()),
        Ok(None) => Ok(None),
        Err(e) => Err(failed(a, e)),
    }
}

#[cfg(target_os = "android")]
pub fn drop_key(a: &AppHandle, n: &str) -> Reply<()> {
    match crate::phone::delete_secret(a, n) {
        Ok(()) => Ok(()),
        Err(e) => Err(failed(a, e)),
    }
}
