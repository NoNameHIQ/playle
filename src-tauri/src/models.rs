use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameSummary {
    pub app_id: u32,
    pub name: String,
    pub header_image: Option<String>,
    pub price: Option<String>,
    pub discount_percent: Option<u8>,
    pub metacritic_score: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameDetails {
    pub app_id: u32,
    pub name: String,
    pub header_image: Option<String>,
    pub short_description: Option<String>,
    pub price: Option<String>,
    pub discount_percent: Option<u8>,

    // PLAYLE Daily
    pub base_price: Option<i64>,
    pub is_free: bool,
    pub game_type: Option<String>,
    pub release_year: Option<u16>,

    pub genres: Vec<String>,
    pub developers: Vec<String>,
    pub publishers: Vec<String>,
    pub release_date: Option<String>,
    pub metacritic_score: Option<String>,
    pub recommendations_total: Option<u64>,
    pub supported_languages: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OwnedGame {
    pub app_id: u32,
    pub name: String,
    pub playtime_minutes: u32,
    pub header_image: Option<String>,
    pub last_played: Option<u64>,
    #[serde(default)]
    pub installed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Achievement {
    pub name: String,
    pub display_name: String,
    pub description: String,
    pub icon: Option<String>,
    pub icon_gray: Option<String>,
    pub hidden: bool,
    pub achieved: bool,
    pub unlock_time: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AchievementStats {
    pub app_id: u32,
    pub total: u32,
    pub achieved: u32,
    pub percentage: f64,
    pub achievements: Vec<Achievement>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternalGame {
    pub id: String,
    pub name: String,
    pub platform: String,
    pub install_path: String,
    pub executable_path: String,
    pub installed: bool,
    pub banner: Option<String>,
    pub logo: Option<String>,
    pub background: Option<String>,
}