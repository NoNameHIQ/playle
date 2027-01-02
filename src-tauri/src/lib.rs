mod local_data;
mod models;
mod playle_api;
mod steam_api;
mod wishlist;
mod session_timer;
mod platform;
mod integrations;

use session_timer::{GameSession, SessionManager};
use local_data::{
    PlayleConfig, get_local_library, get_local_playtime, load_config,
    merge_libraries, save_config,
};

use platform::detect_steam_path;

use models::*;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock, RwLock};
use wishlist::{WishlistEntry, add_to_wishlist, load_wishlist, remove_from_wishlist};
use tauri::{
    Manager,
    State,
    WindowEvent,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

struct ConfigState(RwLock<PlayleConfig>);

struct FavoritesCache {
    loaded: bool,
    ids: Vec<u32>,
}

static FAVORITES_CACHE: OnceLock<Mutex<FavoritesCache>> = OnceLock::new();
static DETECTED_STEAM_CACHE: OnceLock<Mutex<Option<PathBuf>>> = OnceLock::new();

fn favorites_cache() -> &'static Mutex<FavoritesCache> {
    FAVORITES_CACHE.get_or_init(|| {
        Mutex::new(FavoritesCache {
            loaded: false,
            ids: Vec::new(),
        })
    })
}

fn detected_steam_cache() -> &'static Mutex<Option<PathBuf>> {
    DETECTED_STEAM_CACHE.get_or_init(|| Mutex::new(None))
}

fn read_config_state(state: &State<'_, ConfigState>) -> PlayleConfig {
    match state.0.read() {
        Ok(guard) => guard.clone(),
        Err(poisoned) => poisoned.into_inner().clone(),
    }
}

fn write_config_state(state: &State<'_, ConfigState>, cfg: PlayleConfig) {
    match state.0.write() {
        Ok(mut guard) => *guard = cfg,
        Err(poisoned) => *poisoned.into_inner() = cfg,
    }
}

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

fn cached_detect_steam_path(force: bool) -> Option<PathBuf> {
    let cache = detected_steam_cache();
    if !force {
        if let Ok(guard) = cache.lock()
            && let Some(ref path) = *guard
        {
            return Some(path.clone());
        }
    }

    let found = detect_steam_path();
    if let Ok(mut guard) = cache.lock() {
        *guard = found.clone();
    }
    found
}

fn steam_path(cfg: &PlayleConfig) -> Result<PathBuf, String> {
    non_empty(&cfg.steam_install_path)
        .map(PathBuf::from)
        .or_else(|| cached_detect_steam_path(false))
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

// --- Favorites storage ---

fn favorites_file(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let mut path = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to resolve app data directory: {e}"))?;

    path.push("favorites.txt");
    Ok(path)
}

fn read_favorites_from_disk(app: &tauri::AppHandle) -> Result<Vec<u32>, String> {
    let path = favorites_file(app)?;

    if !path.exists() {
        return Ok(Vec::new());
    }

    let content = fs::read_to_string(path)
        .map_err(|e| format!("Failed to read favorites: {e}"))?;

    let mut favorites = Vec::new();
    let mut seen = HashSet::new();

    for line in content.lines() {
        if let Ok(app_id) = line.trim().parse::<u32>()
            && seen.insert(app_id)
        {
            favorites.push(app_id);
        }
    }

    Ok(favorites)
}

fn read_favorites(app: &tauri::AppHandle) -> Result<Vec<u32>, String> {
    let cache = favorites_cache();
    if let Ok(guard) = cache.lock()
        && guard.loaded
    {
        return Ok(guard.ids.clone());
    }

    let loaded = read_favorites_from_disk(app)?;
    if let Ok(mut guard) = cache.lock() {
        guard.ids = loaded.clone();
        guard.loaded = true;
    }

    Ok(loaded)
}

fn write_favorites(app: &tauri::AppHandle, favorites: &[u32]) -> Result<(), String> {
    let path = favorites_file(app)?;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create favorites directory: {e}"))?;
    }

    let tmp_path = path.with_extension("txt.tmp");
    let content = favorites
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join("\n");

    fs::write(&tmp_path, content)
        .map_err(|e| format!("Failed to save favorites: {e}"))?;

    if let Err(err) = fs::rename(&tmp_path, &path) {
        #[cfg(target_os = "windows")]
        {
            let _ = fs::remove_file(&path);
            fs::rename(&tmp_path, &path).map_err(|e| {
                let _ = fs::remove_file(&tmp_path);
                format!("Failed to save favorites: {e}")
            })?;
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = fs::remove_file(&tmp_path);
            return Err(format!("Failed to save favorites: {err}"));
        }
        #[cfg(target_os = "windows")]
        let _ = err;
    }

    if let Ok(mut guard) = favorites_cache().lock() {
        guard.ids = favorites.to_vec();
        guard.loaded = true;
    }

    Ok(())
}

