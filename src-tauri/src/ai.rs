use base64::{engine::general_purpose, Engine as _};
use tauri::Emitter;

use crate::models::{AiProgressEvent, RawSpriteView};

const DEFAULT_T2I_MODEL: &str = "fal-ai/qwen-image-2512";
const DEFAULT_EDIT_MODEL: &str = "fal-ai/qwen-image-edit-2511";

fn emit_progress(app: &tauri::AppHandle, progress: u8, status: impl Into<String>) {
    let _ = app.emit(
        "ai-progress",
        AiProgressEvent {
            progress,
            status: status.into(),
        },
    );
}

fn build_style_prompt(user_prompt: &str, style_preset: &str, is_character: bool) -> String {
    let base = user_prompt.trim();
    let style_suffix = match style_preset {
        "rpg-16bit" => {
            "16-bit retro RPG pixel art game sprite, clean bold dark outlines, vibrant flat shading, crisp edges, orthographic view"
        }
        "platformer" => {
            "2D side-scrolling indie platformer pixel art sprite, clear silhouette, vibrant limited color palette, crisp pixel style"
        }
        "chibi" => {
            "cute chibi 2D game character sprite, big expressive head, clean proportions, flat cel shading, bold readable silhouette"
        }
        "item-icon" => {
            "2D RPG game item icon, centered, clean bold outline, vibrant readable colors, crisp game asset"
        }
        _ => "2D game asset sprite, clean readable silhouette, vibrant colors",
    };

    if is_character {
        format!(
            "{}, {}, single full-body character facing straight forward (front view), standing neutral pose, centered, isolated on a pure solid flat white background, NO floor shadow, NO scenery, NO extra characters, NO text",
            base, style_suffix
        )
    } else {
        format!(
            "{}, {}, centered, isolated on a pure solid flat white background, NO floor shadow, NO background scenery, NO text",
            base, style_suffix
        )
    }
}

fn build_turnaround_edit_prompt(target_view: &str, style_preset: &str) -> String {
    let view_desc = match target_view {
        "Front" => "facing straight forward (front view), full body standing neutral pose",
        "Back" => "facing directly away (back view showing the back of head, cape/back, and heels), full body standing neutral pose",
        "Left" => "strict left-facing side profile view (facing left, 90-degree side profile), full body standing neutral pose",
        _ => "facing straight forward (front view), full body standing neutral pose",
    };

    let style_hint = match style_preset {
        "rpg-16bit" => "16-bit retro RPG sprite style, clean outlines, flat vibrant colors",
        "platformer" => "2D indie platformer sprite style, crisp silhouette",
        "chibi" => "cute chibi game character sprite style",
        _ => "exact same 2D game sprite art style",
    };

    format!(
        "Turn this exact same character to {}. Keep identical character design, outfit, colors, accessories, height, and proportions in {}. Single centered full-body character isolated on a pure solid flat white background, NO shadow, NO extra characters, NO text.",
        view_desc, style_hint
    )
}

