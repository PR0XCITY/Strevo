use tauri_build::{try_build, AppManifest, Attributes};

const COMMANDS: &[&str] = &[
    "load_view",
    "pour_task",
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
    "load_panel",
    "load_nudge",
    "popup_ready",
    "open_main",
    "answer_nudge",
];

fn main() {
    println!("cargo:rerun-if-changed=../brand/tray");
    let a = Attributes::new().app_manifest(AppManifest::new().commands(COMMANDS));
    if let Err(e) = try_build(a) {
        println!("cargo:error={e:#}");
        std::process::exit(1);
    }
}