#[tauri::command]
fn get_favorites(app: tauri::AppHandle) -> Result<Vec<u32>, String> {
    read_favorites(&app)
}

#[tauri::command]
fn add_to_favorites(app: tauri::AppHandle, app_id: u32) -> Result<Vec<u32>, String> {
    let mut favorites = read_favorites(&app)?;

    if !favorites.contains(&app_id) {
        favorites.push(app_id);
        write_favorites(&app, &favorites)?;
    }

    Ok(favorites)
}

#[tauri::command]
fn remove_from_favorites(app: tauri::AppHandle, app_id: u32) -> Result<Vec<u32>, String> {
    let mut favorites = read_favorites(&app)?;

    favorites.retain(|id| *id != app_id);
    write_favorites(&app, &favorites)?;

    Ok(favorites)
}

#[tauri::command]
fn is_favorite(app: tauri::AppHandle, app_id: u32) -> Result<bool, String> {
    let favorites = read_favorites(&app)?;
    Ok(favorites.contains(&app_id))
}

// --- Steam commands ---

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

// --- Library app type cache ---

fn app_types_cache_file(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let mut path = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to resolve app data directory: {e}"))?;

    path.push("app_types_cache.json");

    Ok(path)
}

fn load_app_types_cache(app: &tauri::AppHandle) -> HashMap<String, String> {
    let path = match app_types_cache_file(app) {
        Ok(path) => path,
        Err(_) => return HashMap::new(),
    };

    if !path.exists() {
        return HashMap::new();
    }

    fs::read_to_string(path)
        .ok()
        .and_then(|content| serde_json::from_str::<HashMap<String, String>>(&content).ok())
        .map(|raw| {
            raw.into_iter()
                .map(|(k, v)| (k, v.to_lowercase()))
                .collect()
        })
        .unwrap_or_default()
}

fn save_app_types_cache(
    app: &tauri::AppHandle,
    cache: &HashMap<String, String>,
) -> Result<(), String> {
    let path = app_types_cache_file(app)?;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create cache directory: {e}"))?;
    }

    let tmp_path = path.with_extension("json.tmp");
    let content = serde_json::to_string_pretty(cache)
        .map_err(|e| format!("Failed to serialize app types cache: {e}"))?;

    fs::write(&tmp_path, content)
        .map_err(|e| format!("Failed to save app types cache: {e}"))?;

    if let Err(err) = fs::rename(&tmp_path, &path) {
        #[cfg(target_os = "windows")]
        {
            let _ = fs::remove_file(&path);
            fs::rename(&tmp_path, &path).map_err(|e| {
                let _ = fs::remove_file(&tmp_path);
                format!("Failed to save app types cache: {e}")
            })?;
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = fs::remove_file(&tmp_path);
            return Err(format!("Failed to save app types cache: {err}"));
        }
        #[cfg(target_os = "windows")]
        let _ = err;
    }

    Ok(())
}

/// Removes DLC from the library using Steam Store app types.
/// Unknown types are kept to avoid hiding legitimate games on API failure.
const HIDDEN_APP_IDS: &[u32] = &[
    250820, // SteamVR
];

async fn filter_dlc(
    app: &tauri::AppHandle,
    games: Vec<OwnedGame>,
) -> Vec<OwnedGame> {
    let mut cache = load_app_types_cache(app);
    let mut cache_changed = false;

    let mut missing_ids = Vec::new();
    let mut missing_seen = HashSet::new();

    for game in &games {
        let key = game.app_id.to_string();
        if !cache.contains_key(&key) && missing_seen.insert(game.app_id) {
            missing_ids.push(game.app_id);
        }
    }

    for batch in missing_ids.chunks(8) {
        let mut tasks = Vec::with_capacity(batch.len());

        for &app_id in batch {
            tasks.push(tauri::async_runtime::spawn(async move {
                let result = steam_api::get_app_type(app_id).await;
                (app_id, result)
            }));
        }

        for task in tasks {
            if let Ok((app_id, Ok(Some(app_type)))) = task.await {
                cache.insert(app_id.to_string(), app_type.to_lowercase());
                cache_changed = true;
            }
        }
    }

    if cache_changed
        && let Err(error) = save_app_types_cache(app, &cache)
    {
        eprintln!("PLAYLE: failed to save app type cache: {error}");
    }

    let hidden_set: HashSet<u32> = HIDDEN_APP_IDS.iter().copied().collect();

    games
        .into_iter()
        .filter(|game| {
            if hidden_set.contains(&game.app_id) {
                return false;
            }

            let key = game.app_id.to_string();
            !matches!(cache.get(&key).map(String::as_str), Some("dlc" | "tool"))
        })
        .collect()
}

