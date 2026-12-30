use super::{describe as describe_all, Connections, ConnectionsView};
use crate::state::{today, Desk, Problem, Reply};
use serde::Serialize;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::PoisonError;
use strevo_core::inbox::Watch;
use strevo_core::store::Store;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

#[derive(Clone, Default)]
pub struct InboxState {
    folder: String,
    skipped: usize,
    is_lost: bool,
}

#[derive(Serialize)]
pub struct DesktopView {
    inbox: InboxFolder,
    claude: ClaudeView,
}

#[derive(Serialize)]
struct InboxFolder {
    folder: Option<String>,
    line: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ClaudeView {
    is_on: bool,
    config: String,
    file: Option<String>,
}

#[derive(Default)]
pub struct Folder {
    path: String,
    watch: Watch,
    changes: Option<i64>,
}

impl Folder {
    pub fn look(&mut self, a: &AppHandle) -> bool {
        let k = a.state::<Desk>();
        let has_changed = self.see_changes(&k).unwrap_or(false);
        let has_finds = self.read_inbox(a, &k).unwrap_or(false);
        has_changed || has_finds
    }

    fn see_changes(&mut self, k: &Desk) -> Reply<bool> {
        let mut o = k.open()?;
        let n = Some(k.check(o.store()?.outside_changes())?);
        let is_new = self.changes.is_some() && self.changes != n;
        self.changes = n;
        Ok(is_new)
    }

    fn read_inbox(&mut self, a: &AppHandle, k: &Desk) -> Reply<bool> {
        let f = k.check(k.open()?.store()?.inbox_folder())?;
        let f = f.unwrap_or_default();
        if f != self.path {
            self.watch = Watch::default();
            self.path = f;
        }
        if self.path.is_empty() {
            return Ok(false);
        }
        let r = self.watch.read_folder(Path::new(&self.path), today());
        let x = InboxState {
            folder: self.path.clone(),
            skipped: self.watch.skipped(),
            is_lost: r.is_err(),
        };
        let c = a.state::<Connections>();
        *c.inbox.lock().unwrap_or_else(PoisonError::into_inner) = x;
        let l = r.unwrap_or_default();
        if l.is_empty() {
            return Ok(false);
        }
        Ok(k.check(k.open()?.store()?.keep_finds(&l))? > 0)
    }
}

pub fn describe(a: &AppHandle, k: &Desk, s: &Store) -> Reply<DesktopView> {
    let folder = k.check(s.inbox_folder())?;
    let c = a.state::<Connections>();
    let x = c
        .inbox
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone();
    Ok(DesktopView {
        inbox: InboxFolder {
            line: inbox_line(folder.as_deref(), &x),
            folder,
        },
        claude: ClaudeView {
            is_on: k.check(s.is_claude_on())?,
            config: config_block(&k.data),
            file: crate::claude::find_config_file(),
        },
    })
}

fn inbox_line(folder: Option<&str>, x: &InboxState) -> String {
    let Some(f) = folder else {
        return "A synced folder where Claude can leave finds for you.".into();
    };
    if x.folder != f {
        return "Looking in it now.".into();
    }
    if x.is_lost {
        return "That folder cannot be reached just now.".into();
    }
    match x.skipped {
        0 => "Strevo only reads it, and never changes a file.".into(),
        1 => "1 file did not fit and was skipped.".into(),
        n => format!("{n} files did not fit and were skipped."),
    }
}

fn config_block(data: &Path) -> String {
    let n = format!("strevo-mcp{}", std::env::consts::EXE_SUFFIX);
    let p = match std::env::current_exe() {
        Ok(p) => p.with_file_name(n),
        Err(_) => PathBuf::from(n),
    };
    let v = json!({ "mcpServers": { "strevo": {
        "command": p.to_string_lossy(),
        "args": [data.to_string_lossy()],
    } } });
    format!("{v:#}")
}

#[tauri::command]
pub fn set_claude(a: AppHandle, k: State<Desk>, on: bool) -> Reply<ConnectionsView> {
    k.check(k.open()?.store()?.set_claude(on))?;
    describe_all(&a)
}

#[tauri::command]
pub async fn pick_inbox(a: AppHandle, k: State<'_, Desk>) -> Reply<ConnectionsView> {
    let f = a
        .dialog()
        .file()
        .set_title("Choose the inbox folder")
        .blocking_pick_folder();
    if let Some(f) = f {
        let Ok(p) = f.into_path() else {
            return Err(Problem("That folder cannot be used.".into()));
        };
        let Some(p) = p.to_str() else {
            return Err(Problem("That folder cannot be used.".into()));
        };
        k.check(k.open()?.store()?.set_inbox_folder(Some(p)))?;
        a.state::<Connections>().check_now();
    }
    describe_all(&a)
}

#[tauri::command]
pub fn stop_inbox(a: AppHandle, k: State<Desk>) -> Reply<ConnectionsView> {
    k.check(k.open()?.store()?.set_inbox_folder(None))?;
    describe_all(&a)
}
