
mod local_data;
mod models;
mod playle_api;
mod steam_api;
mod wishlist;

use local_data::{
    PlayleConfig, detect_steam_path, get_local_library, get_local_playtime, load_config,
    merge_libraries, save_config,
};
use models::*;
use std::path::PathBuf;
use wishlist::{WishlistEntry, add_to_wishlist, load_wishlist, remove_from_wishlist};
use tauri::Manager;

fn non_empty(value: &Option<String>) -> Option<String> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
}

fn steam_id(cfg: &PlayleConfig) -> Result<String, String> {
    non_empty(&cfg.steam_id64)
        .ok_or_else(|| "SteamID64 must be configured".to_string())
}

/// Returns a custom API key if the user configured one.
fn custom_api_key(cfg: &PlayleConfig) -> Option<String> {
    non_empty(&cfg.steam_api_key)
}

fn steam_path(cfg: &PlayleConfig) -> Result<PathBuf, String> {
    non_empty(&cfg.steam_install_path)
        .map(PathBuf::from)
        .or_else(detect_steam_path)
        .ok_or_else(|| "Steam installation not found".to_string())
}

/// Installed games with playtime, read from Steam's local files.
fn read_local_library(cfg: &PlayleConfig) -> Result<Vec<OwnedGame>, String> {
    let path = steam_path(cfg)?;
    let playtime = get_local_playtime(&path, cfg.steam_id64.as_deref());
    let mut games = get_local_library(&path);

    for game in &mut games {
        if let Some(&minutes) = playtime.get(&game.app_id) {
            game.playtime_minutes = minutes;
        }
    }

    Ok(games)
}

#[tauri::command]
async fn search_games(
    term: String,
    limit: Option<usize>,
    country_code: String,
) -> Result<Vec<GameSummary>, String> {
    steam_api::search_games(
        &term,
        limit.unwrap_or(20),
        &country_code,
    )
    .await
}

#[tauri::command]
async fn get_game_details(
    app_id: u32,
    country_code: String,
) -> Result<GameDetails, String> {
    steam_api::get_app_details(app_id, &country_code).await
}



#[tauri::command]
async fn get_library() -> Result<Vec<OwnedGame>, String> {
    let cfg = load_config();

    // Сначала всегда читаем локальную библиотеку.
    let local_cfg = cfg.clone();
    let local = tauri::async_runtime::spawn_blocking(move || {
        read_local_library(&local_cfg).unwrap_or_default()
    })
    .await
    .map_err(|e| format!("Failed to read local Steam library: {e}"))?;

    // Если SteamID64 не указан — возвращаем локальные игры.
    let Some(id) = non_empty(&cfg.steam_id64) else {
        return Ok(local);
    };

    // Получаем облачную библиотеку.
    let api = match custom_api_key(&cfg) {
        Some(key) => steam_api::get_owned_games(&key, &id).await,
        None => playle_api::get_owned_games(&id).await,
    };

    // Если API недоступен, всё равно показываем локальные игры.
    match api {
        Ok(games) => Ok(merge_libraries(local, games)),
        Err(_) => Ok(local),
    }
}


#[tauri::command]
async fn get_achievements(app_id: u32) -> Result<AchievementStats, String> {
    let cfg = load_config();
    let id = steam_id(&cfg)?;

    match custom_api_key(&cfg) {
        Some(key) => steam_api::get_achievements(&key, &id, app_id).await,
        None => playle_api::get_achievements(&id, app_id).await,
    }
}

#[tauri::command]
async fn get_playtime(app_id: u32) -> Result<u32, String> {
    let cfg = load_config();
    let id = steam_id(&cfg)?;

    let local_cfg = cfg.clone();

    let local = tauri::async_runtime::spawn_blocking(move || {
        let path = steam_path(&local_cfg).ok()?;

        get_local_playtime(&path, local_cfg.steam_id64.as_deref())
            .get(&app_id)
            .copied()
    })
    .await
    .map_err(|e| format!("Failed to read local playtime: {e}"))?;

    let api_result = match custom_api_key(&cfg) {
        Some(key) => steam_api::get_playtime(&key, &id, app_id).await,
        None => playle_api::get_playtime(&id, app_id).await,
    };

    match api_result {
        Ok(api) => Ok(api.max(local.unwrap_or(0))),
        Err(error) => local.ok_or(error),
    }
}

#[tauri::command]
fn launch_game(app_id: u32) -> Result<(), String> {
    steam_api::launch_game(app_id)
}

#[tauri::command]
fn get_config() -> PlayleConfig {
    load_config()
}

#[tauri::command]
fn save_config_cmd(cfg: PlayleConfig) -> Result<(), String> {
    save_config(&cfg)
}

#[tauri::command]
fn detect_steam() -> Option<String> {
    detect_steam_path().map(|path| path.to_string_lossy().to_string())
}

// --- Wishlist commands ---

#[tauri::command]
fn get_wishlist() -> Vec<WishlistEntry> {
    load_wishlist()
}

#[tauri::command]
fn add_to_wishlist_cmd(game: GameSummary) -> Result<Vec<WishlistEntry>, String> {
    add_to_wishlist(&game)
}

#[tauri::command]
fn remove_from_wishlist_cmd(app_id: u32) -> Result<Vec<WishlistEntry>, String> {
    remove_from_wishlist(app_id)
}

#[tauri::command]
fn is_in_wishlist_cmd(app_id: u32) -> bool {
    wishlist::is_in_wishlist(app_id)
}

#[tauri::command]
async fn get_top_sellers(
    limit: usize,
    country_code: String,
) -> Result<Vec<GameSummary>, String> {
    steam_api::get_top_sellers(limit, &country_code).await
}

#[tauri::command]
fn steam_browser_back(app: tauri::AppHandle) -> Result<(), String> {
    let webview = app
        .get_webview("steam-store")
        .ok_or("Steam browser is not open")?;

    webview
        .eval("window.history.back()")
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn steam_browser_forward(app: tauri::AppHandle) -> Result<(), String> {
    let webview = app
        .get_webview("steam-store")
        .ok_or("Steam browser is not open")?;

    webview
        .eval("window.history.forward()")
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn steam_browser_reload(app: tauri::AppHandle) -> Result<(), String> {
    let webview = app
        .get_webview("steam-store")
        .ok_or("Steam browser is not open")?;

    webview
        .eval("window.location.reload()")
        .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            search_games,
            get_game_details,
            get_library,
            get_achievements,
            get_playtime,
            launch_game,
            get_config,
            save_config_cmd,
            detect_steam,
            get_wishlist,
            add_to_wishlist_cmd,
            remove_from_wishlist_cmd,
            is_in_wishlist_cmd,
            get_top_sellers,
            steam_browser_back,
            steam_browser_forward,
            steam_browser_reload,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

