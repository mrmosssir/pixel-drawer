// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use pixel_drawer_common::{Canvas, Layer, PixelColor};
use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Write};
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem, Submenu},
    Emitter, Manager,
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

use futures_util::StreamExt;
use std::io::Read;

#[tauri::command]
async fn download_ai_models(app: tauri::AppHandle) -> Result<(), String> {
    let app_clone = app.clone();
    let app_data = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let model_dir = app_data.join("models");
    fs::create_dir_all(&model_dir).map_err(|e| e.to_string())?;

    let base_url = "https://huggingface.co/lmz/candle-stable-diffusion/resolve/main";
    let files = vec![
        ("clip_v2.1.safetensors", "clip_v2.1.safetensors"),
        ("unet.safetensors", "unet.safetensors"),
        ("vae.safetensors", "vae.safetensors"),
        ("tokenizer.json", "tokenizer.json"),
    ];

    let client = reqwest::Client::new();

    for (filename, remote_name) in files {
        let path = model_dir.join(filename);
        if path.exists() {
            continue;
        }

        let url = format!("{}/{}", base_url, remote_name);
        let _ = app_clone.emit("download-status", format!("Downloading {}...", filename));

        let res = client.get(url).send().await.map_err(|e| e.to_string())?;
        let total_size = res.content_length().unwrap_or(0);
        
        let mut file = File::create(&path).map_err(|e| e.to_string())?;
        let mut downloaded: u64 = 0;
        let mut stream = res.bytes_stream();

        while let Some(item) = stream.next().await {
            let chunk = item.map_err(|e| e.to_string())?;
            std::io::copy(&mut &chunk[..], &mut file).map_err(|e| e.to_string())?;
            downloaded += chunk.len() as u64;

            if total_size > 0 {
                let progress = (downloaded as f64 / total_size as f64 * 100.0) as u32;
                let _ = app_clone.emit("download-progress", progress);
            }
        }
    }

    let _ = app_clone.emit("download-status", "Setup Complete!");
    Ok(())
}

use candle_core::{DType, Device, Module, Tensor};
use candle_transformers::models::stable_diffusion;
use tokenizers::Tokenizer;

