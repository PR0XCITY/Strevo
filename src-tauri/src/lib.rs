mod commands;
mod files;
mod jobs;
mod log;
#[cfg(windows)]
mod popups;
#[cfg(windows)]
mod startup;
mod state;
#[cfg(windows)]
mod system;
#[cfg(windows)]
mod tray;
#[cfg(windows)]
mod worker;

use jobs::Job;
use state::Desk;
use std::sync::mpsc::channel;
use tauri::{AppHandle, Manager, RunEvent};

pub fn run() -> tauri::Result<()> {
    let mut b = tauri::Builder::default();
    #[cfg(windows)]
    {
        if state::own_folder().is_none() {
            b = b.plugin(tauri_plugin_single_instance::init(open_again));
        }
        b = b
            .plugin(startup::plugin())
            .manage(popups::Shell::default())
            .on_window_event(popups::watch_window);
    }
    b.plugin(tauri_plugin_dialog::init())
        .setup(prepare)
        .invoke_handler(tauri::generate_handler![
            commands::load_view,
            commands::pour_task,
            commands::toggle_holiday,
            commands::run_day_as,
            commands::toggle_class,
            commands::toggle_paper,
            commands::add_task,
            commands::add_goal,
            commands::remove_added,
            commands::add_idea,
            commands::drop_idea,
            commands::set_enjoy,
            commands::set_rewards,
            commands::set_at_home,
            commands::set_weights_open,
            commands::set_workout_week,
            commands::finish_setup,
            commands::judge_deadline,
            commands::save_deadline,
            commands::close_deadline,
            commands::delete_deadline,
            commands::start_focus,
            commands::end_focus,
            commands::claim_reward,
            commands::end_reward,
            commands::save_review,
            files::pick_file,
            files::import_file,
            files::export_file,
            files::back_up_now,
            files::data_status,
            #[cfg(windows)]
            startup::take_ask,
            #[cfg(windows)]
            startup::read_startup,
            #[cfg(windows)]
            startup::set_startup,
            #[cfg(windows)]
            startup::set_nudge_minutes,
            #[cfg(windows)]
            startup::load_panel,
            #[cfg(windows)]
            startup::load_nudge,
            #[cfg(windows)]
            startup::popup_ready,
            #[cfg(windows)]
            startup::open_main,
            #[cfg(windows)]
            startup::answer_nudge,
        ])
        .build(tauri::generate_context!())?
        .run(stay_in_tray);
    Ok(())
}

fn prepare(a: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let (line, jobs) = channel();
    let p = a.path();
    let d = state::data_folder(p.app_data_dir()?);
    a.manage(Desk::new(d, p.app_log_dir()?, line));
    #[cfg(windows)]
    {
        let t = tray::Tray::build(a)?;
        let w = worker::Worker::new(a.handle().clone(), jobs, t);
        std::thread::Builder::new()
            .name("worker".into())
            .spawn(|| w.run())?;
        if !is_tray_only(std::env::args()) {
            a.state::<Desk>().tell(Job::Open(None));
        }
    }
    #[cfg(not(windows))]
    drop(jobs);
    Ok(())
}

#[cfg(windows)]
fn is_tray_only(l: impl IntoIterator<Item = String>) -> bool {
    for s in l {
        if s == startup::TRAY_ONLY {
            return true;
        }
    }
    false
}

#[cfg(windows)]
fn open_again(a: &AppHandle, args: Vec<String>, _cwd: String) {
    if !is_tray_only(args) {
        a.state::<Desk>().tell(Job::Open(None));
    }
}

fn stay_in_tray(_a: &AppHandle, e: RunEvent) {
    if let RunEvent::ExitRequested {
        code: None, api, ..
    } = e
    {
        api.prevent_exit();
    }
}

#[cfg(mobile)]
#[tauri::mobile_entry_point]
fn start_mobile() {
    if run().is_err() {
        std::process::exit(1);
    }
}
