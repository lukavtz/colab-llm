use std::env;
use std::path::{Path, PathBuf};

/// Cross-platform replacement for Unix `which`.
/// Searches `PATH` and checks `.exe`/`.cmd`/`.bat` suffixes on Windows.
pub fn find_in_path(name: &str) -> Option<PathBuf> {
    let path_var = env::var_os("PATH")?;
    for dir in env::split_paths(&path_var) {
        let candidate = dir.join(name);
        if is_executable_file(&candidate) {
            return Some(candidate);
        }
        #[cfg(target_os = "windows")]
        {
            for ext in ["exe", "cmd", "bat"] {
                let with_ext = dir.join(format!("{name}.{ext}"));
                if is_executable_file(&with_ext) {
                    return Some(with_ext);
                }
            }
        }
    }
    None
}

fn is_executable_file(path: &Path) -> bool {
    path.metadata().map(|m| m.is_file()).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_common_binary() {
        #[cfg(unix)]
        assert!(find_in_path("sh").is_some());
        #[cfg(windows)]
        assert!(find_in_path("cmd").is_some());
    }
}