/// Unified async caller for Hugging Face Router (fal-ai provider endpoints & standard hf-inference)
async fn call_hf_router_api(
    client: &reqwest::Client,
    api_key: &str,
    model_id: &str,
    prompt: &str,
    input_image_b64: Option<&str>,
) -> Result<Vec<u8>, String> {
    let token = api_key.trim();
    if token.is_empty() {
        return Err("Hugging Face Access Token is required. Please configure it in Settings.".to_string());
    }

    let model = model_id.trim();
    if model.starts_with("fal-ai/") {
        let url = format!("https://router.huggingface.co/fal-ai/{}?_subdomain=queue", model);

        let body = if let Some(b64) = input_image_b64 {
            let data_uri = if b64.starts_with("data:") {
                b64.to_string()
            } else {
                format!("data:image/png;base64,{}", b64)
            };
            serde_json::json!({
                "prompt": prompt,
                "image_urls": [data_uri],
                "image_size": "square_hd"
            })
        } else {
            serde_json::json!({
                "prompt": prompt,
                "image_size": "square_hd"
            })
        };

        let res = client
            .post(&url)
            .header("Authorization", format!("Bearer {}", token))
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("Hugging Face connection error: {}", e))?;

        if !res.status().is_success() {
            let status = res.status();
            let err_body = res.text().await.unwrap_or_default();
            return Err(format!("HF Router ({}) error ({}): {}", model, status, err_body));
        }

        let content_type = res
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        let res_bytes = res
            .bytes()
            .await
            .map(|b| b.to_vec())
            .map_err(|e| format!("Failed to read HF response: {}", e))?;

        if !content_type.contains("application/json") && !res_bytes.starts_with(b"{") {
            return Ok(res_bytes);
        }

        let mut json: serde_json::Value = serde_json::from_slice(&res_bytes)
            .map_err(|e| format!("Failed to parse HF JSON response: {}", e))?;

        if json["status"] == "IN_QUEUE" || json["status"] == "IN_PROGRESS" {
            let status_url = json["status_url"]
                .as_str()
                .ok_or_else(|| "HF queue response missing status_url".to_string())?
                .to_string();
            let mut response_url = json["response_url"].as_str().map(|s| s.to_string());

            let mut completed = false;
            for _ in 0..60 {
                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                let poll_res = client
                    .get(&status_url)
                    .header("Authorization", format!("Bearer {}", token))
                    .send()
                    .await
                    .map_err(|e| format!("HF queue polling error: {}", e))?;

                if let Ok(poll_json) = poll_res.json::<serde_json::Value>().await {
                    if let Some(ru) = poll_json["response_url"].as_str() {
                        response_url = Some(ru.to_string());
                    }
                    let st = poll_json["status"].as_str().unwrap_or("");
                    if st == "COMPLETED" {
                        json = poll_json;
                        completed = true;
                        break;
                    } else if st == "FAILED" {
                        return Err(format!("HF generation failed: {}", poll_json));
                    }
                }
            }

            if !completed {
                return Err("HF generation timed out in queue (120s).".to_string());
            }

            let has_images = json["images"][0]["url"].is_string()
                || json["image"]["url"].is_string()
                || json["url"].is_string();

            if !has_images {
                if let Some(ru) = response_url {
                    let final_res = client
                        .get(&ru)
                        .header("Authorization", format!("Bearer {}", token))
                        .send()
                        .await
                        .map_err(|e| format!("Failed to fetch HF queue result: {}", e))?;
                    if !final_res.status().is_success() {
                        let st = final_res.status();
                        let txt = final_res.text().await.unwrap_or_default();
                        return Err(format!("HF result fetch error ({}): {}", st, txt));
                    }
                    json = final_res
                        .json::<serde_json::Value>()
                        .await
                        .map_err(|e| format!("Failed to parse HF final result JSON: {}", e))?;
                }
            }
        }

        let found_url = json["images"][0]["url"]
            .as_str()
            .or_else(|| json["image"]["url"].as_str())
            .or_else(|| json["url"].as_str());

        if let Some(img_url) = found_url {
            let img_res = client
                .get(img_url)
                .send()
                .await
                .map_err(|e| format!("Failed to download generated image: {}", e))?;
            if !img_res.status().is_success() {
                return Err(format!("Failed to download image ({})", img_res.status()));
            }
            return img_res
                .bytes()
                .await
                .map(|b| b.to_vec())
                .map_err(|e| format!("Failed to read image bytes: {}", e));
        }

        if let Some(err) = json["error"].as_str().or_else(|| json["detail"].as_str()) {
            return Err(format!("HF API Error: {}", err));
        }

        Err(format!("HF API returned unexpected payload: {}", json))
    } else {
        let url = format!("https://router.huggingface.co/hf-inference/models/{}", model);
        let body = if let Some(b64) = input_image_b64 {
            serde_json::json!({
                "inputs": b64,
                "parameters": { "prompt": prompt }
            })
        } else {
            serde_json::json!({
                "inputs": prompt,
                "parameters": { "width": 1024, "height": 1024 }
            })
        };

        let res = client
            .post(&url)
            .header("Authorization", format!("Bearer {}", token))
            .header("Accept", "image/png")
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("HF Inference connection error: {}", e))?;

        if !res.status().is_success() {
            let status = res.status();
            let err_body = res.text().await.unwrap_or_default();
            return Err(format!("HF Inference ({}) error ({}): {}", model, status, err_body));
        }

        res.bytes()
            .await
            .map(|b| b.to_vec())
            .map_err(|e| format!("Failed to read HF Inference image bytes: {}", e))
    }
}

