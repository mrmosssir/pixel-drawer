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

/// Sharp color quantization and alpha thresholding for pixel art
fn quantize_colors_simple(img: &RgbaImage, bits_per_channel: u8) -> RgbaImage {
    let mut new_img = RgbaImage::new(img.width(), img.height());
    let shift = 8 - bits_per_channel;
    
    for (x, y, pixel) in img.enumerate_pixels() {
        // Alpha thresholding: if alpha is less than 128, make it fully transparent.
        // Otherwise, make it fully opaque to avoid "blurry" edges.
        if pixel[3] < 128 {
            new_img.put_pixel(x, y, Rgba([0, 0, 0, 0]));
            continue;
        }
        
        // Snap RGB values to the nearest quantized level
        let r = (pixel[0] >> shift) << shift;
        let g = (pixel[1] >> shift) << shift;
        let b = (pixel[2] >> shift) << shift;
        
        new_img.put_pixel(x, y, Rgba([r, g, b, 255]));
    }
    new_img
}

/// Finds the bounding box of non-transparent pixels.
fn get_content_bbox(img: &RgbaImage) -> (u32, u32, u32, u32) {
    let (w, h) = img.dimensions();
    let mut min_x = w;
    let mut max_x = 0;
    let mut min_y = h;
    let mut max_y = 0;
    let mut found = false;

    for (x, y, p) in img.enumerate_pixels() {
        // Now we only care about non-transparent pixels
        if p[3] > 0 {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
            found = true;
        }
    }

    if !found { return (0, 0, w, h); }
    (min_x, min_y, max_x - min_x + 1, max_y - min_y + 1)
}

fn apply_pixel_processing(
    img: image::DynamicImage,
    target_w: u32,
    target_h: u32,
) -> Vec<PixelColor> {
    // Crucial: Use Nearest filter throughout for sharp edges
    let resized = img.resize_exact(target_w, target_h, image::imageops::FilterType::Nearest);
    let rgba = resized.to_rgba8();
    
    // Low bits_per_channel (2 or 3) helps "chunkify" colors
    let quantized = quantize_colors_simple(&rgba, 3); 

    quantized.pixels().map(|p| PixelColor {
        r: p[0], g: p[1], b: p[2], a: p[3],
    }).collect()
}

#[tauri::command]
async fn download_ai_models(_app: tauri::AppHandle) -> Result<(), String> {
    // Now using API, no need to download models.
    Ok(())
}

/// Aggressive background removal for AI-generated sprite sheets.
/// It uses multiple seeds and a wider color tolerance to ensure 'gutters' between characters are cleared.
fn make_background_transparent(img: &mut RgbaImage) {
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 { return; }

    let mut visited = vec![vec![false; h as usize]; w as usize];
    let mut queue = std::collections::VecDeque::new();

    // 1. Add seeds from ALL edges to ensure background is caught
    for x in 0..w {
        for y in [0, h - 1] {
            if !visited[x as usize][y as usize] {
                let p = img.get_pixel(x, y);
                if p[0] > 220 && p[1] > 220 && p[2] > 220 {
                    queue.push_back((x, y));
                    visited[x as usize][y as usize] = true;
                }
            }
        }
    }
    for y in 0..h {
        for x in [0, w - 1] {
            if !visited[x as usize][y as usize] {
                let p = img.get_pixel(x, y);
                if p[0] > 220 && p[1] > 220 && p[2] > 220 {
                    queue.push_back((x, y));
                    visited[x as usize][y as usize] = true;
                }
            }
        }
    }

    // 2. Flood fill with a more relaxed threshold (210) to catch shadows/gradients
    while let Some((cx, cy)) = queue.pop_front() {
        img.put_pixel(cx, cy, Rgba([0, 0, 0, 0]));

        let neighbors = [
            (cx as i32 + 1, cy as i32), (cx as i32 - 1, cy as i32),
            (cx as i32, cy as i32 + 1), (cx as i32, cy as i32 - 1)
        ];

        for (nx, ny) in neighbors {
            if nx >= 0 && nx < w as i32 && ny >= 0 && ny < h as i32 {
                let ux = nx as u32;
                let uy = ny as u32;
                if !visited[ux as usize][uy as usize] {
                    let p = img.get_pixel(ux, uy);
                    // AI background is usually light. 210 is safe for sprites.
                    if p[0] > 210 && p[1] > 210 && p[2] > 210 {
                        visited[ux as usize][uy as usize] = true;
                        queue.push_back((ux, uy));
                    }
                }
            }
        }
    }

    // 3. Vertical Gutter Clearing - SAFER SEPARATION
    // If a column is VERY light/transparent, wipe it. 
    // We use a higher threshold (90%) to avoid cutting legs that might be close to gutters.
    for x in 0..w {
        let mut empty_or_white = 0;
        for y in 0..h {
            let p = img.get_pixel(x, y);
            if p[3] == 0 || (p[0] > 220 && p[1] > 220 && p[2] > 220) {
                empty_or_white += 1;
            }
        }
        if empty_or_white > (h * 90 / 100) {
            for y in 0..h {
                img.put_pixel(x, y, Rgba([0, 0, 0, 0]));
            }
        }
    }

    // 4. Final Pass: pure absolute white removal
    for y in 0..h {
        for x in 0..w {
            let p = img.get_pixel(x, y);
            if p[3] > 0 && p[0] > 245 && p[1] > 245 && p[2] > 245 {
                img.put_pixel(x, y, Rgba([0, 0, 0, 0]));
            }
        }
    }
}

