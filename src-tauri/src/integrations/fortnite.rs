use crate::playle_api::API_BASE_URL;
use crate::{ConfigState, read_config_state};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tauri::State;

fn create_client() -> Result<Client, String> {
    Client::builder()
        .timeout(Duration::from_secs(30))
        .user_agent("PLAYLE/0.4.7")
        .build()
        .map_err(|e| format!("Failed to create Fortnite HTTP client: {e}"))
}

fn api_error(body: &str) -> String {
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(body)
        && let Some(detail) = value.get("detail")
    {
        if let Some(message) = detail.as_str() {
            return message.to_string();
        }
        if let Some(message) = detail.get("message").and_then(|v| v.as_str()) {
            return message.to_string();
        }
    }
    body.chars().take(300).collect()
}

// ---------- Stats ----------

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FortniteModeStats {
    wins: f64,
    kills: f64,
    deaths: f64,
    kd: f64,
    matches: f64,
    win_rate: f64,
    minutes_played: f64,
    score: f64,
    kills_per_match: f64,
    #[serde(default)]
    top10: Option<f64>,
    #[serde(default)]
    top25: Option<f64>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FortniteStats {
    name: String,
    #[serde(default)]
    picture: Option<String>,
    #[serde(default)]
    battle_pass_level: Option<f64>,
    #[serde(default)]
    battle_pass_progress: Option<f64>,
    #[serde(default)]
    overall: Option<FortniteModeStats>,
    #[serde(default)]
    solo: Option<FortniteModeStats>,
    #[serde(default)]
    duo: Option<FortniteModeStats>,
    #[serde(default)]
    squad: Option<FortniteModeStats>,
}

fn configured_username(cfg: &crate::local_data::PlayleConfig) -> Result<String, String> {
    cfg.fortnite_username
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .ok_or_else(|| "Set your Fortnite username in Settings > Integrations.".to_string())
}

// Returns the player's lifetime Battle Royale stats through the PLAYLE API.
#[tauri::command]
pub async fn fortnite_get_stats(state: State<'_, ConfigState>) -> Result<FortniteStats, String> {
    let cfg = read_config_state(&state);
    let username = configured_username(&cfg)?;

    let client = create_client()?;

    let response = client
        .get(format!("{API_BASE_URL}/api/fortnite/stats"))
        .query(&[
            ("name", username.as_str()),
            ("accountType", "epic"),
            ("timeWindow", "lifetime"),
        ])
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| format!("PLAYLE API connection failed: {}", e.without_url()))?;

    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|e| format!("Failed to read PLAYLE API response: {e}"))?;

    if !status.is_success() {
        return Err(format!("PLAYLE API returned HTTP {status}: {}", api_error(&body)));
    }

    serde_json::from_str(&body).map_err(|e| format!("Invalid PLAYLE API response: {e}"))
}

// ---------- Item shop ----------

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FortniteShopItem {
    id: String,
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    item_type: String,
    #[serde(default)]
    rarity: String,
    #[serde(default)]
    rarity_value: String,
    #[serde(default)]
    image: Option<String>,
    #[serde(default)]
    featured_image: Option<String>,
    #[serde(default)]
    regular_price: Option<i64>,
    #[serde(default)]
    final_price: Option<i64>,
    #[serde(default)]
    section: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FortniteShop {
    #[serde(default)]
    date: Option<String>,
    #[serde(default)]
    vbuck_icon: Option<String>,
    #[serde(default)]
    items: Vec<FortniteShopItem>,
}

// Returns today's Battle Royale item shop through the PLAYLE API.
#[tauri::command]
pub async fn fortnite_get_shop() -> Result<FortniteShop, String> {
    let client = create_client()?;

    let response = client
        .get(format!("{API_BASE_URL}/api/fortnite/shop"))
        .query(&[("language", "en")])
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| format!("PLAYLE API connection failed: {}", e.without_url()))?;

    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|e| format!("Failed to read PLAYLE API response: {e}"))?;

    if !status.is_success() {
        return Err(format!("PLAYLE API returned HTTP {status}: {}", api_error(&body)));
    }

    serde_json::from_str(&body).map_err(|e| format!("Invalid PLAYLE API response: {e}"))
}
