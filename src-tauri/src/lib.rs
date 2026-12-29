mod commands;
mod files;
mod log;
mod state;

use state::Desk;
use tauri::{AppHandle, Manager};

pub fn run() -> tauri::Result<()> {
    let mut b = tauri::Builder::default();
    #[cfg(desktop)]
    {
        b = b.plugin(tauri_plugin_single_instance::init(focus_window));
    }
    b = b.plugin(tauri_plugin_dialog::init());
    b.setup(prepare)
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
        ])
        .run(tauri::generate_context!())
}

fn prepare(a: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let p = a.path();
    let d = state::data_folder(p.app_data_dir()?);
    a.manage(Desk::new(d, p.app_log_dir()?));
    Ok(())
}

#[cfg(desktop)]
fn focus_window(a: &AppHandle, _args: Vec<String>, _cwd: String) {
    if let Some(w) = a.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

#[cfg(mobile)]
#[tauri::mobile_entry_point]
fn start_mobile() {
    if run().is_err() {
        std::process::exit(1);
    }
}
