use base64::{engine::general_purpose, Engine as _};
use flate2::{read::GzDecoder, write::GzEncoder, Compression};
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};

use crate::imaging::{
    apply_pixel_processing, base64_to_rgba_bytes, composite_project, png_base64_to_rgba,
    rgba_bytes_to_base64, rgba_to_png_base64,
};
use crate::models::{LayerPayload, PdrFileV2, PdrLayerV2, ProjectPayload};

#[tauri::command]
pub fn read_project_file(path: String) -> Result<ProjectPayload, String> {
    let file = File::open(&path).map_err(|e| format!("Failed to open file: {}", e))?;
    let mut decoder = GzDecoder::new(BufReader::new(file));
    let mut json_str = String::new();
    decoder
        .read_to_string(&mut json_str)
        .map_err(|e| format!("Failed to decompress project file (expected PDR v2 format): {}", e))?;

    let pdr: PdrFileV2 =
        serde_json::from_str(&json_str).map_err(|e| format!("Invalid project file: {}", e))?;

    let mut layers = Vec::with_capacity(pdr.layers.len());
    for l in pdr.layers {
        let (w, h, rgba) = png_base64_to_rgba(&l.png_base64)?;
        if w != pdr.width || h != pdr.height {
            return Err(format!(
                "Layer '{}' dimensions ({}x{}) do not match canvas ({}x{})",
                l.name, w, h, pdr.width, pdr.height
            ));
        }
        layers.push(LayerPayload {
            id: l.id,
            name: l.name,
            visible: l.visible,
            locked: l.locked,
            opacity: l.opacity,
            data_base64: rgba_bytes_to_base64(&rgba),
        });
    }

    Ok(ProjectPayload {
        width: pdr.width,
        height: pdr.height,
        pixel_scale: pdr.pixel_scale,
        layers,
    })
}

#[tauri::command]
pub fn write_project_file(path: String, project: ProjectPayload) -> Result<String, String> {
    let mut pdr_layers = Vec::with_capacity(project.layers.len());
    for l in &project.layers {
        let rgba = base64_to_rgba_bytes(&l.data_base64)?;
        let png_base64 = rgba_to_png_base64(project.width, project.height, &rgba)?;
        pdr_layers.push(PdrLayerV2 {
            id: l.id.clone(),
            name: l.name.clone(),
            visible: l.visible,
            locked: l.locked,
            opacity: l.opacity,
            png_base64,
        });
    }

    let pdr = PdrFileV2 {
        version: 2,
        width: project.width,
        height: project.height,
        pixel_scale: project.pixel_scale,
        layers: pdr_layers,
    };

    let json = serde_json::to_vec(&pdr).map_err(|e| format!("Serialization failed: {}", e))?;
    let file = File::create(&path).map_err(|e| format!("Failed to create file: {}", e))?;
    let mut encoder = GzEncoder::new(BufWriter::new(file), Compression::default());
    encoder
        .write_all(&json)
        .map_err(|e| format!("Failed to write compressed project: {}", e))?;
    encoder
        .finish()
        .map_err(|e| format!("Failed to finalize project file: {}", e))?;

    Ok(path)
}

#[tauri::command]
pub fn export_png(path: String, project: ProjectPayload, scale: u32) -> Result<String, String> {
    let composited = composite_project(&project)?;
    let s = scale.max(1);
    let out_img = if s == 1 {
        composited
    } else {
        image::imageops::resize(
            &composited,
            project.width * s,
            project.height * s,
            image::imageops::FilterType::Nearest,
        )
    };

    out_img
        .save(&path)
        .map_err(|e| format!("Failed to save PNG: {}", e))?;
    Ok(path)
}

#[tauri::command]
pub fn read_image_base64(path: String) -> Result<String, String> {
    let bytes = std::fs::read(&path).map_err(|e| format!("Failed to read image: {}", e))?;
    Ok(general_purpose::STANDARD.encode(bytes))
}

#[tauri::command]
pub fn import_image_file(
    path: String,
    target_width: u32,
    target_height: u32,
    pixel_scale: u32,
) -> Result<ProjectPayload, String> {
    let img = image::open(&path).map_err(|e| format!("Failed to open image: {}", e))?;
    let rgba = apply_pixel_processing(img, target_width, target_height);

    Ok(ProjectPayload {
        width: target_width,
        height: target_height,
        pixel_scale,
        layers: vec![LayerPayload {
            id: format!("layer-import-{}", rand::random::<u32>()),
            name: "Imported Image".to_string(),
            visible: true,
            locked: false,
            opacity: 1.0,
            data_base64: rgba_bytes_to_base64(&rgba),
        }],
    })
}
