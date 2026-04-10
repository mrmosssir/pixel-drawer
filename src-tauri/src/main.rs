// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::fs::File;
use std::io::{BufReader, BufWriter};
use pixel_drawer_common::{Canvas};
use tauri::{
    menu::{Menu, MenuItem, Submenu, PredefinedMenuItem},
    Emitter,
};

#[tauri::command]
fn is_macos() -> bool {
    cfg!(target_os = "macos")
}

#[tauri::command]
fn open_file() -> Result<Canvas, String> {
    if let Some(path) = rfd::FileDialog::new()
        .add_filter("Pixel Drawer", &["pdr"])
        .pick_file() 
    {
        let file = File::open(&path).map_err(|e| e.to_string())?;
        let reader = BufReader::new(file);
        let canvas: Canvas = serde_json::from_reader(reader).map_err(|e| e.to_string())?;
        Ok(canvas)
    } else {
        Err("No file selected".to_string())
    }
}

#[tauri::command]
fn save_file(canvas: Canvas) -> Result<String, String> {
    if let Some(path) = rfd::FileDialog::new()
        .add_filter("Pixel Drawer", &["pdr"])
        .save_file() 
    {
        let file = File::create(&path).map_err(|e| e.to_string())?;
        let writer = BufWriter::new(file);
        serde_json::to_writer(writer, &canvas).map_err(|e| e.to_string())?;
        Ok(path.to_string_lossy().to_string())
    } else {
        Err("Save cancelled".to_string())
    }
}

#[tauri::command]
fn export_image(canvas: Canvas) -> Result<String, String> {
    if let Some(path) = rfd::FileDialog::new()
        .add_filter("PNG Image", &["png"])
        .save_file() 
    {
        let mut img: image::RgbaImage = image::ImageBuffer::new(canvas.width as u32, canvas.height as u32);
        for (x, y, pixel) in img.enumerate_pixels_mut() {
            if let Some(c) = canvas.get_composited_pixel(x as usize, y as usize) {
                *pixel = c.into();
            }
        }
        img.save(&path).map_err(|e| e.to_string())?;
        Ok(path.to_string_lossy().to_string())
    } else {
        Err("Export cancelled".to_string())
    }
}

#[tauri::command]
fn import_image(target_width: u32, target_height: u32) -> Result<Canvas, String> {
    if let Some(path) = rfd::FileDialog::new()
        .add_filter("Images", &["png", "jpg", "jpeg", "webp"])
        .pick_file() 
    {
        let img = image::open(&path).map_err(|e| e.to_string())?;
        // Use Triangle or Lanczos3 for better downscaling quality (preserving detail)
        let resized = img.resize_exact(target_width, target_height, image::imageops::FilterType::Triangle);
        let rgba = resized.to_rgba8();
        
        let mut pixels = Vec::with_capacity((target_width * target_height) as usize);
        for pixel in rgba.pixels() {
            pixels.push(pixel_drawer_common::PixelColor {
                r: pixel[0],
                g: pixel[1],
                b: pixel[2],
                a: pixel[3],
            });
        }

        let canvas = Canvas {
            width: target_width as usize,
            height: target_height as usize,
            layers: vec![pixel_drawer_common::Layer {
                id: "imported-layer".to_string(),
                name: "Imported Image".to_string(),
                visible: true,
                locked: false,
                pixels,
            }],
        };
        Ok(canvas)
    } else {
        Err("No file selected".to_string())
    }
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            #[cfg(target_os = "macos")]
            {
                // 1. App Menu (Standard macOS)
                let app_menu = Submenu::with_items(
                    app,
                    "Pixel Drawer",
                    true,
                    &[
                        &PredefinedMenuItem::about(app, None, None)?,
                        &PredefinedMenuItem::separator(app)?,
                        &PredefinedMenuItem::services(app, None)?,
                        &PredefinedMenuItem::separator(app)?,
                        &PredefinedMenuItem::hide(app, None)?,
                        &PredefinedMenuItem::hide_others(app, None)?,
                        &PredefinedMenuItem::show_all(app, None)?,
                        &PredefinedMenuItem::separator(app)?,
                        &PredefinedMenuItem::quit(app, None)?,
                    ],
                )?;

                // 2. File Menu
                let open_i = MenuItem::with_id(app, "open", "Open...", true, Some("Cmd+O"))?;
                let import_i = MenuItem::with_id(app, "import", "Import Image as Pixel Art...", true, None::<&str>)?;
                let save_i = MenuItem::with_id(app, "save", "Save", true, Some("Cmd+S"))?;
                let resize_i = MenuItem::with_id(app, "resize", "Canvas Size...", true, None::<&str>)?;
                let export_i = MenuItem::with_id(app, "export", "Export PNG...", true, Some("Cmd+E"))?;
                
                let file_menu = Submenu::with_items(
                    app,
                    "File",
                    true,
                    &[
                        &open_i, 
                        &import_i,
                        &PredefinedMenuItem::separator(app)?,
                        &save_i, 
                        &PredefinedMenuItem::separator(app)?,
                        &resize_i, 
                        &PredefinedMenuItem::separator(app)?,
                        &export_i
                    ],
                )?;

                // 3. Edit Menu
                let undo_i = MenuItem::with_id(app, "undo", "Undo", true, Some("Cmd+Z"))?;
                let redo_i = MenuItem::with_id(app, "redo", "Redo", true, Some("Shift+Cmd+Z"))?;
                
                let edit_menu = Submenu::with_items(
                    app,
                    "Edit",
                    true,
                    &[
                        &undo_i,
                        &redo_i,
                        &PredefinedMenuItem::separator(app)?,
                        &PredefinedMenuItem::cut(app, None)?,
                        &PredefinedMenuItem::copy(app, None)?,
                        &PredefinedMenuItem::paste(app, None)?,
                        &PredefinedMenuItem::select_all(app, None)?,
                    ],
                )?;

                let menu = Menu::with_items(app, &[&app_menu, &file_menu, &edit_menu])?;
                app.set_menu(menu)?;

                let handle = app.handle().clone();
                app.on_menu_event(move |_app, event| {
                    match event.id().as_ref() {
                        "open" => { let _ = handle.emit("menu-open", ()); }
                        "import" => { let _ = handle.emit("menu-import", ()); }
                        "save" => { let _ = handle.emit("menu-save", ()); }
                        "resize" => { let _ = handle.emit("menu-resize", ()); }
                        "export" => { let _ = handle.emit("menu-export", ()); }
                        "undo" => { let _ = handle.emit("menu-undo", ()); }
                        "redo" => { let _ = handle.emit("menu-redo", ()); }
                        _ => {}
                    }
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            open_file,
            save_file,
            export_image,
            import_image,
            is_macos
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
