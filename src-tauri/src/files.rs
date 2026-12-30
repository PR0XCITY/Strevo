use crate::state::{today, write_whole, Desk, Problem, Reply, Staged};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::PoisonError;
use strevo_core::full::FullView;
use strevo_core::profile::{read_profile, Habit, Profile};
use strevo_core::store::{list_backups, read_export, MAX_EXPORT_BYTES};
use strevo_core::{Day, Weekday};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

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
    let Ok(p) = f.into_path() else {
        return Err(Problem("That file could not be opened.".into()));
    };
    let (s, v) = read_picked(&k, &p)?;
    *k.staged.lock().unwrap_or_else(PoisonError::into_inner) = Some(s);
    Ok(Some(v))
}

fn read_picked(k: &Desk, p: &Path) -> Reply<(Staged, Preview)> {
    let m = k.check(std::fs::metadata(p).map_err(Into::into))?;
    if m.len() > MAX_EXPORT_BYTES as u64 {
        return Err(Problem("The file is larger than 20 MB.".into()));
    }
    let b = k.check(std::fs::read(p).map_err(Into::into))?;
    if let Ok(e) = read_export(&b) {
        let v = Preview::Export {
            made: e.made.label(),
            logs: e.log_count(),
        };
        return Ok((Staged::Export(Box::new(e)), v));
    }
    let v = preview_profile(&k.check(read_profile(&b))?);
    Ok((Staged::Profile(b), v))
}

fn preview_profile(p: &Profile) -> Preview {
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
        Some(Staged::Export(e)) => {
            k.check(s.back_up(&k.backups(), today(), true))?;
            k.check(s.restore(e))?;
        }
        None => return Err(Problem("Choose a file first.".into())),
    }
    *g = None;
    k.view(s, date)
}

#[tauri::command]
pub async fn export_file(a: AppHandle, k: State<'_, Desk>) -> Reply<Option<String>> {
    let f = a
        .dialog()
        .file()
        .set_title("Save your data")
        .add_filter("Strevo file", &["json"])
        .set_file_name(format!("strevo-{}.json", today()))
        .blocking_save_file();
    let Some(f) = f else {
        return Ok(None);
    };
    let Ok(p) = f.into_path() else {
        return Err(Problem("That place cannot be used.".into()));
    };
    let mut o = k.open()?;
    let t = k.check(o.store()?.export(today()))?;
    k.check(write_whole(&p, &t).map_err(Into::into))?;
    Ok(Some(file_name(&p)))
}

fn file_name(p: &Path) -> String {
    match p.file_name() {
        Some(n) => n.to_string_lossy().into_owned(),
        None => String::new(),
    }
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

fn read_status(a: &AppHandle, k: &Desk) -> Reply<DataStatus> {
    let p: PathBuf = k.backups();
    let l = k.check(list_backups(&p))?;
    Ok(DataStatus {
        version: a.package_info().version.to_string(),
        folder: p.to_string_lossy().into_owned(),
        last_backup: l.last().copied().map(Day::label),
    })
}
