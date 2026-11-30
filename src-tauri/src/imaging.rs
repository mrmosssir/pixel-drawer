use base64::{engine::general_purpose, Engine as _};
use image::{DynamicImage, GenericImageView, ImageFormat, Rgba, RgbaImage};
use std::collections::{HashMap, VecDeque};
use std::io::Cursor;

use crate::models::{LayerPayload, PixelProcessOptions, ProjectPayload, RawSpriteView};

pub fn rgba_bytes_to_base64(bytes: &[u8]) -> String {
    general_purpose::STANDARD.encode(bytes)
}

pub fn base64_to_rgba_bytes(b64: &str) -> Result<Vec<u8>, String> {
    general_purpose::STANDARD
        .decode(b64)
        .map_err(|e| format!("Invalid base64 pixel data: {}", e))
}

pub fn rgba_to_png_base64(width: u32, height: u32, rgba: &[u8]) -> Result<String, String> {
    let img = RgbaImage::from_raw(width, height, rgba.to_vec())
        .ok_or_else(|| "Invalid RGBA buffer dimensions".to_string())?;
    let mut buf = Cursor::new(Vec::new());
    img.write_to(&mut buf, ImageFormat::Png)
        .map_err(|e| format!("Failed to encode PNG: {}", e))?;
    Ok(general_purpose::STANDARD.encode(buf.into_inner()))
}

pub fn png_base64_to_rgba(b64: &str) -> Result<(u32, u32, Vec<u8>), String> {
    let bytes = general_purpose::STANDARD
        .decode(b64)
        .map_err(|e| format!("Invalid PNG base64: {}", e))?;
    let img = image::load_from_memory(&bytes)
        .map_err(|e| format!("Failed to decode PNG: {}", e))?
        .to_rgba8();
    let (w, h) = img.dimensions();
    Ok((w, h, img.into_raw()))
}

