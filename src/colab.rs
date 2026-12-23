use anyhow::{bail, Context, Result};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;
use tokio::sync::mpsc;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone)]
pub enum ExecEvent {
    Log(String),
    OAuthUrl(String),
}

#[derive(Debug, Clone, Deserialize)]
pub struct VmMetrics {
    pub gpu_name: String,
    pub vram_used_mb: u64,
    pub vram_total_mb: u64,
    pub ram_used_gb: f64,
    pub ram_total_gb: f64,
    pub llama_pid: Option<u64>,
    pub tunnel_pid: Option<u64>,
    pub llama_healthy: bool,
    pub base_url: Option<String>,
    pub last_prompt_tps: Option<f64>,
    pub last_gen_tps: Option<f64>,
}

pub fn find_colab_bin() -> Option<PathBuf> {
    if let Some(p) = crate::platform::find_in_path("colab") {
        return Some(p);
    }
    if let Some(home) = dirs::home_dir() {
        let local = home.join(".local").join("bin").join("colab");
        if local.exists() {
            return Some(local);
        }
    }
    None
}

pub async fn install_colab_cli(log_tx: &mpsc::UnboundedSender<String>) -> Result<PathBuf> {
    let has_uv = crate::platform::find_in_path("uv").is_some();

    let (bin, args): (&str, Vec<&str>) = if has_uv {
        ("uv", vec!["tool", "install", "google-colab-cli"])
    } else {
        ("pip", vec!["install", "--user", "google-colab-cli"])
    };

    let _ = log_tx.send(format!("$ {} {}", bin, args.join(" ")));
    let mut child = Command::new(bin)
        .args(&args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("Failed to launch {bin}"))?;

    stream_child_output(&mut child, log_tx).await?;
    let status = child.wait().await?;
    if !status.success() {
        bail!("Failed to install google-colab-cli (exit code {:?})", status.code());
    }

    find_colab_bin().context("google-colab-cli installed, but 'colab' binary was not found in PATH")
}

/// Runs `colab sessions`, handling first-time interactive OAuth URL + code entry if prompted.
pub async fn check_auth_and_sessions(
    colab: &Path,
    event_tx: &mpsc::UnboundedSender<ExecEvent>,
    oauth_code_rx: &mut mpsc::Receiver<String>,
) -> Result<String> {
    let mut child = Command::new(colab)
        .arg("sessions")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("Failed to run colab sessions")?;

    let mut stdin = child.stdin.take();
    let mut stdout = child.stdout.take().context("Missing stdout")?;
    let stderr = child.stderr.take().context("Missing stderr")?;

    let tx_err = event_tx.clone();
    let err_task = tokio::spawn(async move {
        let mut lines = BufReader::new(stderr).lines();
        let mut collected = String::new();
        while let Ok(Some(line)) = lines.next_line().await {
            let _ = tx_err.send(ExecEvent::Log(line.clone()));
            collected.push_str(&line);
            collected.push('\n');
        }
        collected
    });

    let mut out_collected = String::new();
    let mut buf = [0u8; 1024];
    let mut sent_oauth = false;

    loop {
        let n = stdout.read(&mut buf).await?;
        if n == 0 {
            break;
        }
        let chunk = String::from_utf8_lossy(&buf[..n]).to_string();
        out_collected.push_str(&chunk);
        for line in chunk.lines() {
            let trimmed = line.trim();
            if !trimmed.is_empty() {
                let _ = event_tx.send(ExecEvent::Log(trimmed.to_string()));
            }
        }
        if !sent_oauth && out_collected.contains("Enter the authorization code") {
            if let Some(url) = extract_url(&out_collected) {
                sent_oauth = true;
                let _ = event_tx.send(ExecEvent::OAuthUrl(url));
                if let Some(code) = oauth_code_rx.recv().await {
                    if let Some(ref mut si) = stdin {
                        si.write_all(format!("{}\n", code.trim()).as_bytes()).await?;
                        si.flush().await?;
                    }
                } else {
                    let _ = child.kill().await;
                    bail!("OAuth canceled");
                }
            }
        }
    }

    let err_collected = err_task.await.unwrap_or_default();
    let status = child.wait().await?;
    if !status.success() {
        bail!("colab sessions failed: {}", err_collected.trim());
    }
    Ok(out_collected)
}

