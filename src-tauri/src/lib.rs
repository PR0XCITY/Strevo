#[cfg(desktop)]
mod claude;
mod commands;
mod connect;
mod files;
mod food;
mod jobs;
mod link;
mod log;
#[cfg(target_os = "android")]
mod phone;
#[cfg(windows)]
mod popups;
#[cfg(windows)]
mod startup;
mod state;
#[cfg(windows)]
mod system;
#[cfg(windows)]
mod tray;
#[cfg(desktop)]
mod update;
mod vault;
#[cfg(windows)]
mod worker;

#[cfg(windows)]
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
    #[cfg(target_os = "android")]
    {
        b = b.plugin(phone::plugin()).plugin(tauri_plugin_fs::init());
    }
    #[cfg(desktop)]
    {
        b = b
            .plugin(tauri_plugin_updater::Builder::new().build())
            .manage(update::Updates::default());
    }
    b.plugin(tauri_plugin_dialog::init())
        .manage(link::Link::default())
        .setup(prepare)
        .invoke_handler(tauri::generate_handler![
            commands::load_view,
            commands::pour_task,
            commands::skip_task,
            commands::bring_back_task,
            commands::edit_task,
            commands::set_task_state,
            commands::set_kind,
            commands::save_week,
            commands::remove_timetable,
            commands::put_back_timetable,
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
            commands::save_wish,
            commands::delete_wish,
            commands::move_wish,
            commands::pick_wish,
            commands::set_at_home,
            commands::set_weights_open,
            commands::set_workout_week,
            commands::save_weight,
            commands::delete_weight,
            commands::add_exercise,
            commands::rename_exercise,
            commands::move_exercise,
            commands::remove_exercise,
            commands::save_set,
            commands::delete_set,
            food::weigh_meal,
            food::save_food_log,
            food::save_meal,
            food::remove_meal,
            food::save_food,
            food::remove_food,
            food::save_target,
            food::set_food,
            food::set_food_place,
            food::answer_food,
            food::undo_food,
            food::check_food_text,
            food::pick_food_file,
            food::apply_food,
            food::read_food_text,
            food::export_food_text,
            food::read_food_format,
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
            commands::add_find,
            commands::park_find,
            commands::hide_find,
            commands::open_find_link,
            commands::answer_proposal,
            commands::open_page,
            commands::read_details,
            connect::count::read_count,
            connect::count::set_count,
            connect::count::take_count_question,
            #[cfg(desktop)]
            update::read_updates,
            #[cfg(desktop)]
            update::set_weekly_check,
            #[cfg(desktop)]
            update::check_updates,
            #[cfg(desktop)]
            update::install_update,
            connect::read_connections,
            connect::set_leetcode,
            #[cfg(desktop)]
            connect::folder::set_claude,
            #[cfg(desktop)]
            connect::folder::pick_inbox,
            #[cfg(desktop)]
            connect::folder::stop_inbox,
            files::pick_file,
            files::import_file,
            files::export_file,
            files::show_pack,
            files::export_pack,
            files::read_request,
            files::back_up_now,
            files::data_status,
            files::erase_everything,
            link::read_link,
            link::remove_device,
            #[cfg(desktop)]
            link::host::offer_pairing,
            #[cfg(desktop)]
            link::host::cancel_pairing,
            #[cfg(desktop)]
            link::host::answer_pairing,
            #[cfg(target_os = "android")]
            link::guest::read_frame,
            #[cfg(target_os = "android")]
            link::guest::ask_network,
            #[cfg(target_os = "android")]
            link::guest::join_code,
            #[cfg(target_os = "android")]
            link::guest::sync_now,
            #[cfg(target_os = "android")]
            link::guest::set_address,
            #[cfg(target_os = "android")]
            phone::read_phone,
            #[cfg(target_os = "android")]
            phone::set_phone,
            #[cfg(target_os = "android")]
            phone::ask_notifications,
            #[cfg(target_os = "android")]
            phone::leave_app,
            #[cfg(windows)]
            startup::take_ask,
            #[cfg(windows)]
            startup::read_startup,
            #[cfg(windows)]
            startup::set_startup,
            #[cfg(windows)]
            startup::set_nudge_minutes,
            #[cfg(windows)]
            startup::open_notification_settings,
            #[cfg(windows)]
            startup::load_panel,
            #[cfg(windows)]
            startup::popup_ready,
            #[cfg(windows)]
            startup::open_main,
        ])
        .build(tauri::generate_context!())?
        .run(watch_exit);
    Ok(())
}

fn prepare(a: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let (line, jobs) = channel();
    let p = a.path();
    let d = state::data_folder(p.app_data_dir()?);
    let l = state::log_folder(p.app_log_dir()?);
    a.manage(Desk::new(d, l, line));
    let (bell, rings) = channel();
    a.manage(connect::Connections::new(bell));
    let h = a.handle().clone();
    std::thread::Builder::new()
        .name("connections".into())
        .spawn(move || connect::work(&h, &rings))?;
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
    #[cfg(desktop)]
    {
        let h = a.handle().clone();
        std::thread::spawn(move || link::host::refresh(&h));
    }
    #[cfg(target_os = "android")]
    {
        let h = a.handle().clone();
        std::thread::spawn(move || link::guest::work(&h, &jobs));
        if let Some(w) = a.config().app.windows.first().cloned() {
            tauri::WebviewWindowBuilder::from_config(a, &w)?.build()?;
        }
    }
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

fn watch_exit(_a: &AppHandle, e: RunEvent) {
    match e {
        #[cfg(desktop)]
        RunEvent::ExitRequested {
            code: None, api, ..
        } => api.prevent_exit(),
        #[cfg(windows)]
        RunEvent::Exit => {
            let _ = system::toast::clear(_a);
        }
        _ => {}
    }
}

#[cfg(mobile)]
#[tauri::mobile_entry_point]
fn start_mobile() {
    if run().is_err() {
        std::process::exit(1);
    }
}
