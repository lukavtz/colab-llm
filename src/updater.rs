use anyhow::{bail, Context, Result};
use serde::Deserialize;
use std::env;
use std::path::PathBuf;
use std::process::Command;

pub const REPO: &str = "lukavtz/colab-llm";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    #[serde(default)]
    assets: Vec<GitHubAsset>,
}

#[derive(Debug, Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
}

fn asset_name_for_platform() -> Result<&'static str> {
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        Ok("colab-llm-linux-x86_64.tar.gz")
    }
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    {
        Ok("colab-llm-linux-arm64.tar.gz")
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        Ok("colab-llm-macos-arm64.tar.gz")
    }
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    {
        Ok("colab-llm-macos-x86_64.tar.gz")
    }
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    {
        Ok("colab-llm-windows-x86_64.zip")
    }
    #[cfg(all(target_os = "windows", target_arch = "aarch64"))]
    {
        Ok("colab-llm-windows-arm64.zip")
    }
    #[cfg(not(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "aarch64"),
        all(target_os = "macos", target_arch = "aarch64"),
        all(target_os = "macos", target_arch = "x86_64"),
        all(target_os = "windows", target_arch = "x86_64"),
        all(target_os = "windows", target_arch = "aarch64"),
    )))]
    {
        bail!("Unsupported OS/architecture for auto-update")
    }
}

fn parse_version(tag: &str) -> Option<(u32, u32, u32)> {
    let clean = tag.trim().trim_start_matches('v');
    let mut parts = clean.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.split('-').next()?.parse().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer(latest_tag: &str, current: &str) -> bool {
    match (parse_version(latest_tag), parse_version(current)) {
        (Some(l), Some(c)) => l > c,
        _ => false,
    }
}

fn fetch_latest_release() -> Result<GitHubRelease> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let out = Command::new("curl")
        .args([
            "-sSL",
            "--max-time",
            "8",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "User-Agent: colab-llm-updater",
            &url,
        ])
        .output()
        .context("Failed to execute curl")?;
    if !out.status.success() {
        bail!("GitHub API request failed");
    }
    let rel: GitHubRelease = serde_json::from_slice(&out.stdout)
        .context("Failed to parse GitHub release JSON")?;
    Ok(rel)
}

/// Non-blocking check suitable for TUI startup. Returns `Some("vX.Y.Z")` if a newer release exists.
pub async fn check_for_update() -> Option<String> {
    let res = tokio::task::spawn_blocking(fetch_latest_release).await.ok()?;
    let rel = res.ok()?;
    if is_newer(&rel.tag_name, CURRENT_VERSION) {
        Some(rel.tag_name)
    } else {
        None
    }
}

/// Interactive CLI self-update: `colab-llm update`
pub fn run_self_update() -> Result<()> {
    println!("colab-llm v{CURRENT_VERSION} — checking https://github.com/{REPO}...");
    let rel = fetch_latest_release()?;
    if !is_newer(&rel.tag_name, CURRENT_VERSION) {
        if rel.tag_name.trim_start_matches('v') == CURRENT_VERSION {
            println!("Already up to date ({})!", rel.tag_name);
        } else {
            println!(
                "Already up to date (local v{CURRENT_VERSION}, latest release {})!",
                rel.tag_name
            );
        }
        return Ok(());
    }

    let wanted = asset_name_for_platform()?;
    let asset = rel
        .assets
        .iter()
        .find(|a| a.name == wanted)
        .with_context(|| format!("Asset '{wanted}' not found in release {}", rel.tag_name))?;

    println!("Found {} — downloading {wanted}...", rel.tag_name);
    let tmp_dir = env::temp_dir().join(format!("colab_llm_upd_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp_dir);
    std::fs::create_dir_all(&tmp_dir)?;
    let archive_path = tmp_dir.join(wanted);

    let dl = Command::new("curl")
        .args(["-fSL", "--progress-bar", "-o"])
        .arg(&archive_path)
        .arg(&asset.browser_download_url)
        .status()
        .context("Failed to download release archive")?;
    if !dl.success() {
        let _ = std::fs::remove_dir_all(&tmp_dir);
        bail!("Download failed with status {:?}", dl.code());
    }

    #[cfg(not(target_os = "windows"))]
    let extracted_bin: PathBuf = {
        let st = Command::new("tar")
            .args(["-xzf"])
            .arg(&archive_path)
            .arg("-C")
            .arg(&tmp_dir)
            .status()
            .context("Failed to extract tar.gz")?;
        if !st.success() {
            let _ = std::fs::remove_dir_all(&tmp_dir);
            bail!("tar extraction failed");
        }
        tmp_dir.join("colab-llm")
    };

    #[cfg(target_os = "windows")]
    let extracted_bin: PathBuf = {
        let st = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                &format!(
                    "Expand-Archive -Path '{}' -DestinationPath '{}' -Force",
                    archive_path.display(),
                    tmp_dir.display()
                ),
            ])
            .status()
            .context("Failed to extract zip")?;
        if !st.success() {
            let _ = std::fs::remove_dir_all(&tmp_dir);
            bail!("zip extraction failed");
        }
        tmp_dir.join("colab-llm.exe")
    };

    if !extracted_bin.is_file() {
        let _ = std::fs::remove_dir_all(&tmp_dir);
        bail!("Extracted binary not found at {}", extracted_bin.display());
    }

    let current_exe = env::current_exe().context("Could not determine current executable path")?;
    let staged = current_exe.with_extension("new");
    std::fs::copy(&extracted_bin, &staged)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = std::fs::metadata(&staged)?.permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(&staged, perms)?;
    }

    #[cfg(not(target_os = "windows"))]
    {
        std::fs::rename(&staged, &current_exe)?;
    }
    #[cfg(target_os = "windows")]
    {
        let backup = current_exe.with_extension("old.exe");
        let _ = std::fs::remove_file(&backup);
        std::fs::rename(&current_exe, &backup)?;
        std::fs::rename(&staged, &current_exe)?;
    }

    let _ = std::fs::remove_dir_all(&tmp_dir);
    println!(
        "Updated successfully: v{CURRENT_VERSION} -> {} ({})",
        rel.tag_name,
        current_exe.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison() {
        assert!(is_newer("v0.2.2", "0.2.1"));
        assert!(is_newer("v1.0.0", "0.9.9"));
        assert!(!is_newer("v0.2.1", "0.2.1"));
        assert!(!is_newer("v0.1.9", "0.2.0"));
    }
}
