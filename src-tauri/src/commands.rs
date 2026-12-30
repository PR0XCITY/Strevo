use crate::connect::Connections;
use crate::state::{today, Desk, Problem, Reply};
use serde::Deserialize;
use strevo_core::full::FullView;
use strevo_core::planner::{CustomTask, DayKind, Level, Pour, TaskEdit, TaskState, When};
use strevo_core::store::{
    new_id, DeadlineDraft, FocusResult, GoalRow, Idea, RewardRow, SetDraft, Tier, WeekDraft,
    WishDraft, WorkoutPlan, AT_HOME, SETUP_DONE, WEIGHTS_OPEN,
};
use strevo_core::view::VerdictView;
use strevo_core::{Clock, Day, Moment, Weekday};
use tauri::{AppHandle, State};

const TASK_MINUTES: u32 = 30;
const TASK_SIZES: [u32; 3] = [10, 20, 30];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RewardNames {
    day: String,
    day_home: String,
    week: String,
    month: String,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Added {
    Task,
    Goal,
}

#[tauri::command]
pub fn load_view(k: State<Desk>, date: Option<Day>) -> Reply<FullView> {
    crate::connect::count::note_use(&k);
    let mut o = k.open()?;
    k.view(o.store()?, date)
}

#[tauri::command]
pub fn pour_task(k: State<Desk>, date: Day, task: String, value: Pour) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.pour(today(), date, &task, value))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn skip_task(k: State<Desk>, date: Day, task: String) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.skip_task(today(), date, &task))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn bring_back_task(k: State<Desk>, date: Day, task: String) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.bring_back_task(today(), date, &task))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn edit_task(k: State<Desk>, date: Day, key: String, edit: TaskEdit) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.edit_task(today(), &key, &edit))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn set_task_state(k: State<Desk>, date: Day, key: String, state: TaskState) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.set_task_state(today(), &key, state))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn set_kind(k: State<Desk>, date: Day, kind: DayKind) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.set_kind(today(), date, kind))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn save_week(k: State<Desk>, date: Day, week: WeekDraft) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.save_week(today(), &week))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn remove_timetable(k: State<Desk>, date: Day, week: WeekDraft) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.back_up(&k.backups(), today(), true))?;
    k.check(s.remove_timetable(today(), &week))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn put_back_timetable(k: State<Desk>, date: Day) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.put_back_timetable(today()))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn toggle_holiday(k: State<Desk>, date: Day) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.toggle_holiday(today(), date))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn run_day_as(k: State<Desk>, date: Day, weekday: Option<Weekday>) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.run_day_as(today(), date, weekday))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn toggle_class(k: State<Desk>, date: Day, start: Clock, course: String) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.toggle_class(today(), date, start, &course))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn toggle_paper(k: State<Desk>, date: Day) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.toggle_paper(today(), date))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn add_task(k: State<Desk>, date: Day, name: String, when: When, ml: u32) -> Reply<FullView> {
    if !TASK_SIZES.contains(&ml) {
        return Err(Problem("Pick one of the sizes.".into()));
    }
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.save(&CustomTask {
        id: new_id(),
        name: name.trim().into(),
        ml,
        minutes: TASK_MINUTES,
        when,
        date: (when == When::JustThisDay).then_some(date),
    }))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn add_goal(k: State<Desk>, date: Day, name: String) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.save(&GoalRow {
        id: new_id(),
        name: name.trim().into(),
        value: None,
        track: None,
        due: None,
    }))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn remove_added(k: State<Desk>, date: Day, kind: Added, id: String) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    match kind {
        Added::Task => {
            k.check(s.set_task_state(today(), &id, TaskState::Removed))?;
        }
        Added::Goal => {
            if let Some(r) = k.check(s.find::<GoalRow>(&[&id]))? {
                k.check(s.remove(&r))?;
            }
        }
    }
    k.view(s, Some(date))
}

#[tauri::command]
pub fn add_idea(k: State<Desk>, date: Day, name: String) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    let d = today();
    k.check(s.save(&Idea {
        id: new_id(),
        name: name.trim().into(),
        detail: format!("Parked {}", d.short_label()),
        parked_at: d,
    }))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn drop_idea(k: State<Desk>, date: Day, id: String) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    if let Some(r) = k.check(s.find::<Idea>(&[&id]))? {
        k.check(s.remove(&r))?;
    }
    k.view(s, Some(date))
}

