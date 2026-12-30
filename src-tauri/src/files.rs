use crate::state::{today, Desk, Problem, Reply, Staged};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::Read;
#[cfg(mobile)]
use std::io::Write;
use std::path::PathBuf;
use std::sync::PoisonError;
use strevo_core::full::FullView;
use strevo_core::profile::{
    describe, describe_dates, pack_of, read_pack, read_profile, timetable_prompt, Habit, Profile,
    Section,
};
use strevo_core::store::{has_habits, list_backups, read_export, MAX_EXPORT_BYTES};
use strevo_core::{Day, Weekday};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::{DialogExt, FilePath};
#[cfg(mobile)]
use tauri_plugin_fs::{FsExt, OpenOptions};

#[derive(Serialize)]
#[serde(
    tag = "kind",
    rename_all = "lowercase",
    rename_all_fields = "camelCase"
)]
pub enum Preview {
    Profile {
        semester: String,
        days: Vec<DayLine>,
        series: Vec<SeriesLine>,
        enjoy: Vec<String>,
        rewards: BTreeMap<String, String>,
        dates: Vec<Section>,
        is_pack: bool,
        has_habits: bool,
    },
    Export {
        made: String,
        logs: usize,
    },
}

#[derive(Serialize)]
pub struct DayLine {
    name: String,
    courses: String,
    free: String,
}

