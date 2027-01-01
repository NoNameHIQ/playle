use std::path::PathBuf;
use std::process::{Command, Stdio};

/// Detects Steam installation on Linux.
pub fn detect_steam_path() -> Option<PathBuf> {
    steam_env_path()
        .into_iter()
        .chain(default_steam_paths())
        .find(|path| path.join("steamapps").is_dir())
}

/// Reads Steam path from STEAM_DIR environment variable.
fn steam_env_path() -> Option<PathBuf> {
    std::env::var_os("STEAM_DIR")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

/// Returns common Steam installation paths.
fn default_steam_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();

    if let Some(home) = dirs::home_dir() {
        paths.extend([
            home.join(".local/share/Steam"),
            home.join(".steam/steam"),
            home.join(".steam/root"),
            home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
        ]);
    }

    if let Some(data_dir) = dirs::data_dir() {
        paths.push(data_dir.join("Steam"));
    }

    paths
}

/// Launches a Steam game using its App ID.
pub fn launch_game(app_id: u32) -> Result<(), String> {
    let url = format!("steam://rungameid/{app_id}");

    let child = Command::new("xdg-open")
        .arg(&url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();

    match child {
        Ok(mut handle) => {
            std::thread::spawn(move || {
                let _ = handle.wait();
            });
            Ok(())
        }
        Err(xdg_err) => {
            Command::new("flatpak")
                .args(["run", "com.valvesoftware.Steam", &url])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map(|mut handle| {
                    std::thread::spawn(move || {
                        let _ = handle.wait();
                    });
                })
                .map_err(|flatpak_err| {
                    format!(
                        "Failed to launch Steam game via xdg-open ({xdg_err}) and flatpak ({flatpak_err})"
                    )
                })
        }
    }
}