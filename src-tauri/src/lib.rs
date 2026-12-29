pub fn run() -> tauri::Result<()> {
    tauri::Builder::default().run(tauri::generate_context!())
}

#[cfg(mobile)]
#[tauri::mobile_entry_point]
fn start_mobile() {
    if run().is_err() {
        std::process::exit(1);
    }
}
