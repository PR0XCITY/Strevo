pub mod count;
#[cfg(desktop)]
pub mod folder;
mod leetcode;
mod web;

use crate::link::SYNCED;
use crate::state::{today, Desk, Reply};
use serde::Serialize;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;
use strevo_core::leetcode::LeetCodeView;
use tauri::{AppHandle, Emitter, Manager, State};

const TICK: Duration = Duration::from_secs(20);

pub struct Connections {
    bell: Mutex<Sender<()>>,
    #[cfg(desktop)]
    inbox: Mutex<folder::InboxState>,
}

#[derive(Serialize)]
pub struct ConnectionsView {
    leetcode: LeetCodeView,
    #[cfg(desktop)]
    #[serde(flatten)]
    desktop: folder::DesktopView,
}

impl Connections {
    pub fn new(bell: Sender<()>) -> Connections {
        Connections {
            bell: Mutex::new(bell),
            #[cfg(desktop)]
            inbox: Mutex::default(),
        }
    }

    pub fn check_now(&self) {
        let b = self.bell.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = b.send(());
    }
}

pub fn work(a: &AppHandle, bell: &Receiver<()>) {
    let mut is_asked = true;
    #[cfg(desktop)]
    let mut f = folder::Folder::default();
    loop {
        let has_news = leetcode::check(a, is_asked);
        #[cfg(desktop)]
        let has_news = f.look(a) || has_news;
        count::send_if_due(a);
        #[cfg(desktop)]
        crate::update::check_weekly(a);
        if has_news {
            let _ = a.emit(SYNCED, ());
            a.state::<Desk>().tell(crate::jobs::Job::Look);
        }
        is_asked = match bell.recv_timeout(TICK) {
            Ok(()) => true,
            Err(RecvTimeoutError::Timeout) => false,
            Err(RecvTimeoutError::Disconnected) => return,
        };
    }
}

fn describe(a: &AppHandle) -> Reply<ConnectionsView> {
    let k = a.state::<Desk>();
    let mut o = k.open()?;
    let s = o.store()?;
    Ok(ConnectionsView {
        leetcode: k.check(s.leetcode_view(today()))?,
        #[cfg(desktop)]
        desktop: folder::describe(a, &k, s)?,
    })
}

#[tauri::command]
pub fn read_connections(a: AppHandle) -> Reply<ConnectionsView> {
    describe(&a)
}

#[tauri::command]
pub fn set_leetcode(
    a: AppHandle,
    k: State<Desk>,
    username: Option<String>,
) -> Reply<ConnectionsView> {
    {
        let mut o = k.open()?;
        let s = o.store()?;
        k.check(match username {
            Some(n) => s.connect_leetcode(today(), &n),
            None => s.disconnect_leetcode(),
        })?;
    }
    k.tell(crate::jobs::Job::Look);
    a.state::<Connections>().check_now();
    describe(&a)
}
