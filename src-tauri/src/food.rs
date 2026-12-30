use crate::files::{ask_where, open_picked, save_picked};
use crate::state::{today, Desk, Problem, Reply};
use serde::Serialize;
use std::io::Read;
use std::sync::{MutexGuard, PoisonError};
use strevo_core::food::{
    food_format, share_text, ChangeLine, MealVerdict, Put, Slot, Spot, Target, MOST_FILE_BYTES,
};
use strevo_core::full::FullView;
use strevo_core::store::{FoodDraft, PickDraft, Store};
use strevo_core::{Day, Result};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

#[derive(Default)]
pub struct FoodDesk {
    undo: Vec<Put>,
    staged: Option<(String, Vec<ChangeLine>)>,
}

#[derive(Serialize)]
pub struct FoodChanges {
    changes: Vec<ChangeLine>,
}

fn desk(k: &Desk) -> MutexGuard<'_, FoodDesk> {
    k.food.lock().unwrap_or_else(PoisonError::into_inner)
}

fn keep(k: &Desk, s: &Store, date: Day, r: Result<Vec<Put>>) -> Reply<FullView> {
    let l = k.check(r)?;
    desk(k).undo = l;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn weigh_meal(
    k: State<Desk>,
    date: Day,
    slot: Slot,
    items: Vec<PickDraft>,
) -> Reply<MealVerdict> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.weigh_meal(date, slot, &items))
}

#[tauri::command]
pub fn save_food_log(
    k: State<Desk>,
    date: Day,
    slot: Slot,
    items: Vec<PickDraft>,
) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    let r = s.save_food_log(today(), date, slot, &items);
    keep(&k, s, date, r)
}

#[tauri::command]
pub fn save_meal(
    k: State<Desk>,
    date: Day,
    name: String,
    slot: Slot,
    items: Vec<PickDraft>,
) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    let r = s.save_meal(&name, slot, &items);
    keep(&k, s, date, r)
}

#[tauri::command]
pub fn remove_meal(k: State<Desk>, date: Day, id: String) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    let r = s.remove_meal(&id);
    keep(&k, s, date, r)
}

#[tauri::command]
pub fn save_food(k: State<Desk>, date: Day, draft: FoodDraft) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    let r = s.save_food(&draft);
    keep(&k, s, date, r)
}

#[tauri::command]
pub fn remove_food(k: State<Desk>, date: Day, id: String) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    let r = s.remove_food(&id);
    keep(&k, s, date, r)
}

#[tauri::command]
pub fn save_target(k: State<Desk>, date: Day, place: Spot, target: Target) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    let r = s.save_target(place, &target);
    keep(&k, s, date, r)
}

#[tauri::command]
pub fn set_food(k: State<Desk>, date: Day, on: bool) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    let r = s.set_food(on);
    keep(&k, s, date, r)
}

#[tauri::command]
pub fn set_food_place(k: State<Desk>, date: Day, home: bool) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    let r = s.set_food_place(home);
    keep(&k, s, date, r)
}

#[tauri::command]
pub fn answer_food(k: State<Desk>, date: Day, id: String, accept: bool) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    let r = s.answer_food(&id, accept, today());
    keep(&k, s, date, r)
}

#[tauri::command]
pub fn undo_food(k: State<Desk>, date: Day) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    let l = std::mem::take(&mut desk(&k).undo);
    k.check(s.put_food(&l))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn check_food_text(k: State<Desk>, text: String) -> Reply<FoodChanges> {
    stage(&k, text)
}

fn stage(k: &Desk, text: String) -> Reply<FoodChanges> {
    desk(k).staged = None;
    let mut o = k.open()?;
    let u = k.check(o.store()?.plan_food(&text, today()))?;
    desk(k).staged = Some((text, u.changes.clone()));
    Ok(FoodChanges { changes: u.changes })
}

#[tauri::command]
pub async fn pick_food_file(a: AppHandle, k: State<'_, Desk>) -> Reply<Option<FoodChanges>> {
    let f = a
        .dialog()
        .file()
        .set_title("Choose a food file")
        .add_filter("Food file", &["json", "txt"])
        .blocking_pick_file();
    let Some(f) = f else {
        return Ok(None);
    };
    let mut b = Vec::new();
    let most = MOST_FILE_BYTES as u64 + 1;
    let r = open_picked(&a, &k, f)?.take(most).read_to_end(&mut b);
    k.check(r.map_err(Into::into))?;
    match String::from_utf8(b) {
        Ok(t) => stage(&k, t).map(Some),
        Err(_) => Err(Problem("That file is not plain text.".into())),
    }
}

#[tauri::command]
pub fn apply_food(k: State<Desk>, date: Day) -> Reply<FullView> {
    let Some((text, seen)) = desk(&k).staged.take() else {
        return Err(Problem("Paste the JSON or choose a file first.".into()));
    };
    let mut o = k.open()?;
    let s = o.store()?;
    let u = k.check(s.plan_food(&text, today()))?;
    if u.changes != seen {
        return Err(Problem(
            "Your food changed in the meantime. Look at the changes again.".into(),
        ));
    }
    let r = s.put_food(&u.puts);
    keep(&k, s, date, r)
}

fn own_text(k: &Desk, days: u32) -> Reply<String> {
    let mut o = k.open()?;
    let d = today();
    let p = k.check(o.store()?.pantry(Some(d.plus(-i64::from(days)))))?;
    k.check(share_text(&p, d, days))
}

#[tauri::command]
pub fn read_food_text(k: State<Desk>, days: u32) -> Reply<String> {
    own_text(&k, days)
}

#[tauri::command]
pub async fn export_food_text(
    a: AppHandle,
    k: State<'_, Desk>,
    days: u32,
) -> Reply<Option<String>> {
    let Some(f) = ask_where(&a, "Save your food", "strevo-food.json") else {
        return Ok(None);
    };
    let t = own_text(&k, days)?;
    save_picked(&a, &k, f, &t).map(Some)
}

#[tauri::command]
pub fn read_food_format() -> String {
    food_format()
}
