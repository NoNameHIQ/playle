
use std::path::PathBuf;
use std::process::Command;

/// Detects Steam installation on Linux.
pub fn detect_steam_path() -> Option<PathBuf> {
    steam_env_path()
        .into_iter()
        .chain(default_steam_paths())
        .find(|path| path.join("steamapps").is_dir())
}

/// Reads Steam path from STEAM_DIR environment variable.
fn steam_env_path() -> Option<PathBuf> {
    std::env::var_os("STEAM_DIR").map(PathBuf::from)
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

    Command::new("xdg-open")
        .arg(&url)
        .spawn()
        .map_err(|error| {
            format!(
                "Failed to launch Steam game. Make sure Steam and xdg-open are installed: {error}"
            )
        })?;

    Ok(())
}
