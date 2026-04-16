// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use pixel_drawer_common::{Canvas, Layer, PixelColor};
use std::fs::File;
use std::io::{BufReader, BufWriter};
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem, Submenu},
    Emitter,
};
use image::{Rgba, RgbaImage};
use rand::Rng;

#[tauri::command]
fn is_macos() -> bool {
    cfg!(target_os = "macos")
}

/// Simple color quantization by rounding RGB values
fn quantize_colors_simple(img: &RgbaImage, bits_per_channel: u8) -> RgbaImage {
    let mut new_img = RgbaImage::new(img.width(), img.height());
    let shift = 8 - bits_per_channel;
    
    for (x, y, pixel) in img.enumerate_pixels() {
        if pixel[3] == 0 {
            new_img.put_pixel(x, y, Rgba([0, 0, 0, 0]));
            continue;
        }
        let r = (pixel[0] >> shift) << shift;
        let g = (pixel[1] >> shift) << shift;
        let b = (pixel[2] >> shift) << shift;
        new_img.put_pixel(x, y, Rgba([r, g, b, 255]));
    }
    new_img
}

fn apply_pixel_processing(
    img: image::DynamicImage,
    target_w: u32,
    target_h: u32,
) -> Vec<PixelColor> {
    let resized = img.resize_exact(target_w, target_h, image::imageops::FilterType::Nearest);
    let rgba = resized.to_rgba8();
    let quantized = quantize_colors_simple(&rgba, 2); 

    quantized.pixels().map(|p| PixelColor {
        r: p[0], g: p[1], b: p[2], a: p[3],
    }).collect()
}

#[tauri::command]
async fn download_ai_models(_app: tauri::AppHandle) -> Result<(), String> {
    // Now using API, no need to download models.
    Ok(())
}

#[tauri::command]
async fn generate_pixel_art(
    app: tauri::AppHandle,
    prompt: String,
    target_width: u32,
    target_height: u32,
    pixel_scale: u32,
    api_key: String,
) -> Result<Canvas, String> {
    let app_clone = app.clone();
    let prompt_clone = prompt.clone();

    let canvas = tauri::async_runtime::spawn_blocking(move || -> Result<Canvas, String> {
        let _ = app_clone.emit("generation-progress", 10);

        let image_bytes = if !api_key.is_empty() {
            // --- 1. Google Gemini 2.0 Flash API ---
            let _ = app_clone.emit("generation-progress", 20);
            
            let client = reqwest::blocking::Client::builder()
                .timeout(std::time::Duration::from_secs(90))
                .build()
                .map_err(|e| format!("Failed to build HTTP client: {}", e))?;

            let url = format!(
                "https://generativelanguage.googleapis.com/v1beta/models/gemini-3.1-flash-image-preview:generateContent?key={}",
                api_key
            );

            let body = serde_json::json!({
                "contents": [{
                    "parts": [{ "text": prompt_clone }]
                }],
                "generationConfig": {
                    "responseModalities": ["TEXT", "IMAGE"]
                }
            });

            let res = client.post(&url)
                .json(&body)
                .send()
                .map_err(|e| format!("Gemini API connection error: {}", e))?;

            if !res.status().is_success() {
                let status = res.status();
                let err_text = res.text().unwrap_or_default();
                return Err(format!("Gemini API error ({}): {}", status, err_text));
            }

            let json: serde_json::Value = res.json().map_err(|e| format!("Failed to parse Gemini response: {}", e))?;
            
            // Extract image data from parts
            let mut found_image = None;
            if let Some(candidates) = json["candidates"].as_array() {
                if let Some(parts) = candidates[0]["content"]["parts"].as_array() {
                    for part in parts {
                        if let Some(inline_data) = part["inlineData"].as_object() {
                            if let Some(base64_data) = inline_data["data"].as_str() {
                                use base64::{Engine as _, engine::general_purpose};
                                let bytes = general_purpose::STANDARD.decode(base64_data)
                                    .map_err(|e| format!("Failed to decode base64 image: {}", e))?;
                                found_image = Some(bytes);
                                break;
                            }
                        }
                    }
                }
            }
            
            found_image.ok_or_else(|| "Gemini API did not return an image. Make sure your prompt describes an image.".to_string())?
        } else {
            // --- 2. Fallback to Pollinations API ---
            let seed: u32 = rand::random();
            let encoded_prompt = urlencoding::encode(&prompt_clone);
            let url = format!(
                "https://image.pollinations.ai/prompt/{}?width=512&height=512&seed={}&nologo=true",
                encoded_prompt, seed
            );

            let client = reqwest::blocking::Client::builder()
                .user_agent("PixelDrawer/1.0")
                .timeout(std::time::Duration::from_secs(60))
                .build()
                .map_err(|e| format!("Failed to build HTTP client: {}", e))?;

            let mut response_data = None;
            let mut retry_count = 0;
            let max_retries = 2;

            while retry_count <= max_retries {
                let res = client.get(&url).send();
                match res {
                    Ok(r) if r.status().is_success() => {
                        let bytes = r.bytes().map_err(|e| format!("Failed to read image bytes: {}", e))?;
                        response_data = Some(bytes.to_vec());
                        break;
                    }
                    Ok(r) if r.status().as_u16() == 429 => {
                        if retry_count < max_retries {
                            std::thread::sleep(std::time::Duration::from_secs(5));
                            retry_count += 1;
                            continue;
                        }
                        return Err("Pollinations 頻率過高 (429)，請稍等。建議在 Settings 綁定 Gemini API Key。".to_string());
                    }
                    Ok(r) => return Err(format!("AI 服務回傳錯誤: {}", r.status())),
                    Err(e) => {
                        if retry_count < max_retries {
                            std::thread::sleep(std::time::Duration::from_secs(2));
                            retry_count += 1;
                            continue;
                        }
                        return Err(format!("網路連線失敗: {}", e));
                    }
                }
            }
            response_data.ok_or_else(|| "Failed to get image data".to_string())?
        };

        let _ = app_clone.emit("generation-progress", 70);
        
        // 2. Load the fetched image
        let img = image::load_from_memory(&image_bytes).map_err(|e| format!("圖片解析失敗: {}", e))?;

        let _ = app_clone.emit("generation-progress", 80);

        // 3. Pixel Processing (Resize and quantize)
        let processed_pixels = apply_pixel_processing(
            img,
            target_width,
            target_height,
        );

        let mut rng = rand::thread_rng();
        let canvas_result = Canvas {
            width: target_width as usize,
            height: target_height as usize,
            pixel_scale: pixel_scale as usize,
            layers: vec![Layer {
                id: format!("ai-layer-{}", rng.gen::<u32>()),
                name: format!("AI: {}", prompt_clone),
                visible: true,
                locked: false,
                pixels: processed_pixels,
            }],
        };

        let _ = app_clone.emit("generation-progress", 100);
        Ok(canvas_result)
    })
    .await
    .map_err(|e| format!("Task panicked: {}", e))??;

    Ok(canvas)
}