#[tauri::command]
pub fn set_enjoy(k: State<Desk>, date: Day, items: Vec<String>) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.set_enjoyed(&items))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn set_rewards(k: State<Desk>, date: Day, rewards: RewardNames) -> Reply<FullView> {
    let mut l = Vec::new();
    for (tier, name) in [
        (Tier::Day, rewards.day),
        (Tier::DayHome, rewards.day_home),
        (Tier::Week, rewards.week),
        (Tier::Month, rewards.month),
    ] {
        l.push(RewardRow {
            tier,
            name,
            timer_minutes: None,
        });
    }
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.set_rewards(today(), &l))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn save_wish(k: State<Desk>, date: Day, draft: WishDraft) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.save_wish(today(), &draft))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn delete_wish(k: State<Desk>, date: Day, id: String) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.delete_wish(today(), &id))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn move_wish(k: State<Desk>, date: Day, id: String, up: bool) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.move_wish(today(), &id, up))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn pick_wish(k: State<Desk>, date: Day, id: String) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.pick_wish(today(), &id))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn set_at_home(k: State<Desk>, date: Day, on: bool) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.set_flag(AT_HOME, on, true))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn set_weights_open(k: State<Desk>, date: Day, on: bool) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.set_flag(WEIGHTS_OPEN, on, false))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn set_workout_week(k: State<Desk>, date: Day, week: Vec<WorkoutPlan>) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.set_workout_week(&week))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn save_weight(k: State<Desk>, date: Day, on: Day, kg: f64) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.save_weight(today(), on, kg))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn delete_weight(k: State<Desk>, date: Day, on: Day) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.delete_weight(on))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn add_exercise(k: State<Desk>, date: Day, name: String) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.add_exercise(&name))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn rename_exercise(k: State<Desk>, date: Day, id: String, name: String) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.rename_exercise(&id, &name))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn move_exercise(k: State<Desk>, date: Day, id: String, up: bool) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.move_exercise(&id, up))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn remove_exercise(k: State<Desk>, date: Day, id: String) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.remove_exercise(&id))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn save_set(k: State<Desk>, date: Day, draft: SetDraft) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.save_set(today(), &draft))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn delete_set(k: State<Desk>, date: Day, id: String) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.delete_set(&id))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn finish_setup(k: State<Desk>) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.set_flag(SETUP_DONE, true, false))?;
    k.view(s, None)
}

#[tauri::command]
pub fn judge_deadline(k: State<Desk>, draft: DeadlineDraft) -> Reply<VerdictView> {
    let mut o = k.open()?;
    Ok(k.check(o.store()?.judge(today(), &draft))?.into())
}

#[tauri::command]
pub fn save_deadline(k: State<Desk>, date: Day, draft: DeadlineDraft) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.save_deadline(today(), &draft))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn close_deadline(k: State<Desk>, date: Day, id: String, done: bool) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.close_deadline(&id, done))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn delete_deadline(k: State<Desk>, date: Day, id: String) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.delete_deadline(&id))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn start_focus(
    k: State<Desk>,
    task: String,
    minutes: u32,
    level: Option<Level>,
) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.start_focus(today(), Moment::now(), &task, minutes, level))?;
    k.view(s, None)
}

#[tauri::command]
pub fn end_focus(
    k: State<Desk>,
    c: State<Connections>,
    id: String,
    result: FocusResult,
) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    let is_leetcode = k.check(s.is_leetcode_focus(today(), &id))?;
    k.check(s.end_focus(today(), Moment::now(), &id, result))?;
    if is_leetcode {
        c.check_now();
    }
    k.view(s, None)
}

#[tauri::command]
pub fn claim_reward(k: State<Desk>, date: Day, tier: Tier) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.claim_reward(today(), Moment::now(), date, tier))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn end_reward(k: State<Desk>, date: Day, tier: Tier, period: String) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.end_reward(tier, &period))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn save_review(k: State<Desk>, date: Day, why: String) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.save_review(today(), date, &why))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn add_find(k: State<Desk>, date: Day, id: String, draft: DeadlineDraft) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.add_find(today(), &id, &draft))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn park_find(k: State<Desk>, date: Day, id: String) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.park_find(today(), &id))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn hide_find(k: State<Desk>, date: Day, id: String) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.hide_find(&id))?;
    k.view(s, Some(date))
}

#[tauri::command]
pub fn answer_proposal(k: State<Desk>, date: Day, id: String, accept: bool) -> Reply<FullView> {
    let mut o = k.open()?;
    let s = o.store()?;
    k.check(s.answer_proposal(&id, accept))?;
    k.view(s, Some(date))
}

#[tauri::command(async)]
pub fn open_find_link(a: AppHandle, k: State<Desk>, id: String) -> Reply<()> {
    let l = k.check(k.open()?.store()?.find_link(&id))?;
    if open_link(&a, &l) {
        return Ok(());
    }
    Err(Problem("The browser did not open.".into()))
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Page {
    Feedback,
    Downloads,
    Privacy,
}

impl Page {
    fn address(self) -> &'static str {
        match self {
            Page::Feedback => "https://github.com/PR0XCITY/Strevo/issues/new",
            Page::Downloads => "https://pr0xcity.github.io/Strevo/",
            Page::Privacy => "https://pr0xcity.github.io/Strevo/privacy.html",
        }
    }
}

#[tauri::command(async)]
pub fn open_page(a: AppHandle, page: Page) -> Reply<()> {
    if open_link(&a, page.address()) {
        return Ok(());
    }
    Err(Problem("The browser did not open.".into()))
}

#[tauri::command]
pub fn read_details(a: AppHandle, k: State<Desk>) -> String {
    let n = k.recent_notes();
    let l = if n.is_empty() {
        "No problems noted."
    } else {
        &n
    };
    format!(
        "Strevo {}, {} {}\n\n{l}",
        a.package_info().version,
        std::env::consts::OS,
        std::env::consts::ARCH
    )
}

#[cfg(windows)]
fn open_link(_a: &AppHandle, l: &str) -> bool {
    crate::system::open_address(l)
}

#[cfg(target_os = "android")]
fn open_link(a: &AppHandle, l: &str) -> bool {
    crate::phone::open_address(a, l)
}

#[cfg(not(any(windows, target_os = "android")))]
fn open_link(_a: &AppHandle, _l: &str) -> bool {
    false
}