/// Generate raw high-resolution sprite view(s) from text using Hugging Face Qwen models.
#[tauri::command]
pub async fn ai_generate_raw_sprites(
    app: tauri::AppHandle,
    prompt: String,
    style_preset: String,
    multi_angle: bool,
    api_key: String,
    t2i_model: String,
    edit_model: String,
) -> Result<Vec<RawSpriteView>, String> {
    let t2i = if t2i_model.trim().is_empty() {
        DEFAULT_T2I_MODEL
    } else {
        t2i_model.trim()
    };
    let edit = if edit_model.trim().is_empty() {
        DEFAULT_EDIT_MODEL
    } else {
        edit_model.trim()
    };

    let client = reqwest::Client::builder()
        .user_agent("PixelDrawer/0.2")
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|e| format!("Failed to build HTTP client: {}", e))?;

    if !multi_angle {
        emit_progress(&app, 15, format!("Generating sprite ({})...", t2i));
        let full_prompt = build_style_prompt(&prompt, &style_preset, false);
        let bytes = call_hf_router_api(&client, &api_key, t2i, &full_prompt, None).await?;
        emit_progress(&app, 100, "Generation complete!");
        return Ok(vec![RawSpriteView {
            name: format!("AI: {}", prompt.trim().chars().take(24).collect::<String>()),
            image_base64: general_purpose::STANDARD.encode(&bytes),
            mirror_name: None,
        }]);
    }

    emit_progress(&app, 10, format!("Step 1/3: Generating Front view ({})...", t2i));
    let front_prompt = build_style_prompt(&prompt, &style_preset, true);
    let front_bytes = call_hf_router_api(&client, &api_key, t2i, &front_prompt, None).await?;
    let front_b64 = general_purpose::STANDARD.encode(&front_bytes);

    emit_progress(&app, 42, format!("Step 2/3: Generating Side view ({})...", edit));
    let side_prompt = build_turnaround_edit_prompt("Left", &style_preset);
    let side_bytes =
        call_hf_router_api(&client, &api_key, edit, &side_prompt, Some(&front_b64)).await?;
    let side_b64 = general_purpose::STANDARD.encode(&side_bytes);

    emit_progress(&app, 74, format!("Step 3/3: Generating Back view ({})...", edit));
    let back_prompt = build_turnaround_edit_prompt("Back", &style_preset);
    let back_bytes =
        call_hf_router_api(&client, &api_key, edit, &back_prompt, Some(&front_b64)).await?;
    let back_b64 = general_purpose::STANDARD.encode(&back_bytes);

    emit_progress(&app, 100, "All 4 views ready!");

    Ok(vec![
        RawSpriteView {
            name: "Front".to_string(),
            image_base64: front_b64,
            mirror_name: None,
        },
        RawSpriteView {
            name: "Left".to_string(),
            image_base64: side_b64,
            mirror_name: Some("Right".to_string()),
        },
        RawSpriteView {
            name: "Back".to_string(),
            image_base64: back_b64,
            mirror_name: None,
        },
    ])
}

/// Generate missing orthogonal views from an uploaded character image using Qwen Image Edit.
#[tauri::command]
pub async fn ai_generate_4way_from_image(
    app: tauri::AppHandle,
    base64_image: String,
    current_direction: String,
    style_preset: String,
    api_key: String,
    edit_model: String,
) -> Result<Vec<RawSpriteView>, String> {
    let edit = if edit_model.trim().is_empty() {
        DEFAULT_EDIT_MODEL
    } else {
        edit_model.trim()
    };

    let client = reqwest::Client::builder()
        .user_agent("PixelDrawer/0.2")
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|e| format!("Failed to build HTTP client: {}", e))?;

    let mut front_b64: Option<String> = None;
    let mut left_b64: Option<String> = None;
    let mut back_b64: Option<String> = None;

    match current_direction.as_str() {
        "Front" => front_b64 = Some(base64_image.clone()),
        "Back" => back_b64 = Some(base64_image.clone()),
        "Left" => left_b64 = Some(base64_image.clone()),
        "Right" => {
            let bytes = general_purpose::STANDARD
                .decode(&base64_image)
                .map_err(|e| format!("Invalid input image base64: {}", e))?;
            let img = image::load_from_memory(&bytes)
                .map_err(|e| format!("Failed to decode input image: {}", e))?
                .fliph();
            let mut buf = std::io::Cursor::new(Vec::new());
            img.write_to(&mut buf, image::ImageFormat::Png)
                .map_err(|e| format!("Failed to encode flipped image: {}", e))?;
            left_b64 = Some(general_purpose::STANDARD.encode(buf.into_inner()));
        }
        _ => front_b64 = Some(base64_image.clone()),
    }

    let mut step = 1u8;
    if front_b64.is_none() {
        emit_progress(&app, 20, format!("Step {}/2: Generating Front view ({})...", step, edit));
        let p = build_turnaround_edit_prompt("Front", &style_preset);
        let bytes = call_hf_router_api(&client, &api_key, edit, &p, Some(&base64_image)).await?;
        front_b64 = Some(general_purpose::STANDARD.encode(&bytes));
        step += 1;
    }

    if left_b64.is_none() {
        emit_progress(
            &app,
            if step == 1 { 25 } else { 60 },
            format!("Step {}/2: Generating Side view ({})...", step, edit),
        );
        let p = build_turnaround_edit_prompt("Left", &style_preset);
        let bytes = call_hf_router_api(&client, &api_key, edit, &p, Some(&base64_image)).await?;
        left_b64 = Some(general_purpose::STANDARD.encode(&bytes));
        step += 1;
    }

    if back_b64.is_none() {
        emit_progress(&app, 65, format!("Step {}/2: Generating Back view ({})...", step, edit));
        let p = build_turnaround_edit_prompt("Back", &style_preset);
        let bytes = call_hf_router_api(&client, &api_key, edit, &p, Some(&base64_image)).await?;
        back_b64 = Some(general_purpose::STANDARD.encode(&bytes));
    }

    emit_progress(&app, 100, "All 4 views ready!");

    Ok(vec![
        RawSpriteView {
            name: "Front".to_string(),
            image_base64: front_b64.unwrap(),
            mirror_name: None,
        },
        RawSpriteView {
            name: "Left".to_string(),
            image_base64: left_b64.unwrap(),
            mirror_name: Some("Right".to_string()),
        },
        RawSpriteView {
            name: "Back".to_string(),
            image_base64: back_b64.unwrap(),
            mirror_name: None,
        },
    ])
}
