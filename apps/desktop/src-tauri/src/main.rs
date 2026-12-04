#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use ag_desktop::{default_desktop_db_path, DesktopState};

fn main() {
    let db_path = default_desktop_db_path();
    if let Err(err) = DesktopState::open_offline(&db_path) {
        eprintln!("ag-desktop failed to initialize offline catalog: {err}");
        std::process::exit(1);
    }
}
