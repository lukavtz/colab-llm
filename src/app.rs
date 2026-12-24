use crate::colab::VmMetrics;
use crate::config::AppConfig;
use crate::i18n::{step_titles, Language};
use crate::image_studio::ImageStudioState;
use crate::pipeline::{PipelineEvent, StepState};
use std::collections::VecDeque;
use std::time::Instant;

pub const MAX_LOGS: usize = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Language,
    Wizard,
    Home,
    Settings,
    Deploy,
    Dashboard,
    ImageStudio,
}

#[derive(Debug, Clone)]
pub struct StepStatus {
    pub title: &'static str,
    pub state: StepState,
    pub detail: Option<String>,
}

#[derive(Debug, Clone)]
pub struct OAuthModal {
    pub url: String,
    pub input: String,
}

#[derive(Debug, Clone)]
pub struct SettingsField {
    pub kind: FieldKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    Language,
    SessionName,
    Gpu,
    Ctx,
    Np,
    KvCache,
    KvUnified,
    Ngram,
    Alias,
    ApiKey,
    ServerUrl,
    ServerPath,
    AutoPi,
    KeepAlive,
}

pub const SETTINGS_FIELDS: &[SettingsField] = &[
    SettingsField { kind: FieldKind::Language },
    SettingsField { kind: FieldKind::SessionName },
    SettingsField { kind: FieldKind::Gpu },
    SettingsField { kind: FieldKind::Ctx },
    SettingsField { kind: FieldKind::Np },
    SettingsField { kind: FieldKind::KvCache },
    SettingsField { kind: FieldKind::KvUnified },
    SettingsField { kind: FieldKind::Ngram },
    SettingsField { kind: FieldKind::Alias },
    SettingsField { kind: FieldKind::ApiKey },
    SettingsField { kind: FieldKind::ServerUrl },
    SettingsField { kind: FieldKind::ServerPath },
    SettingsField { kind: FieldKind::AutoPi },
    SettingsField { kind: FieldKind::KeepAlive },
];

pub fn settings_label(lang: Language, kind: FieldKind) -> &'static str {
    match (lang, kind) {
        (Language::Ru, FieldKind::Language) => "Язык / Language",
        (Language::Ru, FieldKind::SessionName) => "Имя сессии",
        (Language::Ru, FieldKind::Gpu) => "Тип GPU",
        (Language::Ru, FieldKind::Ctx) => "Контекстное окно",
        (Language::Ru, FieldKind::Np) => "Слоты (-np)",
        (Language::Ru, FieldKind::KvCache) => "Тип KV-кэша",
        (Language::Ru, FieldKind::KvUnified) => "Единый KV-кэш",
        (Language::Ru, FieldKind::Ngram) => "N-gram шард",
        (Language::Ru, FieldKind::Alias) => "Алиас модели",
        (Language::Ru, FieldKind::ApiKey) => "API-ключ",
        (Language::Ru, FieldKind::ServerUrl) => "URL llama-server",
        (Language::Ru, FieldKind::ServerPath) => "Лок. llama-server",
        (Language::Ru, FieldKind::AutoPi) => "Автонастройка pi",
        (Language::Ru, FieldKind::KeepAlive) => "Keep-Alive",
        (Language::En, FieldKind::Language) => "Language / Язык",
        (Language::En, FieldKind::SessionName) => "Session Name",
        (Language::En, FieldKind::Gpu) => "GPU Type",
        (Language::En, FieldKind::Ctx) => "Context Window",
        (Language::En, FieldKind::Np) => "Slots (-np)",
        (Language::En, FieldKind::KvCache) => "KV Cache Type",
        (Language::En, FieldKind::KvUnified) => "Unified KV",
        (Language::En, FieldKind::Ngram) => "N-gram Shard",
        (Language::En, FieldKind::Alias) => "Model Alias",
        (Language::En, FieldKind::ApiKey) => "API Key",
        (Language::En, FieldKind::ServerUrl) => "llama-server URL",
        (Language::En, FieldKind::ServerPath) => "Local llama-server",
        (Language::En, FieldKind::AutoPi) => "Auto-update pi",
        (Language::En, FieldKind::KeepAlive) => "Keep-Alive",
    }
}

pub struct App {
    pub config: AppConfig,
    pub screen: Screen,
    pub tick: u64,
    pub should_quit: bool,
    pub quit_modal: bool,
    pub toast: Option<(String, Instant)>,

