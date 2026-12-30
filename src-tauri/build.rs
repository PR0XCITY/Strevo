use tauri_build::{try_build, AppManifest, Attributes};

const COMMANDS: &[&str] = &[
    "load_view",
    "pour_task",
    "skip_task",
    "bring_back_task",
    "edit_task",
    "set_task_state",
    "toggle_holiday",
    "run_day_as",
    "toggle_class",
    "toggle_paper",
    "add_task",
    "add_goal",
    "remove_added",
    "add_idea",
    "drop_idea",
    "set_enjoy",
    "set_rewards",
    "save_wish",
    "delete_wish",
    "move_wish",
    "pick_wish",
    "set_at_home",
    "set_weights_open",
    "set_workout_week",
    "finish_setup",
    "judge_deadline",
    "save_deadline",
    "close_deadline",
    "delete_deadline",
    "start_focus",
    "end_focus",
    "claim_reward",
    "end_reward",
    "save_review",
    "pick_file",
    "import_file",
    "export_file",
    "back_up_now",
    "data_status",
    "take_ask",
    "read_startup",
    "set_startup",
    "set_nudge_minutes",
    "open_notification_settings",
    "load_panel",
    "popup_ready",
    "open_main",
];

fn main() {
    println!("cargo:rerun-if-changed=../brand/tray");
    let a = Attributes::new().app_manifest(AppManifest::new().commands(COMMANDS));
    if let Err(e) = try_build(a) {
        println!("cargo:error={e:#}");
        std::process::exit(1);
    }
}
