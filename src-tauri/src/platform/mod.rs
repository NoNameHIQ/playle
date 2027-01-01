
use std::path::PathBuf;

#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
mod linux;

#[cfg(target_os = "windows")]
mod riot;

#[cfg(target_os = "windows")]
mod epic;

/// Detects the Steam installation directory.
pub fn detect_steam_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        windows::detect_steam_path()
    }

    #[cfg(target_os = "linux")]
    {
        linux::detect_steam_path()
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        None
    }
}

/// Launches a Steam game using its App ID.
pub fn launch_game(app_id: u32) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        windows::launch_game(app_id)
    }

    #[cfg(target_os = "linux")]
    {
        linux::launch_game(app_id)
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let _ = app_id;
        Err("Game launching is not supported on this platform yet.".to_string())
    }
}

#[cfg(target_os = "windows")]
pub fn detect_riot_games() -> Vec<crate::models::ExternalGame> {
    riot::detect_riot_games()
}

#[cfg(target_os = "windows")]
pub fn launch_riot_game(game_id: &str) -> Result<(), String> {
    riot::launch_riot_game(game_id)
}

#[cfg(target_os = "windows")]
pub fn detect_epic_games() -> Vec<crate::models::ExternalGame> {
    epic::detect_epic_games()
}

#[cfg(target_os = "windows")]
pub fn launch_epic_game(game_id: &str) -> Result<(), String> {
    epic::launch_epic_game(game_id)
}