pub async fn run_colab_simple(
    colab: &Path,
    args: &[&str],
    log_tx: &mpsc::UnboundedSender<String>,
) -> Result<String> {
    let _ = log_tx.send(format!("$ colab {}", args.join(" ")));
    let mut child = Command::new(colab)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("Failed to spawn colab {}", args.join(" ")))?;

    let out = stream_child_output(&mut child, log_tx).await?;
    let status = child.wait().await?;
    if !status.success() {
        bail!("colab {} exited with {:?}", args.join(" "), status.code());
    }
    Ok(out)
}

pub async fn run_colab_exec_script(
    colab: &Path,
    session: &str,
    timeout_secs: u64,
    script_body: &str,
    env_vars: &[(&str, String)],
    log_tx: &mpsc::UnboundedSender<String>,
) -> Result<String> {
    let id = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp_path = std::env::temp_dir().join(format!("colab_llm_{}_{}.py", std::process::id(), id));

    let mut preamble = String::from("import os\n");
    for (k, v) in env_vars {
        let escaped = serde_json::to_string(v)?;
        preamble.push_str(&format!("os.environ[{:?}] = {}\n", k, escaped));
    }
    let full_script = format!("{preamble}\n{script_body}");
    std::fs::write(&tmp_path, &full_script)?;

    let t_str = timeout_secs.to_string();
    let f_str = tmp_path.to_string_lossy().to_string();
    let res = run_colab_simple(
        colab,
        &["exec", "-s", session, "--timeout", &t_str, "-f", &f_str],
        log_tx,
    )
    .await;

    let _ = std::fs::remove_file(&tmp_path);
    res
}

pub async fn poll_metrics(colab: &Path, session: &str) -> Result<VmMetrics> {
    const SCRIPT: &str = include_str!("../scripts/poll_metrics.py");
    let id = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp_path = std::env::temp_dir().join(format!("colab_llm_m_{}_{}.py", std::process::id(), id));
    std::fs::write(&tmp_path, SCRIPT)?;

    let output = Command::new(colab)
        .args(["exec", "-s", session, "--timeout", "25", "-f", &tmp_path.to_string_lossy()])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await?;

    let _ = std::fs::remove_file(&tmp_path);
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        bail!("metrics poll failed: {}", err.trim());
    }

    let text = String::from_utf8_lossy(&output.stdout);
    for line in text.lines() {
        if let Some(json_str) = line.trim().strip_prefix("METRICS_JSON=") {
            let m: VmMetrics = serde_json::from_str(json_str)
                .context("Failed to parse METRICS_JSON")?;
            return Ok(m);
        }
    }
    bail!("METRICS_JSON not found in poll output")
}

async fn stream_child_output(
    child: &mut tokio::process::Child,
    log_tx: &mpsc::UnboundedSender<String>,
) -> Result<String> {
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let tx_out = log_tx.clone();
    let out_task = tokio::spawn(async move {
        let mut buf = String::new();
        if let Some(s) = stdout {
            let mut lines = BufReader::new(s).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                if !line.trim().is_empty() {
                    let _ = tx_out.send(line.clone());
                }
                buf.push_str(&line);
                buf.push('\n');
            }
        }
        buf
    });

    let tx_err = log_tx.clone();
    let err_task = tokio::spawn(async move {
        let mut buf = String::new();
        if let Some(s) = stderr {
            let mut lines = BufReader::new(s).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                if !line.trim().is_empty() {
                    let _ = tx_err.send(line.clone());
                }
                buf.push_str(&line);
                buf.push('\n');
            }
        }
        buf
    });

    let out = out_task.await.unwrap_or_default();
    let _err = err_task.await.unwrap_or_default();
    Ok(out)
}

fn extract_url(text: &str) -> Option<String> {
    for token in text.split_whitespace() {
        if token.starts_with("https://accounts.google.com/") {
            return Some(token.to_string());
        }
    }
    None
}

pub fn session_exists_in_output(output: &str, session_name: &str) -> bool {
    output.lines().any(|line| {
        let t = line.trim();
        t.starts_with(&format!("[{session_name}]"))
            || t.starts_with(&format!("{session_name} "))
    })
}