// --- Library ---

#[tauri::command]
async fn get_library(
    app: tauri::AppHandle,
    state: State<'_, ConfigState>,
    show_dlc: bool,
) -> Result<Vec<OwnedGame>, String> {
    let cfg = read_config_state(&state);
    let local_cfg = cfg.clone();

    let local = tauri::async_runtime::spawn_blocking(move || {
        read_local_library(&local_cfg).unwrap_or_default()
    })
    .await
    .map_err(|e| format!("Failed to read local Steam library: {e}"))?;

    let Some(id) = non_empty(&cfg.steam_id64) else {
        return if show_dlc {
            Ok(local)
        } else {
            Ok(filter_dlc(&app, local).await)
        };
    };

    let api = match custom_api_key(&cfg) {
        Some(key) => steam_api::get_owned_games(&key, &id).await,
        None => playle_api::get_owned_games(&id).await,
    };

    let games = match api {
        Ok(games) => merge_libraries(local, games),
        Err(_) => local,
    };

    if show_dlc {
        Ok(games)
    } else {
        Ok(filter_dlc(&app, games).await)
    }
}

#[tauri::command]
async fn get_achievements(
    state: State<'_, ConfigState>,
    app_id: u32,
) -> Result<AchievementStats, String> {
    let cfg = read_config_state(&state);
    let id = steam_id(&cfg)?;

    match custom_api_key(&cfg) {
        Some(key) => steam_api::get_achievements(&key, &id, app_id).await,
        None => playle_api::get_achievements(&id, app_id).await,
    }
}

#[tauri::command]
async fn get_playtime(
    state: State<'_, ConfigState>,
    app_id: u32,
) -> Result<u32, String> {
    let cfg = read_config_state(&state);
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

// --- Game launching and session tracking ---

#[tauri::command]
fn launch_game(
    app_id: u32,
    state: State<'_, ConfigState>,
    sessions: State<'_, SessionManager>,
) -> Result<(), String> {
    let cfg = read_config_state(&state);
    let steam_install = steam_path(&cfg)?;

    let installed_apps = local_data::get_installed_apps(&steam_install);
    let game_name = installed_apps
        .iter()
        .find(|(id, _)| *id == app_id)
        .map(|(_, name)| name.clone())
        .unwrap_or_else(|| format!("Steam App {app_id}"));

    let is_installed = installed_apps.iter().any(|(id, _)| *id == app_id);

    if !is_installed || !cfg.experimental_session_tracking {
        return platform::launch_game(app_id);
    }

    if sessions.get_active()?.is_some() {
        return Err("A game session is already active".into());
    }

    let game_dir = local_data::get_installed_game_dir(&steam_install, app_id)?;
    platform::launch_game(app_id)?;
    sessions.start(app_id, game_name, game_dir)?;

    Ok(())
}

#[tauri::command]
fn get_active_session(
    sessions: State<'_, SessionManager>,
) -> Result<Option<session_timer::ActiveSession>, String> {
    sessions.get_active()
}

#[tauri::command]
fn get_session_history(
    sessions: State<'_, SessionManager>,
) -> Result<Vec<GameSession>, String> {
    sessions.get_history()
}

// --- Config ---

#[tauri::command]
fn get_config(state: State<'_, ConfigState>) -> PlayleConfig {
    read_config_state(&state)
}

#[tauri::command]
fn save_config_cmd(
    app: tauri::AppHandle,
    cfg: PlayleConfig,
    state: State<'_, ConfigState>,
    sessions: State<'_, SessionManager>,
) -> Result<(), String> {
    save_config(&cfg)?;
    write_config_state(&state, cfg.clone());

    sessions.set_enabled(cfg.experimental_session_tracking)?;

    if let Some(tray) = app.tray_by_id("main-tray") {
        tray.set_visible(cfg.experimental_tray)
            .map_err(|e| format!("Failed to update tray visibility: {e}"))?;
    }

    Ok(())
}

#[tauri::command]
fn detect_steam() -> Option<String> {
    cached_detect_steam_path(false).map(|path| path.to_string_lossy().to_string())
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

// --- Store commands ---

#[tauri::command]
async fn get_top_sellers(
    limit: usize,
    country_code: String,
) -> Result<Vec<GameSummary>, String> {
    steam_api::get_top_sellers(limit, &country_code).await
}

// --- Steam browser commands ---

#[tauri::command]
fn steam_browser_back(app: tauri::AppHandle) -> Result<(), String> {
    let webview = app
        .get_webview("steam-store")
        .ok_or("Steam browser is not open")?;

    webview.eval("window.history.back()").map_err(|e| e.to_string())
}

#[tauri::command]
fn steam_browser_forward(app: tauri::AppHandle) -> Result<(), String> {
    let webview = app
        .get_webview("steam-store")
        .ok_or("Steam browser is not open")?;

    webview.eval("window.history.forward()").map_err(|e| e.to_string())
}

#[tauri::command]
fn steam_browser_reload(app: tauri::AppHandle) -> Result<(), String> {
    let webview = app
        .get_webview("steam-store")
        .ok_or("Steam browser is not open")?;

    webview.eval("window.location.reload()").map_err(|e| e.to_string())
}

#[tauri::command]
fn detect_riot_games() -> Vec<ExternalGame> {
    #[cfg(target_os = "windows")]
    {
        platform::detect_riot_games()
    }

    #[cfg(not(target_os = "windows"))]
    {
        Vec::new()
    }
}

#[tauri::command]
fn detect_epic_games() -> Vec<ExternalGame> {
    #[cfg(target_os = "windows")]
    {
        platform::detect_epic_games()
    }

    #[cfg(not(target_os = "windows"))]
    {
        Vec::new()
    }
}

#[tauri::command]
fn launch_epic_game(
    game_id: String,
    state: State<'_, ConfigState>,
    sessions: State<'_, SessionManager>,
) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let cfg = read_config_state(&state);
        let game = platform::detect_epic_games()
            .into_iter()
            .find(|game| game.id == game_id);

        if cfg.experimental_session_tracking
            && game.is_some()
            && sessions.get_active()?.is_some()
        {
            return Err("A game session is already active".into());
        }

        platform::launch_epic_game(&game_id)?;

        if cfg.experimental_session_tracking
            && let Some(game) = game
        {
            sessions.start_epic(
                game.id,
                game.name,
                PathBuf::from(game.install_path),
            )?;
        }

        Ok(())
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = (game_id, state, sessions);
        Err("Epic games are currently supported only on Windows".to_string())
    }
}

