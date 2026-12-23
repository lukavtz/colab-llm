use crate::config::PresetKind;
use crate::pipeline::PipelineEvent;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Instant;
use tokio::process::Command;
use tokio::sync::mpsc;

pub const RATIOS: &[(&str, u32, u32)] = &[
    ("1:1", 1024, 1024),
    ("3:4", 832, 1216),
    ("4:3", 1216, 832),
    ("9:16", 768, 1344),
    ("16:9", 1344, 768),
];

pub const QUALITY_CHIPS: &[(&str, &str)] = &[
    ("masterpiece", "masterpiece, best quality, amazing quality"),
    ("ultra-detailed", "absurdres, ultra-detailed"),
    ("cinematic", "cinematic lighting, dramatic shadows"),
    ("bokeh", "depth of field, bokeh"),
];

#[derive(Debug, Clone)]
pub struct GeneratedImage {
    pub path: PathBuf,
    #[allow(dead_code)]
    pub prompt: String,
    pub width: u32,
    pub height: u32,
    pub steps: u32,
    pub seed: i64,
    pub elapsed_s: f64,
}

#[derive(Debug, Clone)]
pub struct ImageStudioState {
    pub focus: usize,
    pub editing: bool,
    pub edit_buf: String,
    pub prompt: String,
    pub negative: String,
    pub ratio_idx: usize,
    pub steps: u32,
    pub cfg: f32,
    pub seed: i64,
    pub chips: [bool; 4],
    pub generating: bool,
    pub gen_started: Option<Instant>,
    pub last_error: Option<String>,
    pub gallery: Vec<GeneratedImage>,
    pub gallery_idx: usize,
    pub generate_requested: bool,
}

impl Default for ImageStudioState {
    fn default() -> Self {
        Self {
            focus: 0,
            editing: false,
            edit_buf: String::new(),
            prompt: "1girl, solo, silver hair, glowing blue eyes, cyberpunk jacket, rainy neon Tokyo street at night".into(),
            negative: "lowres, bad anatomy, bad hands, worst quality, low quality, blurry, watermark, text".into(),
            ratio_idx: 0,
            steps: 24,
            cfg: 6.0,
            seed: -1,
            chips: [true, false, false, false],
            generating: false,
            gen_started: None,
            last_error: None,
            gallery: Vec::new(),
            gallery_idx: 0,
            generate_requested: false,
        }
    }
}

impl ImageStudioState {
    pub fn full_prompt(&self) -> String {
        let mut parts: Vec<&str> = Vec::new();
        for (i, enabled) in self.chips.iter().enumerate() {
            if *enabled {
                parts.push(QUALITY_CHIPS[i].1);
            }
        }
        if !self.prompt.trim().is_empty() {
            parts.push(self.prompt.trim());
        }
        parts.join(", ")
    }

    pub fn resolution(&self) -> (u32, u32) {
        let r = RATIOS[self.ratio_idx.min(RATIOS.len() - 1)];
        (r.1, r.2)
    }

    pub fn ratio_label(&self) -> &'static str {
        RATIOS[self.ratio_idx.min(RATIOS.len() - 1)].0
    }
}

#[derive(Serialize)]
struct GenPayload {
    prompt: String,
    negative_prompt: String,
    width: u32,
    height: u32,
    steps: u32,
    cfg: f32,
    seed: i64,
}

#[derive(Deserialize)]
struct GenResponse {
    image_base64: String,
    width: u32,
    height: u32,
    steps: u32,
    seed: i64,
    elapsed_s: f64,
}

pub fn output_dir() -> PathBuf {
    let base = dirs::picture_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("colab-llm")
}

