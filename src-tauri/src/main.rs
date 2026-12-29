#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if strevo_lib::run().is_err() {
        std::process::exit(1);
    }
}