#[tauri::command]
async fn generate_pixel_art(
    app: tauri::AppHandle,
    prompt: String,
    target_width: u32,
    target_height: u32,
    pixel_scale: u32,
) -> Result<Canvas, String> {
    let app_clone = app.clone();
    let prompt_clone = prompt.clone();
    
    let app_data = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let model_dir = app_data.join("models");
    let unet_file = model_dir.join("unet.safetensors");
    
    if !unet_file.exists() {
        return Err("NEED_DOWNLOAD".to_string());
    }

    let canvas = tauri::async_runtime::spawn_blocking(move || -> Result<Canvas, String> {
        let device = Device::Cpu; 
        let dtype = DType::F32;

        let _ = app_clone.emit("generation-progress", 5);

        // 1. Load Tokenizer
        let tokenizer = Tokenizer::from_file(model_dir.join("tokenizer.json")).map_err(|e| e.to_string())?;
        
        // 2. Load Models
        let clip_vb = unsafe { candle_nn::VarBuilder::from_mmaped_safetensors(&[model_dir.join("clip_v2.1.safetensors")], dtype, &device).map_err(|e| e.to_string())? };
        let clip_config = stable_diffusion::clip::Config::v2_1();
        let text_encoder = stable_diffusion::clip::ClipTextTransformer::new(clip_vb, &clip_config).map_err(|e| e.to_string())?;

        let unet_vb = unsafe { candle_nn::VarBuilder::from_mmaped_safetensors(&[model_dir.join("unet.safetensors")], dtype, &device).map_err(|e| e.to_string())? };
        let unet_config = stable_diffusion::unet_2d::UNet2DConditionModelConfig::default();
        // SD1.5: 4 in, 4 out, center_input_sample=false
        let unet = stable_diffusion::unet_2d::UNet2DConditionModel::new(unet_vb, 4, 4, false, unet_config).map_err(|e| e.to_string())?;

        let vae_vb = unsafe { candle_nn::VarBuilder::from_mmaped_safetensors(&[model_dir.join("vae.safetensors")], dtype, &device).map_err(|e| e.to_string())? };
        let vae_config = stable_diffusion::vae::AutoEncoderKLConfig::default();
        // SD1.5: embed_dim=4, z_channels=4
        let vae = stable_diffusion::vae::AutoEncoderKL::new(vae_vb, 4, 4, vae_config).map_err(|e| e.to_string())?;

        let _ = app_clone.emit("generation-progress", 20);

        // 3. Text Encoding
        let tokens = tokenizer.encode(prompt_clone.clone(), true).map_err(|e| e.to_string())?;
        let tokens = tokens.get_ids().to_vec();
        let tokens_t = Tensor::new(tokens.as_slice(), &device).map_err(|e| e.to_string())?.unsqueeze(0).map_err(|e| e.to_string())?;
        let text_embeddings = text_encoder.forward(&tokens_t).map_err(|e| e.to_string())?;

        let uncond_tokens = tokenizer.encode("", true).map_err(|e| e.to_string())?;
        let uncond_tokens = uncond_tokens.get_ids().to_vec();
        let uncond_tokens_t = Tensor::new(uncond_tokens.as_slice(), &device).map_err(|e| e.to_string())?.unsqueeze(0).map_err(|e| e.to_string())?;
        let uncond_embeddings = text_encoder.forward(&uncond_tokens_t).map_err(|e| e.to_string())?;
        
        let text_embeddings = Tensor::cat(&[uncond_embeddings, text_embeddings], 0).map_err(|e| e.to_string())?;

        // 4. Denoising Loop (Simplified DDIM implementation)
        let n_steps = 20;
        let mut latents = Tensor::randn(0.0, 1.0, &[1, 4, 64, 64], &device).map_err(|e| e.to_string())?;
        let guidance_scale = 7.5;

        // Manual timesteps for 20 steps
        let timesteps: Vec<usize> = (0..n_steps).rev().map(|s| s * 1000 / n_steps).collect();

        for (step_index, &t) in timesteps.iter().enumerate() {
            let latent_model_input = Tensor::cat(&[&latents, &latents], 0).map_err(|e| e.to_string())?;
            let noise_pred = unet.forward(&latent_model_input, t as f64, &text_embeddings).map_err(|e| e.to_string())?;
            
            let noise_pred_chunks = noise_pred.chunk(2, 0).map_err(|e| e.to_string())?;
            let (noise_pred_uncond, noise_pred_text) = (&noise_pred_chunks[0], &noise_pred_chunks[1]);
            let noise_pred = (noise_pred_uncond + ((noise_pred_text - noise_pred_uncond).map_err(|e| e.to_string())? * guidance_scale).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
            
            // Simplified DDIM step: x_t-1 = x_t - noise_pred * step_size
            latents = (latents - (noise_pred * 0.05).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
            
            let progress = 20 + ((step_index + 1) as u32 * 70 / n_steps as u32);
            let _ = app_clone.emit("generation-progress", progress);
        }

        // 5. VAE Decoding
        let _ = app_clone.emit("generation-progress", 95);
        let latents_scaled = (&latents / 0.18215).map_err(|e| e.to_string())?;
        let image = vae.decode(&latents_scaled).map_err(|e| e.to_string())?;
        let image = ((image + 1.0).map_err(|e| e.to_string())? * 127.5).map_err(|e| e.to_string())?
            .clamp(0.0, 255.0).map_err(|e| e.to_string())?
            .to_dtype(DType::U8).map_err(|e| e.to_string())?;
        
        // SD output is [1, 3, 512, 512]
        let dims = image.dims();
        let h = dims[2];
        let w = dims[3];
        let data = image.flatten_all().map_err(|e| e.to_string())?.to_vec1::<u8>().map_err(|e| e.to_string())?;
        
        let mut img_buffer = RgbaImage::new(w as u32, h as u32);
        for y in 0..h {
            for x in 0..w {
                let r_idx = 0 * h * w + y * w + x;
                let g_idx = 1 * h * w + y * w + x;
                let b_idx = 2 * h * w + y * w + x;
                if b_idx < data.len() {
                    img_buffer.put_pixel(x as u32, y as u32, Rgba([data[r_idx], data[g_idx], data[b_idx], 255]));
                }
            }
        }

        // 6. Post-processing
        let processed_pixels = apply_pixel_processing(
            image::DynamicImage::ImageRgba8(img_buffer),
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
                let file_menu = Submenu::with_items(app, "File", true, &[
                    &new_i, &open_i, &text_to_pixel_i, &import_i, &PredefinedMenuItem::separator(app)?, &save_i, &PredefinedMenuItem::separator(app)?, &resize_i, &PredefinedMenuItem::separator(app)?, &export_i,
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
