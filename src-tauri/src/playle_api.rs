
use crate::models::{AchievementStats, OwnedGame};
use reqwest::Client;
use serde::Deserialize;
use std::sync::LazyLock;
use std::time::Duration;

// Локальный backend для разработки.
// Перед релизом заменим на URL Render.
pub const API_BASE_URL: &str = "https://playleapi.onrender.com";

static CLIENT: LazyLock<Client> = LazyLock::new(|| {
    Client::builder()
        .timeout(Duration::from_secs(30))
        .user_agent("PLAYLE/1.0")
        .build()
        .expect("Failed to build PLAYLE API client")
});

#[derive(Debug, Deserialize)]
struct LibraryResponse {
    #[serde(default)]
    games: Vec<SteamGame>,
}

#[derive(Debug, Deserialize)]
struct SteamGame {
    appid: u32,
    #[serde(default)]
    name: String,
    #[serde(default)]
    playtime_forever: u32,
    #[serde(default)]
    rtime_last_played: Option<u64>,
}

async fn get<T: serde::de::DeserializeOwned>(
    path: &str,
    steam_id: &str,
) -> Result<T, String> {
    let url = format!("{}/api/steam/{}", API_BASE_URL, path);

    let response = CLIENT
        .get(&url)
        .query(&[("steamid", steam_id)])
        .send()
        .await
        .map_err(|e| format!("PLAYLE API connection failed: {}", e.without_url()))?
        .error_for_status()
        .map_err(|e| format!("PLAYLE API error: {}", e.without_url()))?;

    response
        .json::<T>()
        .await
        .map_err(|e| format!("Invalid PLAYLE API response: {e}"))
}

pub async fn get_owned_games(steam_id: &str) -> Result<Vec<OwnedGame>, String> {
    let response: LibraryResponse = get("library", steam_id).await?;

    let games = response
        .games
        .into_iter()
        .map(|game| OwnedGame {
            app_id: game.appid,
            name: game.name,
            playtime_minutes: game.playtime_forever,
            header_image: Some(format!(
                "https://cdn.cloudflare.steamstatic.com/steam/apps/{}/header.jpg",
                game.appid
            )),
            last_played: game.rtime_last_played,
            installed: false,
        })
        .collect();

    Ok(games)
}

pub async fn get_achievements(
    steam_id: &str,
    app_id: u32,
) -> Result<AchievementStats, String> {
    let path = format!("achievements/{}", app_id);
    get(&path, steam_id).await
}

pub async fn get_playtime(
    steam_id: &str,
    app_id: u32,
) -> Result<u32, String> {
    let games = get_owned_games(steam_id).await?;

    games
        .into_iter()
        .find(|game| game.app_id == app_id)
        .map(|game| game.playtime_minutes)
        .ok_or_else(|| "Game not found in Steam library".to_string())
}