    // Deploy state
    pub steps: Vec<StepStatus>,
    pub logs: VecDeque<String>,
    pub deploy_started: Option<Instant>,
    pub deploy_failed: Option<String>,
    pub deploy_running: bool,
    pub oauth_modal: Option<OAuthModal>,

    // Dashboard state
    pub base_url: Option<String>,
    pub metrics: Option<VmMetrics>,
    pub metrics_err: Option<String>,
    pub last_poll: Option<Instant>,
    pub pi_updated: bool,
    pub launch_pi_requested: bool,
    pub stop_in_progress: bool,

    // Settings state
    pub settings_idx: usize,
    pub editing: bool,
    pub edit_buf: String,
    pub return_screen: Screen,

    // First-run wizard state
    pub wizard_step: usize,
    pub wizard_editing: bool,
    pub wizard_buf: String,

    // Native TUI Image Studio state
    pub studio: ImageStudioState,

    // Background triggers
    pub start_deploy_requested: bool,
    pub start_reconfigure_requested: bool,
    pub stop_vm_requested: bool,
    pub submit_oauth_code: Option<String>,
}

impl App {
    pub fn new(config: AppConfig) -> Self {
        let base_url = config.last_base_url.clone();
        let initial_screen = if !config.language_selected {
            Screen::Language
        } else if !config.setup_completed {
            Screen::Wizard
        } else {
            Screen::Home
        };
        let lang = config.language;
        Self {
            config,
            screen: initial_screen,
            tick: 0,
            should_quit: false,
            quit_modal: false,
            toast: None,
            steps: Self::fresh_steps_for(lang, false),
            logs: VecDeque::with_capacity(MAX_LOGS),
            deploy_started: None,
            deploy_failed: None,
            deploy_running: false,
            oauth_modal: None,
            base_url,
            metrics: None,
            metrics_err: None,
            last_poll: None,
            pi_updated: false,
            launch_pi_requested: false,
            stop_in_progress: false,
            settings_idx: 0,
            editing: false,
            edit_buf: String::new(),
            return_screen: Screen::Home,
            wizard_step: 0,
            wizard_editing: false,
            wizard_buf: String::new(),
            studio: ImageStudioState::default(),
            start_deploy_requested: false,
            start_reconfigure_requested: false,
            stop_vm_requested: false,
            submit_oauth_code: None,
        }
    }

    pub fn fresh_steps_for(lang: Language, is_image: bool) -> Vec<StepStatus> {
        let titles = step_titles(lang, is_image);
        titles
            .iter()
            .map(|t| StepStatus {
                title: t,
                state: StepState::Pending,
                detail: None,
            })
            .collect()
    }

