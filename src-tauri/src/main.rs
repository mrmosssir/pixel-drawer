// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ai;
mod imaging;
mod io;
mod menu;
mod models;

#[tauri::command]
fn is_macos() -> bool {
    cfg!(target_os = "macos")
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            menu::setup_menu(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            is_macos,
            io::read_project_file,
            io::write_project_file,
            io::export_png,
            io::read_image_base64,
            io::import_image_file,
            imaging::process_raw_sprites,
            ai::ai_generate_raw_sprites,
            ai::ai_generate_4way_from_image,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