/// Extracts objects by finding the total content area and slicing it into 3 vertical columns.
/// This is more robust against overlapping sprites than connected component detection.
fn find_and_extract_objects(img: &RgbaImage) -> Vec<RgbaImage> {
    let (w, h) = img.dimensions();
    
    // 1. Find the global bounding box of all non-transparent content
    let (min_x, min_y, bw, bh) = get_content_bbox(img);
    if bw < 50 || bh < 50 { return vec![]; } // Too small, likely noise

    // 2. Forced Spatial Slicing: Divide the content area into 3 equal columns
    let col_w = bw / 3;
    let mut results = Vec::new();

    for i in 0..3 {
        let start_x = min_x + i * col_w;
        // The last column takes all remaining pixels to avoid rounding issues
        let end_x = if i == 2 { min_x + bw } else { start_x + col_w };
        let actual_w = end_x - start_x;

        let mut col_img = RgbaImage::new(actual_w, bh);
        for py in 0..bh {
            for px in 0..actual_w {
                let src_x = start_x + px;
                let src_y = min_y + py;
                if src_x < w && src_y < h {
                    col_img.put_pixel(px, py, *img.get_pixel(src_x, src_y));
                }
            }
        }
        results.push(col_img);
    }

    results
}

#[tauri::command]
async fn generate_pixel_art(
    app: tauri::AppHandle,
    prompt: String,
    target_width: u32,
    target_height: u32,
    pixel_scale: u32,
    engine: String,
    api_key: String,
    multi_angle: bool,
) -> Result<Canvas, String> {
    let app_clone = app.clone();
    let mut final_prompt = prompt.clone();
    
    // Enhance prompt if multi-angle is requested
    if multi_angle {
        final_prompt = format!(
            "A triptych of 3 separate vertical panels showing 3 different angles of a {}. \
            Panel 1: side profile view. Panel 2: front facing view. Panel 3: back facing view. \
            Consistent character design, identical height, full body. \
            Pure solid white background, high contrast, NO extra characters, NO clutter.",
            prompt
        );
    }

    let canvas = tauri::async_runtime::spawn_blocking(move || -> Result<Canvas, String> {
        let _ = app_clone.emit("generation-progress", 10);

        let trimmed_key = api_key.trim();
        let image_bytes = if engine == "huggingface" {
            // --- 3. Hugging Face Router API (fal-ai/qwen-image) ---
            let _ = app_clone.emit("generation-progress", 20);
            let client = reqwest::blocking::Client::builder()
                .timeout(std::time::Duration::from_secs(90))
                .build()
                .map_err(|e| format!("Failed to build HTTP client: {}", e))?;

            // Use the fal-ai Qwen-Image Router URL
            let url = "https://router.huggingface.co/fal-ai/fal-ai/qwen-image?_subdomain=queue";
            
            let body = serde_json::json!({ 
                "prompt": final_prompt
            });

            let res = client.post(url)
                .header("Authorization", format!("Bearer {}", trimmed_key))
                .json(&body)
                .send()
                .map_err(|e| format!("Hugging Face API connection error: {}", e))?;

            if !res.status().is_success() {
                let status = res.status();
                let err_body = res.text().unwrap_or_else(|_| "Unknown error".to_string());
                return Err(format!("HF Router API (Qwen) error ({}): {}", status, err_body));
            }

            let status = res.status();
            let content_type = res.headers().get("content-type")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .to_string();

            let res_bytes = res.bytes().map(|b| b.to_vec()).map_err(|e| format!("Failed to read HF response: {}", e))?;
            
            // --- DEBUG: Log to console for dev to see ---
            println!("[HF Debug] Status: {}, Content-Type: {}", status, content_type);
            if res_bytes.len() < 500 {
                if let Ok(text) = std::str::from_utf8(&res_bytes) {
                    println!("[HF Debug] Body: {}", text);
                }
            }

            let mut final_bytes = res_bytes.clone();
            
            // If it's JSON or not an image content type, try to parse it
            if content_type.contains("application/json") || res_bytes.starts_with(b"{") {
                if let Ok(mut json) = serde_json::from_slice::<serde_json::Value>(&res_bytes) {
                    // --- 1. Handle Queue / Polling Logic ---
                    if json["status"] == "IN_QUEUE" || json["status"] == "IN_PROGRESS" {
                        if let Some(status_url_raw) = json["status_url"].as_str() {
                            let status_url = status_url_raw.to_string(); // Clone to owned String to release borrow
                            println!("[HF Debug] Request in queue. Polling: {}", status_url);
                            let mut completed = false;
                            let mut retry_count = 0;
                            let max_retries = 30; // Max 60 seconds (30 * 2s)

                            while !completed && retry_count < max_retries {
                                std::thread::sleep(std::time::Duration::from_secs(2));
                                let poll_res = client.get(&status_url)
                                    .header("Authorization", format!("Bearer {}", api_key.trim()))
                                    .send()
                                    .map_err(|e| format!("Polling error: {}", e))?;
                                
                                if let Ok(poll_json) = poll_res.json::<serde_json::Value>() {
                                    json = poll_json;
                                    if json["status"] == "COMPLETED" {
                                        completed = true;
                                        println!("[HF Debug] Request completed!");
                                    } else {
                                        println!("[HF Debug] Still in queue... ({})", json["status"]);
                                    }
                                }
                                retry_count += 1;
                            }
                            if !completed {
                                return Err("AI generation timed out in queue.".to_string());
                            }
                        }
                    }

                    // --- 2. Extract URL from final JSON ---
                    let found_url = json["image"]["url"].as_str()
                        .or_else(|| json["images"][0]["url"].as_str())
                        .or_else(|| json["url"].as_str());

                    if let Some(url) = found_url {
                        println!("[HF Debug] Downloading image from: {}", url);
                        let image_res = reqwest::blocking::get(url)
                            .map_err(|e| format!("Failed to download image from URL: {}", e))?;
                        final_bytes = image_res.bytes().map(|b| b.to_vec()).map_err(|e| e.to_string())?;
                    } else if let Some(err) = json["error"].as_str() {
                        return Err(format!("HF API Error: {}", err));
                    }
                }
            }
            final_bytes
        } else if !trimmed_key.is_empty() && trimmed_key != "null" && trimmed_key != "undefined" {
            // --- 1. Google Gemini API ---
            let _ = app_clone.emit("generation-progress", 20);
            
            let client = reqwest::blocking::Client::builder()
                .timeout(std::time::Duration::from_secs(90))
                .build()
                .map_err(|e| format!("Failed to build HTTP client: {}", e))?;

            let url = format!(
                "https://generativelanguage.googleapis.com/v1beta/models/gemini-3.1-flash-image-preview:generateContent?key={}",
                trimmed_key
            );

            let body = serde_json::json!({
                "contents": [{
                    "parts": [{ "text": final_prompt }]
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
            
            found_image.ok_or_else(|| "Gemini API did not return an image.".to_string())?
        } else {
            // --- 2. Fallback to Pollinations API ---
            let seed: u32 = rand::random();
            let encoded_prompt = urlencoding::encode(&final_prompt);
            let url = format!(
                "https://image.pollinations.ai/prompt/{}?width=1024&height=1024&seed={}&nologo=true",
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
                        let bytes = r.bytes().map_err(|e| format!("Failed to read bytes: {}", e))?;
                        response_data = Some(bytes.to_vec());
                        break;
                    }
                    Ok(r) if r.status().as_u16() == 429 => {
                        if retry_count < max_retries {
                            std::thread::sleep(std::time::Duration::from_secs(5));
                            retry_count += 1;
                            continue;
                        }
                        return Err("Pollinations 頻率過高 (429)".to_string());
                    }
                    _ => {
                        if retry_count < max_retries {
                            std::thread::sleep(std::time::Duration::from_secs(2));
                            retry_count += 1;
                            continue;
                        }
                        return Err("AI 服務暫時無法連線".to_string());
                    }
                }
            }
            response_data.ok_or_else(|| "Failed to get image data".to_string())?
        };

        let _ = app_clone.emit("generation-progress", 70);
        
        // --- DEBUG: Emit Raw Image ---
        use base64::{Engine as _, engine::general_purpose};
        let raw_b64 = general_purpose::STANDARD.encode(&image_bytes);
        let _ = app_clone.emit("raw-image-preview", raw_b64);
        // -----------------------------

        let mut img = image::load_from_memory(&image_bytes).map_err(|e| format!("圖片解析失敗: {}", e))?.to_rgba8();

        let _ = app_clone.emit("generation-progress", 85);

        let mut layers = Vec::new();
        let mut rng = rand::thread_rng();

        if multi_angle {
            // 1. Full Image Background Removal
            make_background_transparent(&mut img);
            
            // 2. Clean Object Extraction (Isolated pixels)
            let extracted_chars = find_and_extract_objects(&img);
            if extracted_chars.is_empty() {
                return Err("Could not detect any characters in the generated image.".to_string());
            }

            // 3. Take up to 5 best objects
            let num_angles = extracted_chars.len().min(5);
            let mut max_bw = 0u32;
            let mut max_bh = 0u32;
            let mut selected_chars = Vec::new();

            for i in 0..num_angles {
                let char_img = &extracted_chars[i];
                max_bw = max_bw.max(char_img.width());
                max_bh = max_bh.max(char_img.height());
                selected_chars.push(char_img.clone());
            }

            // 4. Global Scale for consistency
            let global_scale = (target_width as f32 / max_bw as f32)
                .min(target_height as f32 / max_bh as f32) * 0.85;

            let mut processed_angle_images = Vec::new();
            for char_img in selected_chars {
                let new_w = (char_img.width() as f32 * global_scale) as u32;
                let new_h = (char_img.height() as f32 * global_scale) as u32;
                
                let dynamic_char = image::DynamicImage::ImageRgba8(char_img);
                let resized_char = dynamic_char.resize(new_w, new_h, image::imageops::FilterType::Nearest);
                
                let mut target_canvas = image::RgbaImage::new(target_width, target_height);
                let off_x = (target_width - new_w) / 2;
                let off_y = (target_height - new_h) / 2;
                image::imageops::overlay(&mut target_canvas, &resized_char.to_rgba8(), off_x as i64, off_y as i64);
                processed_angle_images.push(image::DynamicImage::ImageRgba8(target_canvas));
            }

            // Define mapping: (Source Index, Should Flip, Layer Name)
            // Layout is now: 0:Side, 1:Front, 2:Back
            let final_mapping = [
                (1, false, "Front"),     // Middle is Front
                (0, true, "Right"),      // Mirror of Left-Side to face Right
                (2, false, "Back"),      // Right is Back
                (0, false, "Left"),      // Left is Side (facing Left)
            ];

            for (source_idx, should_flip, name) in final_mapping {
                let pixels = if source_idx < processed_angle_images.len() {
                    let mut img_variant = processed_angle_images[source_idx].clone();
                    if should_flip { img_variant = img_variant.fliph(); }
                    apply_pixel_processing(img_variant, target_width, target_height)
                } else {
                    // Trully empty if AI didn't provide this angle
                    vec![PixelColor::default(); target_width as usize * target_height as usize]
                };
                
                layers.push(Layer {
                    id: format!("ai-layer-{}-{}", name, rng.gen::<u32>()),
                    name: name.to_string(),
                    visible: name == "Front", 
                    locked: false,
                    pixels,
                });
            }
        } else {
            let processed_pixels = apply_pixel_processing(image::DynamicImage::ImageRgba8(img), target_width, target_height);
            layers.push(Layer {
                id: format!("ai-layer-{}", rng.gen::<u32>()),
                name: format!("AI: {}", prompt),
                visible: true,
                locked: false,
                pixels: processed_pixels,
            });
        }

        let _ = app_clone.emit("generation-progress", 100);
        Ok(Canvas {
            width: target_width as usize,
            height: target_height as usize,
            pixel_scale: pixel_scale as usize,
            layers,
        })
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
        
        // Use the centralized processing logic for sharp results
        let processed_pixels = apply_pixel_processing(img, target_width, target_height);
        
        let canvas = Canvas {
            width: target_width as usize,
            height: target_height as usize,
            pixel_scale: pixel_scale as usize,
            layers: vec![pixel_drawer_common::Layer {
                id: "imported-layer".to_string(),
                name: "Imported Image".to_string(),
                visible: true,
                locked: false,
                pixels: processed_pixels,
            }],
        };
        Ok(canvas)
    } else { Err("No file selected".to_string()) }
}

#[tauri::command]
fn pick_image_base64() -> Result<String, String> {
    if let Some(path) = rfd::FileDialog::new()
        .add_filter("Images", &["png", "jpg", "jpeg", "webp"])
        .pick_file() {
        let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        use base64::{Engine as _, engine::general_purpose};
        Ok(general_purpose::STANDARD.encode(bytes))
    } else {
        Err("No file selected".to_string())
    }
}

#[tauri::command]
async fn generate_4way_from_image(
    app: tauri::AppHandle,
    base64_image: String,
    current_direction: String,
    target_width: u32,
    target_height: u32,
    pixel_scale: u32,
    engine: String,
    api_key: String,
) -> Result<Canvas, String> {
    // 如果沒有 API Key，提示使用者此特定功能（圖轉 4 方向）需要 API Key
    if api_key.is_empty() {
        return Err("「圖轉 4 方向」功能需要 API Key（請至設定中配置）。".to_string());
    }

    let app_clone = app.clone();
    
    let canvas = tauri::async_runtime::spawn_blocking(move || -> Result<Canvas, String> {
        let _ = app_clone.emit("generation-progress", 10);

        let prompt = format!(
            "A triptych of 3 separate vertical panels showing THIS character in 3 angles. \
            Panel 1: side profile view. Panel 2: front facing view. Panel 3: back facing view. \
            Maintain consistent style, proportions and height. \
            Character facing: {}. \
            Pure solid white background, NO extra characters, NO clutter.",
            current_direction
        );

        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(120))
            .build()
            .map_err(|e| format!("Failed to build HTTP client: {}", e))?;

        let image_bytes = if engine == "huggingface" {
            // --- Hugging Face Router API (SDXL via nscale) ---
            let _ = app_clone.emit("generation-progress", 20);
            let url = "https://router.huggingface.co/nscale/v1/images/generations";
            
            // Format body for Router API
            let body = serde_json::json!({
                "model": "stabilityai/stable-diffusion-xl-base-1.0",
                "prompt": prompt,
                "response_format": "b64_json"
            });

            let res = client.post(url)
                .header("Authorization", format!("Bearer {}", api_key.trim()))
                .json(&body)
                .send()
                .map_err(|e| format!("HF Router API error: {}", e))?;

            if !res.status().is_success() {
                let status = res.status();
                let err_body = res.text().unwrap_or_else(|_| "Unknown error".to_string());
                return Err(format!("HF Router API failed (SDXL): {} - {}", status, err_body));
            }

            // Parse b64_json response
            let json: serde_json::Value = res.json().map_err(|e| format!("Failed to parse JSON response: {}", e))?;
            let b64_data = json["data"][0]["b64_json"]
                .as_str()
                .ok_or_else(|| "HF Router API did not return b64_json.")?;

            use base64::{Engine as _, engine::general_purpose};
            general_purpose::STANDARD.decode(b64_data).map_err(|e| format!("Failed to decode base64: {}", e))?
        } else {
            // --- Google Gemini API ---
            let url = format!(
                "https://generativelanguage.googleapis.com/v1beta/models/gemini-3.1-flash-image-preview:generateContent?key={}",
                api_key.trim()
            );

            let body = serde_json::json!({
                "contents": [{
                    "parts": [
                        { "text": prompt },
                        {
                            "inlineData": {
                                "mimeType": "image/png",
                                "data": base64_image
                            }
                        }
                    ]
                }],
                "generationConfig": {
                    "responseModalities": ["TEXT", "IMAGE"]
                }
            });

            let _ = app_clone.emit("generation-progress", 20);

            let res = client.post(&url)
                .json(&body)
                .send()
                .map_err(|e| format!("Gemini API error: {}", e))?;

            if !res.status().is_success() {
                return Err(format!("Gemini API error: {}", res.status()));
            }

            let json: serde_json::Value = res.json().map_err(|e| format!("Parse error: {}", e))?;
            
            let mut found_image = None;
            if let Some(candidates) = json["candidates"].as_array() {
                if let Some(parts) = candidates[0]["content"]["parts"].as_array() {
                    for part in parts {
                        if let Some(inline_data) = part["inlineData"].as_object() {
                            if let Some(data) = inline_data["data"].as_str() {
                                use base64::{Engine as _, engine::general_purpose};
                                found_image = Some(general_purpose::STANDARD.decode(data).map_err(|e| e.to_string())?);
                                break;
                            }
                        }
                    }
                }
            }
            found_image.ok_or_else(|| "Gemini failed to generate the turnaround image.".to_string())?
        };

        let _ = app_clone.emit("generation-progress", 75);

        // --- DEBUG: Emit Raw Image ---
        use base64::{Engine as _, engine::general_purpose};
        let raw_b64 = general_purpose::STANDARD.encode(&image_bytes);
        let _ = app_clone.emit("raw-image-preview", raw_b64);
        // -----------------------------

        let mut img = image::load_from_memory(&image_bytes).map_err(|e| e.to_string())?.to_rgba8();
        
        // 1. Full Image Background Removal
        make_background_transparent(&mut img);
        
        // 2. Clean Object Extraction
        let extracted_chars = find_and_extract_objects(&img);
        if extracted_chars.is_empty() {
            return Err("Could not detect any characters in the generated image.".to_string());
        }

        // 3. Extract characters
        let num_angles = extracted_chars.len().min(3);
        let mut max_bw = 0u32;
        let mut max_bh = 0u32;
        let mut selected_chars = Vec::new();

        for i in 0..num_angles {
            let char_img = &extracted_chars[i];
            max_bw = max_bw.max(char_img.width());
            max_bh = max_bh.max(char_img.height());
            selected_chars.push(char_img.clone());
        }

        // 4. Global Scale for consistency
        let global_scale = (target_width as f32 / max_bw as f32)
            .min(target_height as f32 / max_bh as f32) * 0.85;

        let mut processed_angle_images = Vec::new();
        for char_img in selected_chars {
            let new_w = (char_img.width() as f32 * global_scale) as u32;
            let new_h = (char_img.height() as f32 * global_scale) as u32;
            
            let dynamic_char = image::DynamicImage::ImageRgba8(char_img);
            let resized_char = dynamic_char.resize(new_w, new_h, image::imageops::FilterType::Nearest);
            
            let mut target_canvas = image::RgbaImage::new(target_width, target_height);
            let off_x = (target_width - new_w) / 2;
            let off_y = (target_height - new_h) / 2;
            image::imageops::overlay(&mut target_canvas, &resized_char.to_rgba8(), off_x as i64, off_y as i64);
            processed_angle_images.push(image::DynamicImage::ImageRgba8(target_canvas));
        }

        // SMART FALLBACK: If AI gave less than 3 views, duplicate the first one
        if processed_angle_images.len() < 3 && !processed_angle_images.is_empty() {
            while processed_angle_images.len() < 3 {
                processed_angle_images.push(processed_angle_images[0].clone());
            }
        }

        let mut layers = Vec::new();
        let mut rng = rand::thread_rng();
        // 0:Side, 1:Front, 2:Back
        let final_order = [
            (1, false, "Front"), (0, true, "Right"), (2, false, "Back"), (0, false, "Left"),
        ];

        for (source_idx, should_flip, name) in final_order {
            let mut source_img = processed_angle_images[source_idx].clone();
            if should_flip { source_img = source_img.fliph(); }
            let pixels = apply_pixel_processing(source_img, target_width, target_height);
            layers.push(Layer {
                id: format!("ai-4way-{}", rng.gen::<u32>()),
                name: name.to_string(),
                visible: name == "Front",
                locked: false,
                pixels,
            });
        }

        let _ = app_clone.emit("generation-progress", 100);
        Ok(Canvas {
            width: target_width as usize,
            height: target_height as usize,
            pixel_scale: pixel_scale as usize,
            layers,
        })
    }).await.map_err(|e| e.to_string())??;

    Ok(canvas)
}


fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // ... (keep existing menu code)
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
                let file_menu = Submenu::with_items(app, "File", true, &[
                    &new_i, &open_i, &text_to_pixel_i, &import_i, &PredefinedMenuItem::separator(app)?, &save_i, &PredefinedMenuItem::separator(app)?, &resize_i, &PredefinedMenuItem::separator(app)?, &export_i,
                ])?;
                let undo_i = MenuItem::with_id(app, "undo", "Undo", true, Some("Cmd+Z"))?;
                let redo_i = MenuItem::with_id(app, "redo", "Redo", true, Some("Shift+Cmd+Z"))?;
                let edit_menu = Submenu::with_items(app, "Edit", true, &[
                    &undo_i, &redo_i, &PredefinedMenuItem::separator(app)?, &PredefinedMenuItem::cut(app, None)?, &PredefinedMenuItem::copy(app, None)?, &PredefinedMenuItem::paste(app, None)?, &PredefinedMenuItem::select_all(app, None)?,
                ])?;
                let models_i = MenuItem::with_id(app, "models", "Models...", true, None::<&str>)?;
                let settings_menu = Submenu::with_items(app, "Settings", true, &[&models_i])?;
                let menu = Menu::with_items(app, &[&app_menu, &file_menu, &edit_menu, &settings_menu])?;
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
                    "models" => { let _ = handle.emit("menu-models", ()); }
                    "undo" => { let _ = handle.emit("menu-undo", ()); }
                    "redo" => { let _ = handle.emit("menu-redo", ()); }
                    _ => {}
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            open_file, save_file, export_image, import_image, generate_pixel_art, download_ai_models, is_macos, pick_image_base64, generate_4way_from_image
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