    pub fn set_toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
    }

    pub fn active_toast(&self) -> Option<&str> {
        if let Some((ref msg, at)) = self.toast
            && at.elapsed().as_secs() < 4
        {
            return Some(msg.as_str());
        }
        None
    }

    pub fn push_log(&mut self, line: impl Into<String>) {
        if self.logs.len() >= MAX_LOGS {
            self.logs.pop_front();
        }
        self.logs.push_back(line.into());
    }

    pub fn begin_deploy(&mut self) {
        let is_image = self.config.active_preset().kind == crate::config::PresetKind::Image;
        self.steps = Self::fresh_steps_for(self.config.language, is_image);
        self.logs.clear();
        self.deploy_started = Some(Instant::now());
        self.deploy_failed = None;
        self.deploy_running = true;
        self.oauth_modal = None;
        self.screen = Screen::Deploy;
    }

    pub fn handle_pipeline_event(&mut self, ev: PipelineEvent) {
        match ev {
            PipelineEvent::Step(idx, state, detail) => {
                if let Some(s) = self.steps.get_mut(idx) {
                    s.state = state;
                    if detail.is_some() {
                        s.detail = detail;
                    }
                }
            }
            PipelineEvent::Log(line) => self.push_log(line),
            PipelineEvent::OAuthPrompt(url) => {
                self.oauth_modal = Some(OAuthModal {
                    url,
                    input: String::new(),
                });
            }
            PipelineEvent::OAuthCleared => {
                self.oauth_modal = None;
            }
            PipelineEvent::Finished {
                base_url,
                test_tps,
                pi_updated,
            } => {
                self.deploy_running = false;
                self.base_url = Some(base_url.clone());
                self.config.last_base_url = Some(base_url);
                let _ = self.config.save();
                self.pi_updated = pi_updated;
                let is_image = self.config.active_preset().kind == crate::config::PresetKind::Image;
                self.screen = if is_image {
                    Screen::ImageStudio
                } else {
                    Screen::Dashboard
                };
                let lang = self.config.language;
                if is_image {
                    self.set_toast(lang.pick(
                        "Студия готова! Жми [g] для генерации (Keep-Alive ВКЛ)",
                        "Studio ready! Press [g] to generate (Keep-Alive ON)",
                    ));
                } else if let Some(tps) = test_tps {
                    self.set_toast(match lang {
                        Language::Ru => format!("Готово! Тестовая скорость: {tps:.1} ток/с"),
                        Language::En => format!("Ready! Test speed: {tps:.1} tok/s"),
                    });
                } else {
                    self.set_toast(lang.pick(
                        "Сервер Colab LLM запущен!",
                        "Colab LLM server is live!",
                    ));
                }
            }
            PipelineEvent::Failed(err) => {
                self.deploy_running = false;
                self.deploy_failed = Some(err);
                for s in &mut self.steps {
                    if s.state == StepState::Running {
                        s.state = StepState::Failed;
                    }
                }
            }
            PipelineEvent::Metrics(m) => {
                if let Some(ref url) = m.base_url
                    && self.base_url.is_none()
                {
                    self.base_url = Some(url.clone());
                }
                self.metrics = Some(m);
                self.metrics_err = None;
                self.last_poll = Some(Instant::now());
            }
            PipelineEvent::MetricsError(err) => {
                self.metrics_err = Some(err);
                self.last_poll = Some(Instant::now());
            }
            PipelineEvent::SessionStopped => {
                self.stop_in_progress = false;
                self.metrics = None;
                self.base_url = None;
                self.config.last_base_url = None;
                let _ = self.config.save();
                self.screen = Screen::Home;
                self.set_toast(self.config.language.pick(
                    "Colab VM остановлена.",
                    "Colab VM stopped.",
                ));
            }
            PipelineEvent::ImageGenerated(img) => {
                self.studio.generating = false;
                self.studio.gen_started = None;
                self.studio.last_error = None;
                let fname = img
                    .path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                let msg = match self.config.language {
                    Language::Ru => format!("Сохранено: {fname} ({:.1}с)", img.elapsed_s),
                    Language::En => format!("Saved {fname} ({:.1}s)", img.elapsed_s),
                };
                self.studio.gallery.insert(0, img);
                self.studio.gallery_idx = 0;
                self.set_toast(msg);
            }
            PipelineEvent::ImageFailed(err) => {
                self.studio.generating = false;
                self.studio.gen_started = None;
                self.studio.last_error = Some(err.clone());
                let msg = match self.config.language {
                    Language::Ru => format!("Ошибка генерации: {err}"),
                    Language::En => format!("Image error: {err}"),
                };
                self.set_toast(msg);
            }
        }
    }

    pub fn field_value(&self, kind: FieldKind) -> String {
        let lang = self.config.language;
        let p = self.config.active_preset();
        match kind {
            FieldKind::Language => format!("◀ {} ▶", lang.display_name()),
            FieldKind::SessionName => self.config.session_name.clone(),
            FieldKind::Gpu => p.gpu.clone(),
            FieldKind::Ctx => format!("{} ({}K)", p.ctx, p.ctx / 1024),
            FieldKind::Np => p.np.to_string(),
            FieldKind::KvCache => p.kv_cache.clone(),
            FieldKind::KvUnified => lang.on_off(p.kv_unified).into(),
            FieldKind::Ngram => {
                if p.ngram.trim().is_empty() {
                    lang.pick("(нет — один шард)", "(none — single shard)").into()
                } else {
                    p.ngram.clone()
                }
            }
            FieldKind::Alias => p.alias.clone(),
            FieldKind::ApiKey => self.config.api_key.clone(),
            FieldKind::ServerUrl => {
                if self.config.server_binary_url.is_empty() {
                    lang.pick("(не задано — локальный файл)", "(not set — uses local)")
                        .into()
                } else {
                    self.config.server_binary_url.clone()
                }
            }
            FieldKind::ServerPath => {
                if self.config.server_binary_path.is_empty() {
                    lang.pick("(не найден)", "(not found)").into()
                } else {
                    self.config.server_binary_path.clone()
                }
            }
            FieldKind::AutoPi => lang.on_off(self.config.auto_update_pi).into(),
            FieldKind::KeepAlive => {
                if self.config.keep_alive {
                    match lang {
                        Language::Ru => format!("ВКЛ (каждые {}с)", self.config.keep_alive_secs),
                        Language::En => format!("ON (every {}s)", self.config.keep_alive_secs),
                    }
                } else {
                    lang.on_off(false).into()
                }
            }
        }
    }

    pub fn raw_edit_value(&self, kind: FieldKind) -> String {
        let p = self.config.active_preset();
        match kind {
            FieldKind::SessionName => self.config.session_name.clone(),
            FieldKind::Gpu => p.gpu.clone(),
            FieldKind::Ctx => p.ctx.to_string(),
            FieldKind::Np => p.np.to_string(),
            FieldKind::KvCache => p.kv_cache.clone(),
            FieldKind::Ngram => p.ngram.clone(),
            FieldKind::Alias => p.alias.clone(),
            FieldKind::ApiKey => self.config.api_key.clone(),
            FieldKind::ServerUrl => self.config.server_binary_url.clone(),
            FieldKind::ServerPath => self.config.server_binary_path.clone(),
            _ => String::new(),
        }
    }

    pub fn cycle_or_toggle_field(&mut self, kind: FieldKind, dir: i32) {
        match kind {
            FieldKind::Language => {
                self.config.language = self.config.language.toggle();
                self.config.language_selected = true;
            }
            FieldKind::Gpu => {
                const GPUS: &[&str] = &["T4", "L4", "A100"];
                let cur = self.config.active_preset().gpu.clone();
                let pos = GPUS.iter().position(|g| *g == cur).unwrap_or(0) as i32;
                let next = (pos + dir).rem_euclid(GPUS.len() as i32) as usize;
                self.config.active_preset_mut().gpu = GPUS[next].into();
            }
            FieldKind::Ctx => {
                const CTXS: &[u32] = &[16384, 32768, 49152, 65536];
                let cur = self.config.active_preset().ctx;
                let pos = CTXS.iter().position(|c| *c == cur).unwrap_or(2) as i32;
                let next = (pos + dir).rem_euclid(CTXS.len() as i32) as usize;
                self.config.active_preset_mut().ctx = CTXS[next];
            }
            FieldKind::Np => {
                let cur = self.config.active_preset().np as i32;
                let next = (cur + dir).clamp(1, 4) as u32;
                self.config.active_preset_mut().np = next;
            }
            FieldKind::KvCache => {
                let p = self.config.active_preset_mut();
                p.kv_cache = if p.kv_cache == "f16" { "q8_0".into() } else { "f16".into() };
            }
            FieldKind::KvUnified => {
                let p = self.config.active_preset_mut();
                p.kv_unified = !p.kv_unified;
            }
            FieldKind::Ngram => {
                const NGRAMS: &[&str] = &[
                    "ngram/Qwen4-35B-A3B-ngram-IQ4_NL.gguf",
                    "ngram/Qwen4-35B-A3B-ngram-Q8_0.gguf",
                ];
                let cur = self.config.active_preset().ngram.clone();
                let pos = NGRAMS.iter().position(|n| *n == cur).unwrap_or(0) as i32;
                let next = (pos + dir).rem_euclid(NGRAMS.len() as i32) as usize;
                self.config.active_preset_mut().ngram = NGRAMS[next].into();
            }
            FieldKind::AutoPi => {
                self.config.auto_update_pi = !self.config.auto_update_pi;
            }
            FieldKind::KeepAlive => {
                self.config.keep_alive = !self.config.keep_alive;
            }
            _ => {}
        }
        let _ = self.config.save();
    }

    pub fn apply_text_edit(&mut self, kind: FieldKind, val: String) {
        let v = val.trim().to_string();
        match kind {
            FieldKind::SessionName if !v.is_empty() => self.config.session_name = v,
            FieldKind::Gpu if !v.is_empty() => self.config.active_preset_mut().gpu = v.to_uppercase(),
            FieldKind::Ctx => {
                if let Ok(n) = v.parse::<u32>() {
                    self.config.active_preset_mut().ctx = n.clamp(4096, 131072);
                }
            }
            FieldKind::Np => {
                if let Ok(n) = v.parse::<u32>() {
                    self.config.active_preset_mut().np = n.clamp(1, 8);
                }
            }
            FieldKind::KvCache if !v.is_empty() => self.config.active_preset_mut().kv_cache = v,
            FieldKind::Ngram => self.config.active_preset_mut().ngram = v,
            FieldKind::Alias if !v.is_empty() => self.config.active_preset_mut().alias = v,
            FieldKind::ApiKey if !v.is_empty() => self.config.api_key = v,
            FieldKind::ServerUrl => self.config.server_binary_url = v,
            FieldKind::ServerPath => self.config.server_binary_path = v,
            _ => {}
        }
        let _ = self.config.save();
    }
}
