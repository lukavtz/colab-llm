use crate::platform::find_in_path;
use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;

pub fn is_pi_installed() -> bool {
    find_in_path("pi").is_some()
}

pub fn pi_agent_dir() -> Option<PathBuf> {
    dirs::home_dir().map(|h| h.join(".pi").join("agent"))
}

pub fn update_pi_config(
    base_url: &str,
    api_key: &str,
    model_id: &str,
    display_name: &str,
    context_window: u32,
) -> Result<PathBuf> {
    let dir = pi_agent_dir().context("Could not resolve ~/.pi/agent")?;
    fs::create_dir_all(&dir)?;

    let models_path = dir.join("models.json");
    let mut models_root = if models_path.exists() {
        let raw = fs::read_to_string(&models_path)?;
        serde_json::from_str::<Value>(&raw).unwrap_or_else(|_| json!({}))
    } else {
        json!({})
    };

    if !models_root.is_object() {
        models_root = json!({});
    }
    let root_obj = models_root.as_object_mut().unwrap();
    root_obj
        .entry("$schema")
        .or_insert_with(|| json!("https://pi.dev/schemas/models.schema.json"));

    let providers = root_obj
        .entry("providers")
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .context("providers is not an object")?;

    let max_tokens = (context_window / 4).clamp(4096, 16384);
    providers.insert(
        "colab".into(),
        json!({
            "name": "Google Colab (llama.cpp)",
            "baseUrl": base_url,
            "api": "openai-completions",
            "apiKey": api_key,
            "authHeader": true,
            "models": [
                {
                    "id": model_id,
                    "name": display_name,
                    "reasoning": true,
                    "input": ["text"],
                    "contextWindow": context_window,
                    "maxTokens": max_tokens,
                    "cost": {
                        "input": 0,
                        "output": 0,
                        "cacheRead": 0,
                        "cacheWrite": 0
                    },
                    "compat": {
                        "supportsDeveloperRole": false,
                        "supportsStore": false,
                        "maxTokensField": "max_tokens",
                        "thinkingFormat": "qwen-chat-template"
                    }
                }
            ]
        }),
    );

    fs::write(&models_path, serde_json::to_string_pretty(&models_root)?)?;

    let settings_path = dir.join("settings.json");
    let mut settings_root = if settings_path.exists() {
        let raw = fs::read_to_string(&settings_path)?;
        serde_json::from_str::<Value>(&raw).unwrap_or_else(|_| json!({}))
    } else {
        json!({})
    };
    if !settings_root.is_object() {
        settings_root = json!({});
    }
    let sobj = settings_root.as_object_mut().unwrap();
    sobj.insert("defaultProvider".into(), json!("colab"));
    sobj.insert("defaultModel".into(), json!(model_id));
    fs::write(&settings_path, serde_json::to_string_pretty(&settings_root)?)?;

    Ok(models_path)
}
