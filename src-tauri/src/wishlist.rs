use crate::models::GameSummary;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WishlistEntry {
    pub app_id: u32,
    pub name: String,
    #[serde(default)]
    pub header_image: Option<String>,
    #[serde(default)]
    pub price: Option<String>,
    #[serde(default)]
    pub discount_percent: Option<u8>,
    #[serde(default)]
    pub metacritic_score: Option<String>,
    pub added_at: u64,
}

fn wishlist_path() -> PathBuf {
    let dir = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("playle");
    let _ = std::fs::create_dir_all(&dir);
    dir.join("wishlist.json")
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn load_wishlist() -> Vec<WishlistEntry> {
    let path = wishlist_path();
    if let Ok(content) = std::fs::read_to_string(&path) {
        serde_json::from_str(&content).unwrap_or_default()
    } else {
        Vec::new()
    }
}

fn save_wishlist(list: &[WishlistEntry]) -> Result<(), String> {
    let path = wishlist_path();
    let json = serde_json::to_string_pretty(list).map_err(|e| e.to_string())?;
    std::fs::write(&path, json).map_err(|e| e.to_string())
}

pub fn add_to_wishlist(game: &GameSummary) -> Result<Vec<WishlistEntry>, String> {
    let mut list = load_wishlist();
    if list.iter().any(|e| e.app_id == game.app_id) {
        return Ok(list);
    }
    list.push(WishlistEntry {
        app_id: game.app_id,
        name: game.name.clone(),
        header_image: game.header_image.clone(),
        price: game.price.clone(),
        discount_percent: game.discount_percent,
        metacritic_score: game.metacritic_score.clone(),
        added_at: now_unix(),
    });
    save_wishlist(&list)?;
    Ok(list)
}

pub fn remove_from_wishlist(app_id: u32) -> Result<Vec<WishlistEntry>, String> {
    let mut list = load_wishlist();
    list.retain(|e| e.app_id != app_id);
    save_wishlist(&list)?;
    Ok(list)
}

pub fn is_in_wishlist(app_id: u32) -> bool {
    load_wishlist().iter().any(|e| e.app_id == app_id)
}