#[derive(Serialize)]
pub struct SeriesLine {
    id: String,
    name: String,
    done: u32,
    total: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DataStatus {
    version: String,
    folder: String,
    last_backup: Option<String>,
}

#[tauri::command]
pub async fn pick_file(a: AppHandle, k: State<'_, Desk>) -> Reply<Option<Preview>> {
    let f = a
        .dialog()
        .file()
        .set_title("Choose a Strevo file")
        .add_filter("Strevo file", &["json"])
        .blocking_pick_file();
    let Some(f) = f else {
        return Ok(None);
    };
    let (s, v) = read_picked(&k, open_picked(&a, &k, f)?)?;
    *k.staged.lock().unwrap_or_else(PoisonError::into_inner) = Some(s);
    Ok(Some(v))
}

#[cfg(desktop)]
pub fn open_picked(_a: &AppHandle, k: &Desk, f: FilePath) -> Reply<File> {
    let Ok(p) = f.into_path() else {
        return Err(Problem("That file could not be opened.".into()));
    };
    k.check(File::open(p).map_err(Into::into))
}

#[cfg(mobile)]
pub fn open_picked(a: &AppHandle, k: &Desk, f: FilePath) -> Reply<File> {
    let mut o = OpenOptions::new();
    o.read(true);
    k.check(a.fs().open(f, o).map_err(Into::into))
}

#[cfg(desktop)]
pub fn save_picked(_a: &AppHandle, k: &Desk, f: FilePath, t: &str) -> Reply<String> {
    let Ok(p) = f.into_path() else {
        return Err(Problem("That place cannot be used.".into()));
    };
    k.check(crate::state::write_whole(&p, t).map_err(Into::into))?;
    Ok(match p.file_name() {
        Some(n) => n.to_string_lossy().into_owned(),
        None => String::new(),
    })
}

#[cfg(mobile)]
pub fn save_picked(a: &AppHandle, k: &Desk, f: FilePath, t: &str) -> Reply<String> {
    let mut o = OpenOptions::new();
    o.write(true).truncate(true).create(true);
    let mut w = k.check(a.fs().open(f, o).map_err(Into::into))?;
    k.check(w.write_all(t.as_bytes()).map_err(Into::into))?;
    Ok(String::new())
}

fn read_picked(k: &Desk, f: File) -> Reply<(Staged, Preview)> {
    let mut b = Vec::new();
    let most = MAX_EXPORT_BYTES as u64 + 1;
    k.check(f.take(most).read_to_end(&mut b).map_err(Into::into))?;
    if b.len() > MAX_EXPORT_BYTES {
        return Err(Problem("The file is larger than 20 MB.".into()));
    }
    if let Ok(e) = read_export(&b) {
        let v = Preview::Export {
            made: e.made.label(),
            logs: e.log_count(),
        };
        return Ok((Staged::Export(Box::new(e)), v));
    }
    if let Some(x) = k.check(read_pack(&b))? {
        let p = Profile::from(x);
        let b = k.check(serde_json::to_vec(&p).map_err(Into::into))?;
        return Ok((Staged::Pack(b), preview_profile(&p, true)));
    }
    let v = preview_profile(&k.check(read_profile(&b))?, false);
    Ok((Staged::Profile(b), v))
}

fn preview_profile(p: &Profile, is_pack: bool) -> Preview {
    let mut days = Vec::new();
    for w in &Weekday::ALL[..5] {
        let mut l = Vec::new();
        let mut free = "Free all day".to_string();
        for c in p.timetable.get(w).into_iter().flatten() {
            l.push(c.course.as_str());
            free = format!("Free from {}", c.end);
        }
        days.push(DayLine {
            name: w.short_name().into(),
            courses: if l.is_empty() {
                "No classes".into()
            } else {
                l.join(", ")
            },
            free,
        });
    }
    let mut series = Vec::new();
    for h in &p.habits {
        if let Habit::Series {
            id,
            name,
            groups,
            per_group,
            done_at_import,
            ..
        } = h
        {
            series.push(SeriesLine {
                id: id.clone(),
                name: name.replace("{group}.{part}", "").trim().into(),
                done: *done_at_import,
                total: groups * per_group,
            });
        }
    }
    let mut rewards = BTreeMap::new();
    let r = &p.rewards;
    for (k, x) in [
        ("day", &r.day),
        ("day_home", &r.day_at_home),
        ("week", &r.week),
        ("month", &r.month),
    ] {
        if let Some(x) = x {
            rewards.insert(k.to_string(), x.name.clone());
        }
    }
    Preview::Profile {
        semester: p.semester.name.clone(),
        days,
        series,
        enjoy: p.enjoy.clone(),
        rewards,
        dates: describe_dates(&pack_of(p)),
        is_pack,
        has_habits: has_habits(p),
    }
}

#[tauri::command]
pub fn import_file(
    k: State<Desk>,
    date: Option<Day>,
    parts: BTreeMap<String, u32>,
) -> Reply<FullView> {
    let mut g = k.staged.lock().unwrap_or_else(PoisonError::into_inner);
    let mut o = k.open()?;
    let s = o.store()?;
    match g.as_ref() {
        Some(Staged::Profile(b)) => {
            k.check(s.import_profile(b, &parts, today()))?;
        }
        Some(Staged::Pack(b)) => {
            k.check(s.import_profile(b, &parts, today()))?;
            k.check(s.note_pack())?;
        }
        Some(Staged::Export(e)) => {
            k.check(s.back_up(&k.backups(), today(), true))?;
            k.check(s.restore(e))?;
        }
        None => return Err(Problem("Choose a file first.".into())),
    }
    *g = None;
    k.view(s, date)
}

pub fn ask_where(a: &AppHandle, title: &str, name: &str) -> Option<FilePath> {
    a.dialog()
        .file()
        .set_title(title)
        .add_filter("Strevo file", &["json"])
        .set_file_name(name)
        .blocking_save_file()
}

fn own_timetable(k: &Desk) -> Reply<Profile> {
    let mut o = k.open()?;
    match k.check(o.store()?.profile())? {
        Some(p) => Ok(p),
        None => Err(Problem("There is no timetable to share yet.".into())),
    }
}

#[tauri::command]
pub fn show_pack(k: State<Desk>) -> Reply<Vec<Section>> {
    Ok(describe(&pack_of(&own_timetable(&k)?)))
}

#[tauri::command]
pub async fn export_pack(a: AppHandle, k: State<'_, Desk>) -> Reply<Option<String>> {
    let Some(f) = ask_where(&a, "Save the class pack", "strevo-class-pack.json") else {
        return Ok(None);
    };
    let x = pack_of(&own_timetable(&k)?);
    let t = k.check(serde_json::to_string_pretty(&x).map_err(Into::into))?;
    let n = save_picked(&a, &k, f, &t)?;
    k.check(k.open()?.store()?.note_pack())?;
    Ok(Some(n))
}

#[tauri::command]
pub fn read_request() -> String {
    timetable_prompt()
}

#[tauri::command]
pub async fn export_file(a: AppHandle, k: State<'_, Desk>) -> Reply<Option<String>> {
    let n = format!("strevo-{}.json", today());
    let Some(f) = ask_where(&a, "Save your data", &n) else {
        return Ok(None);
    };
    let t = {
        let mut o = k.open()?;
        k.check(o.store()?.export(today()))?
    };
    save_picked(&a, &k, f, &t).map(Some)
}

#[tauri::command]
pub fn back_up_now(a: AppHandle, k: State<Desk>) -> Reply<DataStatus> {
    let mut o = k.open()?;
    k.check(o.store()?.back_up(&k.backups(), today(), true))?;
    read_status(&a, &k)
}

#[tauri::command]
pub fn data_status(a: AppHandle, k: State<Desk>) -> Reply<DataStatus> {
    read_status(&a, &k)
}

#[tauri::command(async)]
pub fn erase_everything(a: AppHandle, k: State<Desk>) -> Reply<FullView> {
    let peers = k.check(k.open()?.store()?.peers())?;
    k.erase()?;
    for p in peers {
        let _ = crate::vault::drop_key(&a, &p.key_ref);
    }
    #[cfg(desktop)]
    let _ = crate::link::host::refresh(&a);
    #[cfg(windows)]
    crate::startup::forget_wish(&a);
    crate::link::announce(&a);
    let mut o = k.open()?;
    k.view(o.store()?, None)
}

fn read_status(a: &AppHandle, k: &Desk) -> Reply<DataStatus> {
    let p: PathBuf = k.backups();
    let l = k.check(list_backups(&p))?;
    Ok(DataStatus {
        version: a.package_info().version.to_string(),
        folder: p.to_string_lossy().into_owned(),
        last_backup: l.last().copied().map(Day::label),
    })
}