#[tauri::command]
fn open_file() -> Result<Canvas, String> {
    if let Some(path) = rfd::FileDialog::new().add_filter("Pixel Drawer", &["pdr"]).pick_file() {
        let file = File::open(&path).map_err(|e| e.to_string())?;
        let reader = BufReader::new(file);
        let canvas: Canvas = serde_json::from_reader(reader).map_err(|e| e.to_string())?;
        Ok(canvas)
    } else { Err("No file selected".to_string()) }
}

#[tauri::command]
fn save_file(canvas: Canvas) -> Result<String, String> {
    if let Some(path) = rfd::FileDialog::new().add_filter("Pixel Drawer", &["pdr"]).save_file() {
        let file = File::create(&path).map_err(|e| e.to_string())?;
        let writer = BufWriter::new(file);
        serde_json::to_writer(writer, &canvas).map_err(|e| e.to_string())?;
        Ok(path.to_string_lossy().to_string())
    } else { Err("Save cancelled".to_string()) }
}

#[tauri::command]
fn export_image(canvas: Canvas) -> Result<String, String> {
    if let Some(path) = rfd::FileDialog::new().add_filter("PNG Image", &["png"]).save_file() {
        let scale = canvas.pixel_scale.max(1) as u32;
        let out_width = canvas.width as u32 * scale;
        let out_height = canvas.height as u32 * scale;
        let mut img: image::RgbaImage = image::ImageBuffer::new(out_width, out_height);
        for y in 0..canvas.height {
            for x in 0..canvas.width {
                if let Some(c) = canvas.get_composited_pixel(x, y) {
                    let rgba_pixel: image::Rgba<u8> = c.into();
                    for sy in 0..scale {
                        for sx in 0..scale { img.put_pixel(x as u32 * scale + sx, y as u32 * scale + sy, rgba_pixel); }
                    }
                }
            }
        }
        img.save(&path).map_err(|e| e.to_string())?;
        Ok(path.to_string_lossy().to_string())
    } else { Err("Export cancelled".to_string()) }
}