#[tauri::command]
fn launch_riot_game(
    game_id: String,
    state: State<'_, ConfigState>,
    sessions: State<'_, SessionManager>,
) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let cfg = read_config_state(&state);

        let tracking = match game_id.as_str() {
            "riot-league-of-legends" => Some((
                "League of Legends",
                vec!["LeagueClient.exe", "League of Legends.exe"],
            )),
            "riot-valorant" => Some((
                "VALORANT",
                vec!["VALORANT-Win64-Shipping.exe"],
            )),
            _ => None,
        };

        let Some((game_name, process_names)) = tracking else {
            return platform::launch_riot_game(&game_id);
        };

        let should_track = cfg.experimental_session_tracking;
        let already_running = should_track && sessions.riot_processes_running(&process_names);

        if should_track && !already_running && sessions.get_active()?.is_some() {
            return Err("A game session is already active".into());
        }

        platform::launch_riot_game(&game_id)?;

        if should_track && !already_running {
            sessions.start_riot(
                game_id,
                game_name.to_string(),
                process_names.iter().map(|name| name.to_string()).collect(),
            )?;
        }

        Ok(())
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = (game_id, state, sessions);
        Err("Riot games are currently supported only on Windows".to_string())
    }
}

// --- App entry point ---

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            let cfg = load_config();
            app.manage(ConfigState(RwLock::new(cfg.clone())));

            let mut path = app.path().app_data_dir()?;
            std::fs::create_dir_all(&path)?;
            path.push("sessions.json");

            let sessions = SessionManager::new(path);
            sessions.set_enabled(cfg.experimental_session_tracking)?;
            app.manage(sessions);

            let show_item = MenuItem::with_id(app, "show", "Open PLAYLE", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &quit_item])?;

            let tray_icon = app
                .default_window_icon()
                .expect("Default window icon is missing")
                .clone();

            TrayIconBuilder::with_id("main-tray")
                .icon(tray_icon)
                .tooltip("PLAYLE")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                })
                .build(app)?;

            if let Some(tray) = app.tray_by_id("main-tray") {
                tray.set_visible(cfg.experimental_tray)?;
            }

            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let tray_enabled = window
                    .try_state::<ConfigState>()
                    .map(|s| read_config_state(&s).experimental_tray)
                    .unwrap_or_else(|| load_config().experimental_tray);

                if tray_enabled {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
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
            get_favorites,
            add_to_favorites,
            remove_from_favorites,
            is_favorite,
            get_active_session,
            get_session_history,
            detect_riot_games,
            launch_riot_game,
            detect_epic_games,
            launch_epic_game,
            integrations::ugg::ugg_open_profile,
            integrations::ugg::ugg_get_rank_snapshots,
            integrations::ugg::ugg_live_game_exists,
            integrations::ugg::ugg_get_match_history,
            integrations::fortnite::fortnite_get_stats,
            integrations::fortnite::fortnite_get_shop,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}