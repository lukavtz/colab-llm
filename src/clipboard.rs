use crate::platform::find_in_path;
use anyhow::{bail, Context, Result};
use std::io::Write;
use std::process::{Command, Stdio};

pub fn copy_to_clipboard(text: &str) -> Result<String> {
    #[cfg(target_os = "windows")]
    let tools: [(&str, &[&str]); 1] = [("clip.exe", &[])];

    #[cfg(not(target_os = "windows"))]
    let tools: [(&str, &[&str]); 4] = [
        ("wl-copy", &[]),
        ("pbcopy", &[]),
        ("xclip", &["-selection", "clipboard"]),
        ("xsel", &["--clipboard", "--input"]),
    ];

    for (bin, args) in tools {
        let Some(path) = find_in_path(bin) else {
            continue;
        };
        let mut child = Command::new(path)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .with_context(|| format!("Failed to spawn {bin}"))?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(text.as_bytes())?;
        }
        let status = child.wait()?;
        if status.success() {
            return Ok(bin.to_string());
        }
    }
    bail!("No clipboard tool found (install wl-copy, xclip, xsel, pbcopy, or clip.exe)")
}