/// Proper Porter-Duff source-over compositing of all visible layers (respecting layer opacity)
pub fn composite_project(project: &ProjectPayload) -> Result<RgbaImage, String> {
    let w = project.width;
    let h = project.height;
    let expected_len = (w as usize) * (h as usize) * 4;
    let mut out = vec![0u8; expected_len];

    for layer in &project.layers {
        if !layer.visible || layer.opacity <= 0.0 {
            continue;
        }
        let src = base64_to_rgba_bytes(&layer.data_base64)?;
        if src.len() != expected_len {
            return Err(format!(
                "Layer '{}' buffer size mismatch: expected {}, got {}",
                layer.name,
                expected_len,
                src.len()
            ));
        }

        let layer_opacity = layer.opacity.clamp(0.0, 1.0);
        for i in (0..expected_len).step_by(4) {
            let sa = (src[i + 3] as f32 / 255.0) * layer_opacity;
            if sa <= 0.0 {
                continue;
            }
            let sr = src[i] as f32 / 255.0;
            let sg = src[i + 1] as f32 / 255.0;
            let sb = src[i + 2] as f32 / 255.0;

            let da = out[i + 3] as f32 / 255.0;
            let out_a = sa + da * (1.0 - sa);

            if out_a > 0.0 {
                let dr = out[i] as f32 / 255.0;
                let dg = out[i + 1] as f32 / 255.0;
                let db = out[i + 2] as f32 / 255.0;

                let out_r = (sr * sa + dr * da * (1.0 - sa)) / out_a;
                let out_g = (sg * sa + dg * da * (1.0 - sa)) / out_a;
                let out_b = (sb * sa + db * da * (1.0 - sa)) / out_a;

                out[i] = (out_r * 255.0).round().clamp(0.0, 255.0) as u8;
                out[i + 1] = (out_g * 255.0).round().clamp(0.0, 255.0) as u8;
                out[i + 2] = (out_b * 255.0).round().clamp(0.0, 255.0) as u8;
                out[i + 3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
            }
        }
    }

    RgbaImage::from_raw(w, h, out).ok_or_else(|| "Failed to construct composited image".to_string())
}

/// Edge-seeded smart background removal: samples corner color and flood-fills within Euclidean RGB tolerance.
/// Never removes isolated interior white pixels (like eyes or shirts).
pub fn remove_background_smart(img: &mut RgbaImage, tolerance: u8) {
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 || tolerance == 0 {
        return;
    }

    // Sample the 4 corners to estimate background color (only opaque corners)
    let corners = [
        *img.get_pixel(0, 0),
        *img.get_pixel(w - 1, 0),
        *img.get_pixel(0, h - 1),
        *img.get_pixel(w - 1, h - 1),
    ];
    let opaque_corners: Vec<Rgba<u8>> = corners.into_iter().filter(|p| p[3] > 200).collect();
    if opaque_corners.is_empty() {
        // Already has transparent background
        return;
    }

    let bg_r = (opaque_corners.iter().map(|p| p[0] as u32).sum::<u32>() / opaque_corners.len() as u32) as i32;
    let bg_g = (opaque_corners.iter().map(|p| p[1] as u32).sum::<u32>() / opaque_corners.len() as u32) as i32;
    let bg_b = (opaque_corners.iter().map(|p| p[2] as u32).sum::<u32>() / opaque_corners.len() as u32) as i32;

    // Scale tolerance (0..100) into squared RGB distance
    let max_dist = (tolerance as f32 * 2.2) as i32;
    let max_dist_sq = max_dist * max_dist;

    let is_bg = |p: &Rgba<u8>| -> bool {
        if p[3] < 24 {
            return true;
        }
        let dr = p[0] as i32 - bg_r;
        let dg = p[1] as i32 - bg_g;
        let db = p[2] as i32 - bg_b;
        dr * dr + dg * dg + db * db <= max_dist_sq
    };

    let mut visited = vec![false; (w * h) as usize];
    let mut queue = VecDeque::new();

    for x in 0..w {
        for y in [0, h - 1] {
            let idx = (y * w + x) as usize;
            if !visited[idx] && is_bg(img.get_pixel(x, y)) {
                visited[idx] = true;
                queue.push_back((x, y));
            }
        }
    }
    for y in 0..h {
        for x in [0, w - 1] {
            let idx = (y * w + x) as usize;
            if !visited[idx] && is_bg(img.get_pixel(x, y)) {
                visited[idx] = true;
                queue.push_back((x, y));
            }
        }
    }

    while let Some((cx, cy)) = queue.pop_front() {
        img.put_pixel(cx, cy, Rgba([0, 0, 0, 0]));

        let neighbors = [
            (cx as i32 + 1, cy as i32),
            (cx as i32 - 1, cy as i32),
            (cx as i32, cy as i32 + 1),
            (cx as i32, cy as i32 - 1),
        ];
        for (nx, ny) in neighbors {
            if nx >= 0 && nx < w as i32 && ny >= 0 && ny < h as i32 {
                let ux = nx as u32;
                let uy = ny as u32;
                let idx = (uy * w + ux) as usize;
                if !visited[idx] && is_bg(img.get_pixel(ux, uy)) {
                    visited[idx] = true;
                    queue.push_back((ux, uy));
                }
            }
        }
    }
}

pub fn get_content_bbox(img: &RgbaImage) -> (u32, u32, u32, u32) {
    let (w, h) = img.dimensions();
    let mut min_x = w;
    let mut max_x = 0;
    let mut min_y = h;
    let mut max_y = 0;
    let mut found = false;

    for (x, y, p) in img.enumerate_pixels() {
        if p[3] >= 32 {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
            found = true;
        }
    }

    if !found {
        return (0, 0, w, h);
    }
    (min_x, min_y, max_x - min_x + 1, max_y - min_y + 1)
}

/// True Median Cut color quantization for cohesive, authentic pixel art palettes
pub fn median_cut_quantize(img: &mut RgbaImage, max_colors: u16) {
    if max_colors == 0 {
        return;
    }

    let mut opaque_pixels: Vec<[u8; 3]> = img
        .pixels()
        .filter(|p| p[3] >= 128)
        .map(|p| [p[0], p[1], p[2]])
        .collect();

    if opaque_pixels.is_empty() {
        return;
    }

    let mut buckets: Vec<Vec<[u8; 3]>> = vec![opaque_pixels.drain(..).collect()];
    let target = (max_colors as usize).max(2);

    while buckets.len() < target {
        // Pick the bucket with the widest color channel range (and > 1 pixel)
        let mut best_idx = None;
        let mut best_range: i32 = -1;
        let mut best_channel = 0usize;

        for (i, b) in buckets.iter().enumerate() {
            if b.len() < 2 {
                continue;
            }
            let mut min_c = [255u8; 3];
            let mut max_c = [0u8; 3];
            for px in b {
                for ch in 0..3 {
                    if px[ch] < min_c[ch] {
                        min_c[ch] = px[ch];
                    }
                    if px[ch] > max_c[ch] {
                        max_c[ch] = px[ch];
                    }
                }
            }
            for ch in 0..3 {
                let range = max_c[ch] as i32 - min_c[ch] as i32;
                if range > best_range {
                    best_range = range;
                    best_idx = Some(i);
                    best_channel = ch;
                }
            }
        }

        let Some(idx) = best_idx else { break };
        if best_range <= 0 {
            break;
        }

        let mut bucket = buckets.swap_remove(idx);
        bucket.sort_unstable_by_key(|px| px[best_channel]);
        let mid = bucket.len() / 2;
        let right = bucket.split_off(mid);
        buckets.push(bucket);
        buckets.push(right);
    }

    // Compute average color for each bucket to build the palette
    let palette: Vec<[u8; 3]> = buckets
        .iter()
        .filter(|b| !b.is_empty())
        .map(|b| {
            let n = b.len() as u64;
            let r = (b.iter().map(|p| p[0] as u64).sum::<u64>() / n) as u8;
            let g = (b.iter().map(|p| p[1] as u64).sum::<u64>() / n) as u8;
            let bl = (b.iter().map(|p| p[2] as u64).sum::<u64>() / n) as u8;
            [r, g, bl]
        })
        .collect();

    if palette.is_empty() {
        return;
    }

    // Map every opaque pixel to nearest palette color
    for pixel in img.pixels_mut() {
        if pixel[3] < 128 {
            *pixel = Rgba([0, 0, 0, 0]);
            continue;
        }
        let mut best = palette[0];
        let mut best_dist = i32::MAX;
        for &c in &palette {
            let dr = pixel[0] as i32 - c[0] as i32;
            let dg = pixel[1] as i32 - c[1] as i32;
            let db = pixel[2] as i32 - c[2] as i32;
            // Perceptual RGB weighting (approx human eye sensitivity)
            let dist = 2 * dr * dr + 4 * dg * dg + 3 * db * db;
            if dist < best_dist {
                best_dist = dist;
                best = c;
            }
        }
        *pixel = Rgba([best[0], best[1], best[2], 255]);
    }
}

/// Add a crisp 1px dark outline around the opaque silhouette (classic game sprite readability)
pub fn apply_pixel_outline(img: &mut RgbaImage, outline_color: Rgba<u8>) {
    let (w, h) = img.dimensions();
    let src = img.clone();
    for y in 0..h {
        for x in 0..w {
            if src.get_pixel(x, y)[3] > 0 {
                continue;
            }
            let neighbors = [
                (x as i32 + 1, y as i32),
                (x as i32 - 1, y as i32),
                (x as i32, y as i32 + 1),
                (x as i32, y as i32 - 1),
            ];
            let touches_opaque = neighbors.iter().any(|&(nx, ny)| {
                nx >= 0
                    && nx < w as i32
                    && ny >= 0
                    && ny < h as i32
                    && src.get_pixel(nx as u32, ny as u32)[3] > 0
            });
            if touches_opaque {
                img.put_pixel(x, y, outline_color);
            }
        }
    }
}

/// Remove semi-transparent alpha fringe and erode outer anti-aliased halo around transparent edges.
/// Scales pass count gently with source resolution so Edge Clean = 1 cleans 1024px halos cleanly.
pub fn defringe_edges(img: &mut RgbaImage, strength: u8) {
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 {
        return;
    }

    // First clear any soft semi-transparent pixels from PNG alpha edges
    for p in img.pixels_mut() {
        if p[3] < 180 {
            *p = Rgba([0, 0, 0, 0]);
        }
    }

    if strength == 0 {
        return;
    }

    let scale_factor = (w.max(h) / 320).max(1).min(4);
    let total_passes = (strength as u32) * scale_factor;

    for _ in 0..total_passes {
        let mut to_clear: Vec<(u32, u32)> = Vec::new();
        for y in 0..h {
            for x in 0..w {
                if img.get_pixel(x, y)[3] == 0 {
                    continue;
                }
                let touches_transparent =
                    (x > 0 && img.get_pixel(x - 1, y)[3] == 0)
                        || (x + 1 < w && img.get_pixel(x + 1, y)[3] == 0)
                        || (y > 0 && img.get_pixel(x, y - 1)[3] == 0)
                        || (y + 1 < h && img.get_pixel(x, y + 1)[3] == 0);
                if touches_transparent {
                    to_clear.push((x, y));
                }
            }
        }
        if to_clear.is_empty() {
            break;
        }
        for (x, y) in to_clear {
            img.put_pixel(x, y, Rgba([0, 0, 0, 0]));
        }
    }
}

/// Pixel-art-aware dominant-color (mode) downsampling:
/// Never blends RGB across color boundaries or against transparent background!
/// Every output pixel gets the crisp dominant opaque color of its source cell (or full transparency).
pub fn downsample_pixel_crisp(src: &RgbaImage, dst_w: u32, dst_h: u32) -> RgbaImage {
    let (src_w, src_h) = src.dimensions();
    let mut out = RgbaImage::new(dst_w, dst_h);
    if src_w == 0 || src_h == 0 || dst_w == 0 || dst_h == 0 {
        return out;
    }

    let mut buckets: HashMap<u16, (u32, u64, u64, u64)> = HashMap::new();

    for dy in 0..dst_h {
        let y0 = ((dy as f64 * src_h as f64) / dst_h as f64).floor() as u32;
        let y1 = (((dy + 1) as f64 * src_h as f64) / dst_h as f64)
            .ceil()
            .max((y0 + 1) as f64) as u32;
        let y1 = y1.min(src_h);

        for dx in 0..dst_w {
            let x0 = ((dx as f64 * src_w as f64) / dst_w as f64).floor() as u32;
            let x1 = (((dx + 1) as f64 * src_w as f64) / dst_w as f64)
                .ceil()
                .max((x0 + 1) as f64) as u32;
            let x1 = x1.min(src_w);

            let mut total = 0u32;
            let mut opaque = 0u32;
            buckets.clear();

            for sy in y0..y1 {
                for sx in x0..x1 {
                    total += 1;
                    let p = src.get_pixel(sx, sy);
                    if p[3] >= 128 {
                        opaque += 1;
                        // 5-bit per channel quantization key to group near-identical shades
                        let key = (((p[0] as u16) >> 3) << 10)
                            | (((p[1] as u16) >> 3) << 5)
                            | ((p[2] as u16) >> 3);
                        let entry = buckets.entry(key).or_insert((0, 0, 0, 0));
                        entry.0 += 1;
                        entry.1 += p[0] as u64;
                        entry.2 += p[1] as u64;
                        entry.3 += p[2] as u64;
                    }
                }
            }

            // Require at least 50% opaque coverage in the cell to eliminate fuzzy outer edges
            if total == 0 || opaque * 2 < total {
                out.put_pixel(dx, dy, Rgba([0, 0, 0, 0]));
                continue;
            }

            // Pick the winning dominant color bucket (most pixels in cell)
            let mut best = (0u32, 0u64, 0u64, 0u64);
            for &val in buckets.values() {
                if val.0 > best.0 {
                    best = val;
                }
            }

            if best.0 > 0 {
                let n = best.0 as u64;
                let r = (best.1 / n) as u8;
                let g = (best.2 / n) as u8;
                let b = (best.3 / n) as u8;
                out.put_pixel(dx, dy, Rgba([r, g, b, 255]));
            }
        }
    }

    out
}

/// Crisp alpha thresholding after area downsampling (prevents muddy semi-transparent edges)
fn harden_alpha(img: &mut RgbaImage) {
    for p in img.pixels_mut() {
        if p[3] < 128 {
            *p = Rgba([0, 0, 0, 0]);
        } else {
            p[3] = 255;
        }
    }
}

/// Simple single-image import helper (uses Pixel Crisp dominant-color downsampling + 32-color Median Cut)
pub fn apply_pixel_processing(img: DynamicImage, target_w: u32, target_h: u32) -> Vec<u8> {
    let (src_w, src_h) = img.dimensions();
    if src_w == 0 || src_h == 0 || target_w == 0 || target_h == 0 {
        return vec![0u8; (target_w * target_h * 4) as usize];
    }

    let rgba = img.to_rgba8();
    let scale = (target_w as f32 / src_w as f32).min(target_h as f32 / src_h as f32);
    let scaled_w = ((src_w as f32 * scale).round() as u32).clamp(1, target_w);
    let scaled_h = ((src_h as f32 * scale).round() as u32).clamp(1, target_h);

    let resized = downsample_pixel_crisp(&rgba, scaled_w, scaled_h);

    let mut canvas = RgbaImage::new(target_w, target_h);
    let off_x = ((target_w.saturating_sub(resized.width())) / 2) as i64;
    let off_y = ((target_h.saturating_sub(resized.height())) / 2) as i64;
    image::imageops::overlay(&mut canvas, &resized, off_x, off_y);

    median_cut_quantize(&mut canvas, 32);
    canvas.into_raw()
}

/// Process a batch of raw AI views consistently (shared scale + bottom-center baseline alignment!)
#[tauri::command]
pub fn process_raw_sprites(
    views: Vec<RawSpriteView>,
    options: PixelProcessOptions,
) -> Result<ProjectPayload, String> {
    let target_w = options.target_width.max(8).min(512);
    let target_h = options.target_height.max(8).min(512);
    let fill_ratio = options.fill_ratio.clamp(0.5, 0.98);

    // Step 1: Decode, remove background, defringe halo, and tight-crop each raw view
    let mut cropped_views: Vec<(RawSpriteView, RgbaImage)> = Vec::with_capacity(views.len());
    for view in views {
        let bytes = general_purpose::STANDARD
            .decode(&view.image_base64)
            .map_err(|e| format!("Failed to decode raw sprite '{}': {}", view.name, e))?;
        let mut rgba = image::load_from_memory(&bytes)
            .map_err(|e| format!("Failed to load raw sprite '{}': {}", view.name, e))?
            .to_rgba8();

        if options.remove_bg {
            remove_background_smart(&mut rgba, options.bg_tolerance);
        }
        if options.edge_clean > 0 || options.remove_bg {
            defringe_edges(&mut rgba, options.edge_clean);
        }

        let (cx, cy, cw, ch) = get_content_bbox(&rgba);
        let cropped = image::imageops::crop_imm(&rgba, cx, cy, cw, ch).to_image();
        cropped_views.push((view, cropped));
    }

    if cropped_views.is_empty() {
        return Err("No sprite views provided.".to_string());
    }

    // Step 2: Compute shared scale across all views so character height stays 100% consistent
    let max_cw = cropped_views.iter().map(|(_, img)| img.width()).max().unwrap_or(1);
    let max_ch = cropped_views.iter().map(|(_, img)| img.height()).max().unwrap_or(1);

    let usable_w = (target_w as f32 * fill_ratio).max(1.0);
    let usable_h = (target_h as f32 * fill_ratio).max(1.0);
    let shared_scale = (usable_w / max_cw as f32).min(usable_h / max_ch as f32);

    // Reserve bottom margin (for baseline alignment so feet stay grounded across all 4 directions)
    let bottom_margin = ((target_h as f32 * (1.0 - fill_ratio) * 0.5).round() as u32)
        .max(if options.auto_outline { 1 } else { 0 });

    // Step 3: Downsample cleanly, align to bottom-center, quantize, and optionally outline
    let mut layers: Vec<LayerPayload> = Vec::new();
    let is_multi = cropped_views.len() > 1 || cropped_views.iter().any(|(v, _)| v.mirror_name.is_some());

    for (idx, (view, cropped)) in cropped_views.into_iter().enumerate() {
        let scaled_w = ((cropped.width() as f32 * shared_scale).round() as u32).clamp(1, target_w);
        let scaled_h = ((cropped.height() as f32 * shared_scale).round() as u32).clamp(1, target_h);

        let resized = match options.downsample_mode.as_str() {
            "nearest" => image::imageops::resize(
                &cropped,
                scaled_w,
                scaled_h,
                image::imageops::FilterType::Nearest,
            ),
            "area" => image::imageops::resize(
                &cropped,
                scaled_w,
                scaled_h,
                image::imageops::FilterType::Triangle,
            ),
            _ => downsample_pixel_crisp(&cropped, scaled_w, scaled_h),
        };

        let mut canvas = RgbaImage::new(target_w, target_h);
        let off_x = ((target_w.saturating_sub(scaled_w)) / 2) as i64;
        let off_y = (target_h.saturating_sub(scaled_h).saturating_sub(bottom_margin)) as i64;
        image::imageops::overlay(&mut canvas, &resized, off_x, off_y);

        harden_alpha(&mut canvas);
        if options.color_count > 0 {
            median_cut_quantize(&mut canvas, options.color_count);
        }
        if options.auto_outline {
            apply_pixel_outline(&mut canvas, Rgba([20, 20, 28, 255]));
        }

        let visible = if is_multi { idx == 0 } else { true };
        layers.push(LayerPayload {
            id: format!(
                "ai-{}-{}",
                view.name.to_lowercase().replace(' ', "-"),
                rand::random::<u32>()
            ),
            name: view.name.clone(),
            visible,
            locked: false,
            opacity: 1.0,
            data_base64: rgba_bytes_to_base64(canvas.as_raw()),
        });

        if let Some(mirror_name) = view.mirror_name {
            let mirrored = image::imageops::flip_horizontal(&canvas);
            layers.push(LayerPayload {
                id: format!(
                    "ai-{}-{}",
                    mirror_name.to_lowercase().replace(' ', "-"),
                    rand::random::<u32>()
                ),
                name: mirror_name,
                visible: false,
                locked: false,
                opacity: 1.0,
                data_base64: rgba_bytes_to_base64(mirrored.as_raw()),
            });
        }
    }

    Ok(ProjectPayload {
        width: target_w,
        height: target_h,
        pixel_scale: options.pixel_scale.max(1),
        layers,
    })
}
