use crate::clients::pi;
use crate::colab::{self, ExecEvent, VmMetrics};
use crate::config::{AppConfig, PresetKind};
use crate::image_studio::GeneratedImage;
use anyhow::Result;
use serde::Deserialize;
use std::path::Path;
use tokio::sync::mpsc;

pub const STEP_TITLES: &[&str] = &[
    "Проверка colab CLI и авторизации Google",
    "Поднятие GPU-сессии в Colab",
    "Доставка llama-server и проверка CUDA",
    "Скачивание шардов модели (HF)",
    "Запуск llama-server + API-ключа",
    "Cloudflare-туннель и тест защиты 401",
    "Интеграция с pi",
];

pub const IMAGE_STEP_TITLES: &[&str] = &[
    "Проверка colab CLI и авторизации Google",
    "Поднятие GPU-сессии в Colab",
    "Установка diffusers + FastAPI",
    "Загрузка WAI Studio UI и бэкенда",
    "Загрузка WAI-NSFW-Illustrious на T4",
    "Cloudflare-туннель и автоссылка",
    "Готово к генерации (native TUI + Web)",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepState {
    Pending,
    Running,
    Done,
    Failed,
    Skipped,
}

#[derive(Debug, Clone)]
pub enum PipelineEvent {
    Step(usize, StepState, Option<String>),
    Log(String),
    OAuthPrompt(String),
    OAuthCleared,
    Finished {
        base_url: String,
        test_tps: Option<f64>,
        pi_updated: bool,
    },
    Failed(String),
    Metrics(VmMetrics),
    MetricsError(String),
    SessionStopped,
    ImageGenerated(GeneratedImage),
    ImageFailed(String),
}

#[derive(Debug, Deserialize)]
struct TunnelReadyJson {
    base_url: String,
    unauth_status: Option<u16>,
    test_toks: Option<u64>,
    test_secs: Option<f64>,
    test_tps: Option<f64>,
}

const SETUP_BINARY_PY: &str = include_str!("../scripts/setup_binary.py");
const DOWNLOAD_MODEL_PY: &str = include_str!("../scripts/download_model.py");
const START_SERVER_PY: &str = include_str!("../scripts/start_server.py");
const START_TUNNEL_PY: &str = include_str!("../scripts/start_tunnel.py");
const START_IMAGE_STUDIO_PY: &str = include_str!("../scripts/start_image_studio.py");
const IMAGE_STUDIO_HTML: &str = include_str!("../scripts/image_studio/index.html");
const IMAGE_STUDIO_SERVER_PY: &str = include_str!("../scripts/image_studio/server.py");

pub async fn run_deploy_pipeline(
    cfg: AppConfig,
    tx: mpsc::UnboundedSender<PipelineEvent>,
    mut oauth_rx: mpsc::Receiver<String>,
) {
    if let Err(err) = deploy_inner(&cfg, &tx, &mut oauth_rx).await {
        let _ = tx.send(PipelineEvent::Log(format!("ERROR: {err:#}")));
        let _ = tx.send(PipelineEvent::Failed(format!("{err:#}")));
    }
}

pub async fn run_reconfigure_server(
    cfg: AppConfig,
    tx: mpsc::UnboundedSender<PipelineEvent>,
) {
    let res = reconfigure_inner(&cfg, &tx).await;
    if let Err(err) = res {
        let _ = tx.send(PipelineEvent::Log(format!("ERROR: {err:#}")));
        let _ = tx.send(PipelineEvent::Failed(format!("{err:#}")));
    }
}

pub async fn run_stop_session(session: String, tx: mpsc::UnboundedSender<PipelineEvent>) {
    let Some(colab_bin) = colab::find_colab_bin() else {
        let _ = tx.send(PipelineEvent::SessionStopped);
        return;
    };
    let (log_tx, mut log_rx) = mpsc::unbounded_channel();
    let tx_fwd = tx.clone();
    tokio::spawn(async move {
        while let Some(line) = log_rx.recv().await {
            let _ = tx_fwd.send(PipelineEvent::Log(line));
        }
    });
    let _ = colab::run_colab_simple(&colab_bin, &["stop", "-s", &session], &log_tx).await;
    let _ = tx.send(PipelineEvent::SessionStopped);
}

async fn deploy_inner(
    cfg: &AppConfig,
    tx: &mpsc::UnboundedSender<PipelineEvent>,
    oauth_rx: &mut mpsc::Receiver<String>,
) -> Result<()> {
    let preset = cfg.active_preset();
    let (log_tx, mut log_rx) = mpsc::unbounded_channel::<String>();
    let tx_log = tx.clone();
    tokio::spawn(async move {
        while let Some(line) = log_rx.recv().await {
            let _ = tx_log.send(PipelineEvent::Log(line));
        }
    });

    // Step 0: colab CLI + OAuth
    let _ = tx.send(PipelineEvent::Step(0, StepState::Running, None));
    let colab_bin = match colab::find_colab_bin() {
        Some(p) => {
            let _ = tx.send(PipelineEvent::Log(format!("Found colab CLI: {}", p.display())));
            p
        }
        None => {
            let _ = tx.send(PipelineEvent::Log("colab CLI not found — installing google-colab-cli...".into()));
            colab::install_colab_cli(&log_tx).await?
        }
    };

    let (ev_tx, mut ev_rx) = mpsc::unbounded_channel::<ExecEvent>();
    let tx_ev = tx.clone();
    tokio::spawn(async move {
        while let Some(ev) = ev_rx.recv().await {
            match ev {
                ExecEvent::Log(l) => {
                    let _ = tx_ev.send(PipelineEvent::Log(l));
                }
                ExecEvent::OAuthUrl(url) => {
                    let _ = tx_ev.send(PipelineEvent::OAuthPrompt(url));
                }
            }
        }
    });

    let sessions_out = colab::check_auth_and_sessions(&colab_bin, &ev_tx, oauth_rx).await?;
    let _ = tx.send(PipelineEvent::OAuthCleared);
    let _ = tx.send(PipelineEvent::Step(0, StepState::Done, Some("OK".into())));

    // Step 1: Provision GPU session (or reuse)
    let _ = tx.send(PipelineEvent::Step(1, StepState::Running, None));
    let reusing = colab::session_exists_in_output(&sessions_out, &cfg.session_name);
    if reusing {
        let _ = tx.send(PipelineEvent::Log(format!(
            "Reusing active session '{}'",
            cfg.session_name
        )));
        let _ = tx.send(PipelineEvent::Step(1, StepState::Done, Some("reused".into())));
    } else {
        colab::run_colab_simple(
            &colab_bin,
            &["new", "-s", &cfg.session_name, "--gpu", &preset.gpu],
            &log_tx,
        )
        .await?;
        let _ = tx.send(PipelineEvent::Step(
            1,
            StepState::Done,
            Some(preset.gpu.clone()),
        ));
    }

    if preset.kind == PresetKind::Image {
        return deploy_image_studio(&colab_bin, cfg, tx, &log_tx).await;
    }

    // Install Python deps (LLM)
    let _ = colab::run_colab_simple(
        &colab_bin,
        &["install", "-s", &cfg.session_name, "huggingface_hub", "openai"],
        &log_tx,
    )
    .await?;

    // Step 2: llama-server binary (check VM first, then URL, then local upload)
    let _ = tx.send(PipelineEvent::Step(2, StepState::Running, None));
    let local_path = Path::new(cfg.server_binary_path.trim());

    let probe_res = colab::run_colab_exec_script(
        &colab_bin,
        &cfg.session_name,
        90,
        SETUP_BINARY_PY,
        &[("COLAB_LLM_SERVER_URL", cfg.server_binary_url.clone())],
        &log_tx,
    )
    .await;

    if probe_res.is_err() {
        if local_path.is_file() {
            let _ = tx.send(PipelineEvent::Log(format!(
                "llama-server not present on VM — uploading local {}...",
                local_path.display()
            )));
            colab::run_colab_simple(
                &colab_bin,
                &[
                    "upload",
                    "-s",
                    &cfg.session_name,
                    &cfg.server_binary_path,
                    "/content/llama-server",
                ],
                &log_tx,
            )
            .await?;
            colab::run_colab_exec_script(
                &colab_bin,
                &cfg.session_name,
                60,
                SETUP_BINARY_PY,
                &[("COLAB_LLM_SERVER_URL", String::new())],
                &log_tx,
            )
            .await?;
        } else {
            probe_res?;
        }
    }
    let _ = tx.send(PipelineEvent::Step(2, StepState::Done, Some("CUDA ok".into())));

    // Step 3: Download shards
    let _ = tx.send(PipelineEvent::Step(3, StepState::Running, None));
    colab::run_colab_exec_script(
        &colab_bin,
        &cfg.session_name,
        900,
        DOWNLOAD_MODEL_PY,
        &[
            ("COLAB_LLM_REPO", preset.repo.clone()),
            ("COLAB_LLM_SHARD1", preset.shard1.clone()),
            ("COLAB_LLM_NGRAM", preset.ngram.clone()),
            ("COLAB_LLM_DRAFT_FILE", preset.draft_file.clone()),
        ],
        &log_tx,
    )
    .await?;
    let _ = tx.send(PipelineEvent::Step(3, StepState::Done, Some(preset.name.clone())));

    // Step 4: Start llama-server
    let _ = tx.send(PipelineEvent::Step(4, StepState::Running, None));
    start_server_step(&colab_bin, cfg, &log_tx).await?;
    let _ = tx.send(PipelineEvent::Step(
        4,
        StepState::Done,
        Some(format!("{}K / np{}", preset.ctx / 1024, preset.np)),
    ));

    // Step 5: Tunnel + test
    let _ = tx.send(PipelineEvent::Step(5, StepState::Running, None));
    let tunnel_out = colab::run_colab_exec_script(
        &colab_bin,
        &cfg.session_name,
        180,
        START_TUNNEL_PY,
        &[
            ("COLAB_LLM_PORT", cfg.port.to_string()),
            ("COLAB_LLM_ALIAS", preset.alias.clone()),
        ],
        &log_tx,
    )
    .await?;
    let parsed = parse_tunnel_json(&tunnel_out)
        .ok_or_else(|| anyhow::anyhow!("Tunnel script finished without TUNNEL_READY_JSON"))?;
    let detail = format!(
        "HTTP {} | {} tok in {:.1}s ({} tok/s)",
        parsed.unauth_status.unwrap_or(0),
        parsed.test_toks.unwrap_or(0),
        parsed.test_secs.unwrap_or(0.0),
        parsed.test_tps.unwrap_or(0.0)
    );
    let _ = tx.send(PipelineEvent::Step(5, StepState::Done, Some(detail)));

    // Step 6: Update pi
    let _ = tx.send(PipelineEvent::Step(6, StepState::Running, None));
    let pi_updated = if cfg.auto_update_pi && pi::is_pi_installed() {
        let display = format!("{} (Colab {})", preset.alias, preset.name);
        pi::update_pi_config(&parsed.base_url, &cfg.api_key, &preset.alias, &display, preset.ctx)?;
        let _ = tx.send(PipelineEvent::Log(format!(
            "Updated pi config -> colab/{}",
            preset.alias
        )));
        let _ = tx.send(PipelineEvent::Step(6, StepState::Done, Some("updated".into())));
        true
    } else if !cfg.auto_update_pi {
        let _ = tx.send(PipelineEvent::Step(6, StepState::Skipped, Some("disabled".into())));
        false
    } else {
        let _ = tx.send(PipelineEvent::Step(
            6,
            StepState::Skipped,
            Some("pi not found".into()),
        ));
        false
    };

    let _ = tx.send(PipelineEvent::Finished {
        base_url: parsed.base_url,
        test_tps: parsed.test_tps,
        pi_updated,
    });
    Ok(())
}

async fn reconfigure_inner(
    cfg: &AppConfig,
    tx: &mpsc::UnboundedSender<PipelineEvent>,
) -> Result<()> {
    let colab_bin = colab::find_colab_bin()
        .ok_or_else(|| anyhow::anyhow!("colab CLI not found"))?;
    let preset = cfg.active_preset();
    let (log_tx, mut log_rx) = mpsc::unbounded_channel::<String>();
    let tx_log = tx.clone();
    tokio::spawn(async move {
        while let Some(line) = log_rx.recv().await {
            let _ = tx_log.send(PipelineEvent::Log(line));
        }
    });

    for i in 0..3 {
        let _ = tx.send(PipelineEvent::Step(i, StepState::Skipped, Some("cached".into())));
    }
    let _ = tx.send(PipelineEvent::Step(3, StepState::Running, None));
    colab::run_colab_exec_script(
        &colab_bin,
        &cfg.session_name,
        900,
        DOWNLOAD_MODEL_PY,
        &[
            ("COLAB_LLM_REPO", preset.repo.clone()),
            ("COLAB_LLM_SHARD1", preset.shard1.clone()),
            ("COLAB_LLM_NGRAM", preset.ngram.clone()),
            ("COLAB_LLM_DRAFT_FILE", preset.draft_file.clone()),
        ],
        &log_tx,
    )
    .await?;
    let _ = tx.send(PipelineEvent::Step(3, StepState::Done, Some(preset.name.clone())));

    let _ = tx.send(PipelineEvent::Step(4, StepState::Running, None));
    start_server_step(&colab_bin, cfg, &log_tx).await?;
    let _ = tx.send(PipelineEvent::Step(
        4,
        StepState::Done,
        Some(format!("{}K / np{}", preset.ctx / 1024, preset.np)),
    ));

    let _ = tx.send(PipelineEvent::Step(5, StepState::Running, None));
    let tunnel_out = colab::run_colab_exec_script(
        &colab_bin,
        &cfg.session_name,
        180,
        START_TUNNEL_PY,
        &[
            ("COLAB_LLM_PORT", cfg.port.to_string()),
            ("COLAB_LLM_ALIAS", preset.alias.clone()),
        ],
        &log_tx,
    )
    .await?;
    let parsed = parse_tunnel_json(&tunnel_out)
        .ok_or_else(|| anyhow::anyhow!("Tunnel script finished without TUNNEL_READY_JSON"))?;
    let _ = tx.send(PipelineEvent::Step(
        5,
        StepState::Done,
        Some(format!("{} tok/s", parsed.test_tps.unwrap_or(0.0))),
    ));

    let pi_updated = if cfg.auto_update_pi && pi::is_pi_installed() {
        let display = format!("{} (Colab {})", preset.alias, preset.name);
        pi::update_pi_config(&parsed.base_url, &cfg.api_key, &preset.alias, &display, preset.ctx)?;
        let _ = tx.send(PipelineEvent::Step(6, StepState::Done, Some("updated".into())));
        true
    } else {
        let _ = tx.send(PipelineEvent::Step(6, StepState::Skipped, Some("skipped".into())));
        false
    };

    let _ = tx.send(PipelineEvent::Finished {
        base_url: parsed.base_url,
        test_tps: parsed.test_tps,
        pi_updated,
    });
    Ok(())
}

async fn start_server_step(
    colab_bin: &Path,
    cfg: &AppConfig,
    log_tx: &mpsc::UnboundedSender<String>,
) -> Result<()> {
    let preset = cfg.active_preset();
    colab::run_colab_exec_script(
        colab_bin,
        &cfg.session_name,
        300,
        START_SERVER_PY,
        &[
            ("COLAB_LLM_SHARD1", preset.shard1.clone()),
            ("COLAB_LLM_PORT", cfg.port.to_string()),
            ("COLAB_LLM_CTX", preset.ctx.to_string()),
            ("COLAB_LLM_NP", preset.np.to_string()),
            ("COLAB_LLM_KV_UNIFIED", if preset.kv_unified { "1" } else { "0" }.into()),
            ("COLAB_LLM_KV_CACHE", preset.kv_cache.clone()),
            ("COLAB_LLM_ALIAS", preset.alias.clone()),
            ("COLAB_LLM_API_KEY", cfg.api_key.clone()),
            ("COLAB_LLM_DRAFT_FILE", preset.draft_file.clone()),
            ("COLAB_LLM_EXTRA_ARGS", preset.extra_args.clone()),
        ],
        log_tx,
    )
    .await?;
    Ok(())
}

fn parse_tunnel_json(output: &str) -> Option<TunnelReadyJson> {
    for line in output.lines() {
        if let Some(s) = line.trim().strip_prefix("TUNNEL_READY_JSON=")
            && let Ok(parsed) = serde_json::from_str::<TunnelReadyJson>(s)
        {
            return Some(parsed);
        }
    }
    None
}

async fn deploy_image_studio(
    colab_bin: &Path,
    cfg: &AppConfig,
    tx: &mpsc::UnboundedSender<PipelineEvent>,
    log_tx: &mpsc::UnboundedSender<String>,
) -> Result<()> {
    let preset = cfg.active_preset();

    // Step 2: Install diffusers + FastAPI stack
    let _ = tx.send(PipelineEvent::Step(2, StepState::Running, Some("diffusers + fastapi".into())));
    colab::run_colab_simple(
        colab_bin,
        &[
            "install",
            "-s",
            &cfg.session_name,
            "diffusers",
            "transformers",
            "accelerate",
            "safetensors",
            "fastapi",
            "uvicorn",
            "pydantic",
        ],
        log_tx,
    )
    .await?;
    let _ = tx.send(PipelineEvent::Step(2, StepState::Done, Some("packages ok".into())));

    // Step 3: Write embedded web UI + FastAPI server to /content/studio/
    let _ = tx.send(PipelineEvent::Step(3, StepState::Running, Some("upload UI".into())));
    let write_script = format!(
        "import pathlib\nd = pathlib.Path('/content/studio')\nd.mkdir(parents=True, exist_ok=True)\n(d / 'index.html').write_text({}, encoding='utf-8')\n(d / 'server.py').write_text({}, encoding='utf-8')\nprint('STUDIO_FILES_OK')\n",
        serde_json::to_string(IMAGE_STUDIO_HTML)?,
        serde_json::to_string(IMAGE_STUDIO_SERVER_PY)?,
    );
    colab::run_colab_exec_script(colab_bin, &cfg.session_name, 60, &write_script, &[], log_tx).await?;
    let _ = tx.send(PipelineEvent::Step(3, StepState::Done, Some("WAI Studio".into())));

    // Step 4 & 5: Start WAI Studio + load model + open Cloudflare tunnel
    let _ = tx.send(PipelineEvent::Step(4, StepState::Running, Some("loading SDXL".into())));
    let _ = tx.send(PipelineEvent::Step(5, StepState::Running, None));
    let out = colab::run_colab_exec_script(
        colab_bin,
        &cfg.session_name,
        600,
        START_IMAGE_STUDIO_PY,
        &[
            ("COLAB_LLM_PORT", "7860".into()),
            ("COLAB_LLM_REPO", preset.repo.clone()),
            ("COLAB_LLM_API_KEY", cfg.api_key.clone()),
        ],
        log_tx,
    )
    .await?;
    let parsed = parse_tunnel_json(&out)
        .ok_or_else(|| anyhow::anyhow!("Image Studio finished without TUNNEL_READY_JSON"))?;
    let _ = tx.send(PipelineEvent::Step(4, StepState::Done, Some("GPU ready".into())));
    let _ = tx.send(PipelineEvent::Step(5, StepState::Done, Some("web link ready".into())));

    // Step 6: pi not applicable for image gen
    let _ = tx.send(PipelineEvent::Step(6, StepState::Skipped, Some("image mode".into())));

    let _ = tx.send(PipelineEvent::Finished {
        base_url: parsed.base_url,
        test_tps: None,
        pi_updated: false,
    });
    Ok(())
}