pub fn open_image_file(path: &PathBuf) {
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open")
        .arg(path)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();

    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("cmd")
        .args(["/C", "start", ""])
        .arg(path)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();

    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open")
        .arg(path)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

pub struct ImageGenRequest {
    pub raw_base_url: String,
    pub api_key: String,
    pub prompt: String,
    pub negative_prompt: String,
    pub width: u32,
    pub height: u32,
    pub steps: u32,
    pub cfg: f32,
    pub seed: i64,
}

pub async fn run_generate_image(
    req: ImageGenRequest,
    tx: mpsc::UnboundedSender<PipelineEvent>,
) {
    let clean_url = req
        .raw_base_url
        .split('?')
        .next()
        .unwrap_or(&req.raw_base_url)
        .trim_end_matches('/')
        .to_string();
    let endpoint = format!("{clean_url}/api/generate");

    let payload = GenPayload {
        prompt: req.prompt.clone(),
        negative_prompt: req.negative_prompt,
        width: req.width,
        height: req.height,
        steps: req.steps,
        cfg: req.cfg,
        seed: req.seed,
    };
    let body = match serde_json::to_string(&payload) {
        Ok(b) => b,
        Err(e) => {
            let _ = tx.send(PipelineEvent::ImageFailed(format!("JSON error: {e}")));
            return;
        }
    };

    let base_args = [
        "-sS",
        "--max-time",
        "180",
        "-w",
        "\n%{http_code}",
        "-X",
        "POST",
        &endpoint,
        "-H",
        "Content-Type: application/json",
        "-H",
        &format!("X-API-Key: {}", req.api_key),
        "--data-binary",
        &body,
    ];

    let mut output = match Command::new("curl")
        .args(base_args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
    {
        Ok(o) => o,
        Err(e) => {
            let _ = tx.send(PipelineEvent::ImageFailed(format!("curl failed: {e}")));
            return;
        }
    };

    // Fallback to Cloudflare DoH if local DNS has stale negative cache for new trycloudflare.com URLs
    if !output.status.success()
        && output.status.code() == Some(6)
        && let Ok(retry) = Command::new("curl")
            .args(["--doh-url", "https://1.1.1.1/dns-query"])
            .args(base_args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await
    {
        output = retry;
    }

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        let _ = tx.send(PipelineEvent::ImageFailed(format!("curl error: {}", err.trim())));
        return;
    }

    let raw = String::from_utf8_lossy(&output.stdout);
    let (json_part, code_part) = match raw.rsplit_once('\n') {
        Some((j, c)) => (j, c.trim()),
        None => (raw.as_ref(), "0"),
    };

    if code_part != "200" {
        let snippet: String = json_part.chars().take(180).collect();
        let _ = tx.send(PipelineEvent::ImageFailed(format!("HTTP {code_part}: {snippet}")));
        return;
    }

    let parsed: GenResponse = match serde_json::from_str(json_part) {
        Ok(p) => p,
        Err(e) => {
            let _ = tx.send(PipelineEvent::ImageFailed(format!("Bad response JSON: {e}")));
            return;
        }
    };

    let bytes = match STANDARD.decode(parsed.image_base64.trim()) {
        Ok(b) => b,
        Err(e) => {
            let _ = tx.send(PipelineEvent::ImageFailed(format!("Base64 decode error: {e}")));
            return;
        }
    };

    let dir = output_dir();
    if let Err(e) = std::fs::create_dir_all(&dir) {
        let _ = tx.send(PipelineEvent::ImageFailed(format!("mkdir failed: {e}")));
        return;
    }
    let filename = format!("wai_{}_{}x{}.png", parsed.seed, parsed.width, parsed.height);
    let path = dir.join(filename);
    if let Err(e) = std::fs::write(&path, &bytes) {
        let _ = tx.send(PipelineEvent::ImageFailed(format!("write failed: {e}")));
        return;
    }

    let _ = tx.send(PipelineEvent::ImageGenerated(GeneratedImage {
        path,
        prompt: req.prompt,
        width: parsed.width,
        height: parsed.height,
        steps: parsed.steps,
        seed: parsed.seed,
        elapsed_s: parsed.elapsed_s,
    }));
}

pub fn is_image_mode(kind: PresetKind) -> bool {
    kind == PresetKind::Image
}