#[tauri::command]
fn import_image(target_width: u32, target_height: u32, pixel_scale: u32) -> Result<Canvas, String> {
    if let Some(path) = rfd::FileDialog::new().add_filter("Images", &["png", "jpg", "jpeg", "webp"]).pick_file() {
        let img = image::open(&path).map_err(|e| e.to_string())?;
        let resized = img.resize_exact(target_width, target_height, image::imageops::FilterType::Triangle);
        let rgba = resized.to_rgba8();
        let mut pixels = Vec::with_capacity((target_width * target_height) as usize);
        for pixel in rgba.pixels() {
            pixels.push(pixel_drawer_common::PixelColor { r: pixel[0], g: pixel[1], b: pixel[2], a: pixel[3] });
        }
        let canvas = Canvas {
            width: target_width as usize,
            height: target_height as usize,
            pixel_scale: pixel_scale as usize,
            layers: vec![pixel_drawer_common::Layer {
                id: "imported-layer".to_string(),
                name: "Imported Image".to_string(),
                visible: true,
                locked: false,
                pixels,
            }],
        };
        Ok(canvas)
    } else { Err("No file selected".to_string()) }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            #[cfg(target_os = "macos")]
            {
                let app_menu = Submenu::with_items(app, "Pixel Drawer", true, &[
                    &PredefinedMenuItem::about(app, None, None)?,
                    &PredefinedMenuItem::separator(app)?,
                    &PredefinedMenuItem::services(app, None)?,
                    &PredefinedMenuItem::separator(app)?,
                    &PredefinedMenuItem::hide(app, None)?,
                    &PredefinedMenuItem::hide_others(app, None)?,
                    &PredefinedMenuItem::show_all(app, None)?,
                    &PredefinedMenuItem::separator(app)?,
                    &PredefinedMenuItem::quit(app, None)?,
                ])?;
                let new_i = MenuItem::with_id(app, "new", "New...", true, Some("Cmd+N"))?;
                let open_i = MenuItem::with_id(app, "open", "Open...", true, Some("Cmd+O"))?;
                let text_to_pixel_i = MenuItem::with_id(app, "text-to-pixel", "Text to Pixel Art...", true, Some("Cmd+Shift+T"))?;
                let import_i = MenuItem::with_id(app, "import", "Import Image as Pixel Art...", true, None::<&str>)?;
                let save_i = MenuItem::with_id(app, "save", "Save", true, Some("Cmd+S"))?;
                let resize_i = MenuItem::with_id(app, "resize", "Canvas Size...", true, None::<&str>)?;
                let export_i = MenuItem::with_id(app, "export", "Export PNG...", true, Some("Cmd+E"))?;
                let settings_i = MenuItem::with_id(app, "settings", "Settings...", true, Some("Cmd+,"))?;
                let file_menu = Submenu::with_items(app, "File", true, &[
                    &new_i, &open_i, &text_to_pixel_i, &import_i, &PredefinedMenuItem::separator(app)?, &save_i, &PredefinedMenuItem::separator(app)?, &resize_i, &PredefinedMenuItem::separator(app)?, &export_i, &PredefinedMenuItem::separator(app)?, &settings_i,
                ])?;
                let undo_i = MenuItem::with_id(app, "undo", "Undo", true, Some("Cmd+Z"))?;
                let redo_i = MenuItem::with_id(app, "redo", "Redo", true, Some("Shift+Cmd+Z"))?;
                let edit_menu = Submenu::with_items(app, "Edit", true, &[
                    &undo_i, &redo_i, &PredefinedMenuItem::separator(app)?, &PredefinedMenuItem::cut(app, None)?, &PredefinedMenuItem::copy(app, None)?, &PredefinedMenuItem::paste(app, None)?, &PredefinedMenuItem::select_all(app, None)?,
                ])?;
                let menu = Menu::with_items(app, &[&app_menu, &file_menu, &edit_menu])?;
                app.set_menu(menu)?;
                let handle = app.handle().clone();
                app.on_menu_event(move |_app, event| match event.id().as_ref() {
                    "new" => { let _ = handle.emit("menu-new", ()); }
                    "open" => { let _ = handle.emit("menu-open", ()); }
                    "text-to-pixel" => { let _ = handle.emit("menu-text-to-pixel", ()); }
                    "import" => { let _ = handle.emit("menu-import", ()); }
                    "save" => { let _ = handle.emit("menu-save", ()); }
                    "resize" => { let _ = handle.emit("menu-resize", ()); }
                    "export" => { let _ = handle.emit("menu-export", ()); }
                    "settings" => { let _ = handle.emit("menu-settings", ()); }
                    "undo" => { let _ = handle.emit("menu-undo", ()); }
                    "redo" => { let _ = handle.emit("menu-redo", ()); }
                    _ => {}
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            open_file, save_file, export_image, import_image, generate_pixel_art, download_ai_models, is_macos
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
