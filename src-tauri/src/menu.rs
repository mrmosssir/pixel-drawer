use tauri::{App, Emitter};

#[cfg(target_os = "macos")]
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};

pub fn setup_menu(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "macos")]
    {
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

        let new_i = MenuItem::with_id(app, "new", "New...", true, Some("Cmd+N"))?;
        let open_i = MenuItem::with_id(app, "open", "Open...", true, Some("Cmd+O"))?;
        let text_to_pixel_i = MenuItem::with_id(app, "text-to-pixel", "AI Text to Pixel Art...", true, Some("Cmd+Shift+T"))?;
        let import_i = MenuItem::with_id(app, "import", "Import Image...", true, None::<&str>)?;
        let save_i = MenuItem::with_id(app, "save", "Save", true, Some("Cmd+S"))?;
        let save_as_i = MenuItem::with_id(app, "save-as", "Save As...", true, Some("Shift+Cmd+S"))?;
        let resize_i = MenuItem::with_id(app, "resize", "Canvas Size...", true, None::<&str>)?;
        let export_i = MenuItem::with_id(app, "export", "Export PNG...", true, Some("Cmd+E"))?;

        let file_menu = Submenu::with_items(
            app,
            "File",
            true,
            &[
                &new_i,
                &open_i,
                &PredefinedMenuItem::separator(app)?,
                &text_to_pixel_i,
                &import_i,
                &PredefinedMenuItem::separator(app)?,
                &save_i,
                &save_as_i,
                &PredefinedMenuItem::separator(app)?,
                &resize_i,
                &PredefinedMenuItem::separator(app)?,
                &export_i,
            ],
        )?;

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

        let models_i = MenuItem::with_id(app, "models", "AI Models & Settings...", true, Some("Cmd+,"))?;
        let settings_menu = Submenu::with_items(app, "Settings", true, &[&models_i])?;

        let menu = Menu::with_items(app, &[&app_menu, &file_menu, &edit_menu, &settings_menu])?;
        app.set_menu(menu)?;

        let handle = app.handle().clone();
        app.on_menu_event(move |_app, event| {
            let event_name = match event.id().as_ref() {
                "new" => Some("menu-new"),
                "open" => Some("menu-open"),
                "text-to-pixel" => Some("menu-text-to-pixel"),
                "import" => Some("menu-import"),
                "save" => Some("menu-save"),
                "save-as" => Some("menu-save-as"),
                "resize" => Some("menu-resize"),
                "export" => Some("menu-export"),
                "models" => Some("menu-models"),
                "undo" => Some("menu-undo"),
                "redo" => Some("menu-redo"),
                _ => None,
            };
            if let Some(name) = event_name {
                let _ = handle.emit(name, ());
            }
        });
    }

    #[cfg(not(target_os = "macos"))]
    let _ = app;

    Ok(())
}
