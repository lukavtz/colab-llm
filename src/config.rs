use anyhow::{Context, Result};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum PresetKind {
    #[default]
    Llm,
    Image,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preset {
    pub id: String,
    #[serde(default)]
    pub kind: PresetKind,
    pub name: String,
    pub badge: String,
    pub description: String,
    pub gpu: String,
    pub repo: String,
    pub shard1: String,
    pub ngram: String,
    #[serde(default)]
    pub draft_file: String,
    pub alias: String,
    pub ctx: u32,
    pub np: u32,
    pub kv_unified: bool,
    pub kv_cache: String,
    pub expected_speed: String,
    pub expected_vram: String,
    pub extra_args: String,
}

impl Preset {
    pub fn defaults() -> Vec<Self> {
        vec![
            Self {
                id: "t4-fast".into(),
                kind: PresetKind::Llm,
                name: "T4 Fast".into(),
                badge: "RECOMMENDED".into(),
                description: "Макс. скорость для чата и агентов. Быстрый ngram-IQ4_NL целиком помещается в RAM-кэш Colab.".into(),
                gpu: "T4".into(),
                repo: "Abiray/Qwen4-35B-A3B-GSQ-RCO-Uncensored-abliterated-GGUF".into(),
                shard1: "Qwen4-35B-A3B-Uncensored-GSQ-RCO-IQ2_S-00001-of-00002.gguf".into(),
                ngram: "ngram/Qwen4-35B-A3B-ngram-IQ4_NL.gguf".into(),
                draft_file: String::new(),
                alias: "qwen4-35b-a3b".into(),
                ctx: 49152,
                np: 3,
                kv_unified: true,
                kv_cache: "f16".into(),
                expected_speed: "~30-33 tok/s gen | ~360 tok/s prefill".into(),
                expected_vram: "~13.9 / 15.3 GiB".into(),
                extra_args: String::new(),
            },
            Self {
                id: "t4-quality".into(),
                kind: PresetKind::Llm,
                name: "T4 Quality".into(),
                badge: "ACCURATE".into(),
                description: "Чуть точнее фактологическая память за счёт ngram-Q8_0 (21.8 ГБ). Скорость ниже из-за подкачки с SSD.".into(),
                gpu: "T4".into(),
                repo: "Abiray/Qwen4-35B-A3B-GSQ-RCO-Uncensored-abliterated-GGUF".into(),
                shard1: "Qwen4-35B-A3B-Uncensored-GSQ-RCO-IQ2_S-00001-of-00002.gguf".into(),
                ngram: "ngram/Qwen4-35B-A3B-ngram-Q8_0.gguf".into(),
                draft_file: String::new(),
                alias: "qwen4-35b-a3b".into(),
                ctx: 49152,
                np: 3,
                kv_unified: true,
                kv_cache: "f16".into(),
                expected_speed: "~16-20 tok/s gen | ~360 tok/s prefill".into(),
                expected_vram: "~13.9 / 15.3 GiB".into(),
                extra_args: String::new(),
            },
            Self {
                id: "t4-maxctx".into(),
                kind: PresetKind::Llm,
                name: "T4 Max Context".into(),
                badge: "64K SOLO".into(),
                description: "Максимум контекста под один большой диалог или одного агента (-np 1) без падения скорости.".into(),
                gpu: "T4".into(),
                repo: "Abiray/Qwen4-35B-A3B-GSQ-RCO-Uncensored-abliterated-GGUF".into(),
                shard1: "Qwen4-35B-A3B-Uncensored-GSQ-RCO-IQ2_S-00001-of-00002.gguf".into(),
                ngram: "ngram/Qwen4-35B-A3B-ngram-IQ4_NL.gguf".into(),
                draft_file: String::new(),
                alias: "qwen4-35b-a3b".into(),
                ctx: 65536,
                np: 1,
                kv_unified: true,
                kv_cache: "f16".into(),
                expected_speed: "~30 tok/s gen | 1 active slot".into(),
                expected_vram: "~13.8 / 15.3 GiB".into(),
                extra_args: String::new(),
            },
            Self {
                id: "muse-glimmer-30b".into(),
                kind: PresetKind::Llm,
                name: "Muse Glimmer 30B".into(),
                badge: "RCO+DFLASH".into(),
                description: "Meta Muse Glimmer 1.5 30B Uncensored (RCO 10.65 GB) + lossless dflash-Q4_0 drafter. В 3.8× быстрее старого IQ3_S (11.4 vs 3.0 tok/s, -2.1% Top-1).".into(),
                gpu: "T4".into(),
                repo: "AtomicChat/Muse-Glimmer-1.5-30B-Uncensored-GGUF".into(),
                shard1: "Muse-Glimmer-1.5-30B-Uncensored-RCO-10650M-IQ3_S_RCO.gguf".into(),
                ngram: String::new(),
                draft_file: "dflash-Muse-Glimmer-1.5-30B-Q4_0.gguf".into(),
                alias: "muse-glimmer-1.5-30b".into(),
                ctx: 16384,
                np: 1,
                kv_unified: true,
                kv_cache: "f16".into(),
                expected_speed: "~11.4 tok/s (dflash2 3.8×)".into(),
                expected_vram: "~12.1 / 15.3 GiB".into(),
                extra_args: "-fa on --spec-type draft-dflash2".into(),
            },
            Self {
                id: "wai-illustrious-sdxl".into(),
                kind: PresetKind::Image,
                name: "WAI Studio (IMG)".into(),
                badge: "ANIME".into(),
                description: "WAI-NSFW-Illustrious SDXL (аниме/иллюстрации по тегам) + Native TUI Studio. 0% цензуры.".into(),
                gpu: "T4".into(),
                repo: "dhead/wai-nsfw-illustrious-sdxl-v140-sdxl".into(),
                shard1: String::new(),
                ngram: String::new(),
                draft_file: String::new(),
                alias: "wai-nsfw-illustrious".into(),
                ctx: 0,
                np: 1,
                kv_unified: false,
                kv_cache: "fp16".into(),
                expected_speed: "~22s / 1024x1024".into(),
                expected_vram: "~10.5 / 15.3 GiB".into(),
                extra_args: String::new(),
            },
            Self {
                id: "realvisxl-v5-photo".into(),
                kind: PresetKind::Image,
                name: "RealVisXL V5".into(),
                badge: "PHOTO".into(),
                description: "SG161222/RealVisXL_V5.0 — лучший фотореализм на SDXL (люди, свет, сцены, обычный английский). 0% цензуры.".into(),
                gpu: "T4".into(),
                repo: "SG161222/RealVisXL_V5.0".into(),
                shard1: String::new(),
                ngram: String::new(),
                draft_file: String::new(),
                alias: "realvisxl-v5".into(),
                ctx: 0,
                np: 1,
                kv_unified: false,
                kv_cache: "fp16".into(),
                expected_speed: "~22s / 1024x1024".into(),
                expected_vram: "~10.5 / 15.3 GiB".into(),
                extra_args: String::new(),
            },
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub language: crate::i18n::Language,
    #[serde(default)]
    pub language_selected: bool,
    #[serde(default)]
    pub setup_completed: bool,
    pub session_name: String,
    pub selected_preset: usize,
    pub port: u16,
    pub api_key: String,
    pub server_binary_url: String,
    pub server_binary_path: String,
    pub auto_update_pi: bool,
    pub keep_alive: bool,
    pub keep_alive_secs: u64,
    #[serde(default = "Preset::defaults")]
    pub presets: Vec<Preset>,
    #[serde(default)]
    pub last_base_url: Option<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        let local_bin = detect_local_llama_server()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();

        Self {
            language: crate::i18n::Language::Ru,
            language_selected: false,
            setup_completed: false,
            session_name: "qwen4".into(),
            selected_preset: 0,
            port: 11434,
            api_key: generate_api_key(),
            server_binary_url: String::new(),
            server_binary_path: local_bin,
            auto_update_pi: true,
            keep_alive: true,
            keep_alive_secs: 25,
            presets: Preset::defaults(),
            last_base_url: None,
        }
    }
}

impl AppConfig {
    pub fn config_path() -> Result<PathBuf> {
        let base = dirs::config_dir().context("Could not determine config directory")?;
        Ok(base.join("colab-llm").join("config.toml"))
    }

    pub fn load() -> Result<Self> {
        let path = Self::config_path()?;
        if !path.exists() {
            let cfg = Self::default();
            let _ = cfg.save();
            return Ok(cfg);
        }
        let raw = fs::read_to_string(&path)
            .with_context(|| format!("Failed to read {}", path.display()))?;
        let mut cfg: Self = toml::from_str(&raw)
            .with_context(|| format!("Failed to parse {}", path.display()))?;
        if cfg.presets.is_empty() {
            cfg.presets = Preset::defaults();
        } else {
            for def in Preset::defaults() {
                if let Some(existing) = cfg.presets.iter_mut().find(|p| p.id == def.id) {
                    // Auto-upgrade legacy slow Muse Glimmer IQ3_S preset to fast RCO + dflash2
                    if def.id == "muse-glimmer-30b" && existing.shard1.contains("IQ3_S.gguf") {
                        *existing = def;
                    }
                } else {
                    cfg.presets.push(def);
                }
            }
        }
        if cfg.selected_preset >= cfg.presets.len() {
            cfg.selected_preset = 0;
        }
        if cfg.api_key.trim().is_empty() {
            cfg.api_key = generate_api_key();
        }
        if cfg.server_binary_path.trim().is_empty()
            && let Some(p) = detect_local_llama_server()
        {
            cfg.server_binary_path = p.to_string_lossy().into_owned();
        }
        Ok(cfg)
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let body = toml::to_string_pretty(self)?;
        fs::write(&path, body)?;
        Ok(())
    }

    pub fn active_preset(&self) -> &Preset {
        let idx = self.selected_preset.min(self.presets.len().saturating_sub(1));
        &self.presets[idx]
    }

    pub fn active_preset_mut(&mut self) -> &mut Preset {
        let idx = self.selected_preset.min(self.presets.len().saturating_sub(1));
        &mut self.presets[idx]
    }
}

pub fn generate_api_key() -> String {
    let mut bytes = [0u8; 24];
    rand::rng().fill_bytes(&mut bytes);
    format!("sk-colab-{}", URL_SAFE_NO_PAD.encode(bytes))
}

pub fn detect_local_llama_server() -> Option<PathBuf> {
    let candidates = [
        std::env::current_dir().ok().map(|d| d.join("llama-server")),
        std::env::current_dir()
            .ok()
            .and_then(|d| d.parent().map(|p| p.join("llama-server"))),
        std::env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(|p| p.join("llama-server"))),
        dirs::home_dir().map(|h| h.join("Projects/Tests/GColab/llama-server")),
    ];
    candidates
        .into_iter()
        .flatten()
        .find(|c| is_regular_file(c))
}

fn is_regular_file(p: &Path) -> bool {
    p.metadata().map(|m| m.is_file()).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_presets_present() {
        let presets = Preset::defaults();
        assert_eq!(presets.len(), 6);
        assert_eq!(presets[0].id, "t4-fast");
        assert_eq!(presets[1].id, "t4-quality");
        assert_eq!(presets[2].id, "t4-maxctx");
        assert_eq!(presets[3].id, "muse-glimmer-30b");
        assert_eq!(presets[4].id, "wai-illustrious-sdxl");
        assert_eq!(presets[4].kind, PresetKind::Image);
        assert_eq!(presets[5].id, "realvisxl-v5-photo");
        assert_eq!(presets[5].kind, PresetKind::Image);
        assert_eq!(presets[0].kv_cache, "f16");
        assert!(presets[0].kv_unified);
    }

    #[test]
    fn api_key_format() {
        let key = generate_api_key();
        assert!(key.starts_with("sk-colab-"));
        assert!(key.len() > 25);
    }
}
