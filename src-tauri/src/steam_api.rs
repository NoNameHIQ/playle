use crate::models::*;
use serde::Deserialize;
use std::sync::LazyLock;
use std::time::Duration;

const STORE_APP_DETAILS: &str = "https://store.steampowered.com/api/appdetails";
const STEAM_API: &str = "https://api.steampowered.com";

static CLIENT: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent("PLAYLE/0.4.0 (Steam companion)")
        .build()
        .expect("failed to build http client")
});

fn client() -> &'static reqwest::Client {
    &CLIENT
}

/// reqwest errors can contain the request URL, which includes the API key.
fn net_err(e: reqwest::Error) -> String {
    e.without_url().to_string()
}

// ---------- Currency ----------

fn store_country_code(code: &str) -> &'static str {
    match code.to_lowercase().as_str() {
        "pl" | "pln" => "pl",
        "de" | "eur" => "de",
        "us" | "usd" => "us",
        "gb" | "gbp" => "gb",
        "by" | "byn" => "by",
        _ => "pl",
    }
}

fn format_price(cents: i64, currency: &str) -> String {
    let amount = cents as f64 / 100.0;

    match currency {
        "PLN" => format!("{:.2} zł", amount),
        "USD" => format!("${:.2}", amount),
        "EUR" => format!("€{:.2}", amount),
        "GBP" => format!("£{:.2}", amount),
        "RUB" => format!("{} ₽", amount as i64),
        "UAH" => format!("{} ₴", amount as i64),
        "KZT" => format!("{} ₸", amount as i64),
        "BYN" => format!("{} руб.", amount as i64),
        _ => format!("{:.2} {}", amount, currency),
    }
}

// ---------- Store search ----------

pub async fn search_games(
    term: &str,
    limit: usize,
    country_code: &str,
) -> Result<Vec<GameSummary>, String> {
    use scraper::{Html, Selector};

    if term.trim().is_empty() || limit == 0 {
        return Ok(Vec::new());
    }

    let country = store_country_code(country_code);

    let row_selector = Selector::parse("a.search_result_row")
        .map_err(|e| format!("invalid Steam result selector: {}", e))?;
    let title_selector = Selector::parse(".title")
        .map_err(|e| format!("invalid Steam title selector: {}", e))?;
    let image_selector = Selector::parse("img")
        .map_err(|e| format!("invalid Steam image selector: {}", e))?;
    let price_selector = Selector::parse(".search_price")
        .map_err(|e| format!("invalid Steam price selector: {}", e))?;
    let discount_selector = Selector::parse(".search_discount span")
        .map_err(|e| format!("invalid Steam discount selector: {}", e))?;

    let page_size = 50usize;
    let mut start = 0usize;
    let mut results = Vec::new();
    let mut seen = std::collections::HashSet::new();

    loop {
       let url = format!(
            "https://store.steampowered.com/search/results/?query=&term={}&start={}&count={}&dynamic_data=&sort_by=_ASC&infinite=1&json=1&cc={}&l=en",
            urlencoding::encode(term),
            start,
            page_size,
            country
        );

        let resp = client()
            .get(&url)
            .header(
                reqwest::header::USER_AGENT,
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/131.0.0.0 Safari/537.36",
            )
            .send()
            .await
            .map_err(net_err)?;

        let status = resp.status();
        let body = resp.text().await.map_err(net_err)?;

        if !status.is_success() {
            return Err(format!("Steam search failed: {} — {}", status, body));
        }

        let parsed: serde_json::Value = serde_json::from_str(&body)
            .map_err(|e| format!("Steam returned invalid JSON: {} — {}", e, body))?;

        let html = parsed["results_html"]
            .as_str()
            .ok_or_else(|| format!("Missing results_html. Steam response: {}", body))?;

        let document = Html::parse_fragment(html);
        let mut found_on_page = 0usize;

        for row in document.select(&row_selector) {
            if results.len() >= limit {
                break;
            }

            let app_id = match row
                .value()
                .attr("data-ds-appid")
                .and_then(|value| value.split(',').next())
                .and_then(|value| value.parse::<u32>().ok())
            {
                Some(id) => id,
                None => continue,
            };

            if !seen.insert(app_id) {
                continue;
            }

            let name = row
                .select(&title_selector)
                .next()
                .map(|el| el.text().collect::<String>().trim().to_string())
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| format!("Steam App {}", app_id));

            let header_image = row
                .select(&image_selector)
                .next()
                .and_then(|img| {
                    img.value()
                        .attr("src")
                        .or_else(|| img.value().attr("data-src"))
                })
                .map(|src| src.to_string());

            let price = row
                .select(&price_selector)
                .next()
                .map(|el| {
                    el.text()
                        .collect::<String>()
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .filter(|value| !value.is_empty());

            let discount_percent = row
                .select(&discount_selector)
                .next()
                .and_then(|el| {
                    el.text()
                        .collect::<String>()
                        .trim()
                        .trim_matches('%')
                        .trim_start_matches('-')
                        .parse::<u8>()
                        .ok()
                });

            results.push(GameSummary {
                app_id,
                name,
                header_image,
                price,
                discount_percent,
                metacritic_score: None,
            });

            found_on_page += 1;
        }

        let total_count = parsed["total_count"].as_u64().unwrap_or(0) as usize;

        if results.len() >= limit
            || found_on_page == 0
            || (total_count > 0 && start + page_size >= total_count)
        {
            break;
        }

        start += page_size;
    }

    Ok(results)
}

// ---------- App details ----------

type AppDetailsResponse = std::collections::HashMap<String, AppDetailsInner>;

#[derive(Debug, Deserialize)]
struct AppDetailsInner {
    success: bool,
    data: Option<AppDetailsData>,
}

#[derive(Debug, Clone, Deserialize)]
struct AppDetailsData {
    #[serde(rename = "type")]
    game_type: Option<String>,

    name: String,

    #[serde(rename = "short_description")]
    short_description: Option<String>,

    #[serde(rename = "header_image")]
    header_image: Option<String>,

    #[serde(rename = "price_overview")]
    price_overview: Option<PriceOverview>,

    #[serde(rename = "is_free")]
    is_free: Option<bool>,

    genres: Option<Vec<NamedItem>>,
    developers: Option<Vec<String>>,
    publishers: Option<Vec<String>>,

    #[serde(rename = "release_date")]
    release_date: Option<ReleaseDate>,

    #[serde(rename = "metacritic")]
    metacritic: Option<Metacritic>,

    #[serde(rename = "recommendations")]
    recommendations: Option<Recommendations>,

    #[serde(rename = "supported_languages")]
    supported_languages: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct PriceOverview {
    initial: i64,

    #[serde(rename = "final_formatted")]
    final_formatted: String,

    #[serde(rename = "discount_percent")]
    discount_percent: u8,
}

#[derive(Debug, Clone, Deserialize)]
struct NamedItem {
    description: String,
}

#[derive(Debug, Clone, Deserialize)]
struct ReleaseDate {
    date: String,
}

#[derive(Debug, Clone, Deserialize)]
struct Metacritic {
    score: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Deserialize)]
struct Recommendations {
    total: Option<u64>,
}

pub async fn get_app_details(
    app_id: u32,
    country_code: &str,
) -> Result<GameDetails, String> {
    let country = store_country_code(country_code);

    let url = format!(
        "{}?appids={}&filters=basic,price_overview,genres,developers,publishers,release_date,metacritic,recommendations,supported_languages&cc={}&l=en",
        STORE_APP_DETAILS,
        app_id,
        country
    );

    let resp = client().get(&url).send().await.map_err(net_err)?;

    if !resp.status().is_success() {
        return Err(format!("appdetails failed: {}", resp.status()));
    }

    let parsed: AppDetailsResponse = resp.json().await.map_err(net_err)?;

    let inner = parsed
        .get(&app_id.to_string())
        .ok_or("app not found")?;

    if !inner.success {
        return Err("appdetails success=false".into());
    }

    let d = inner.data.as_ref().ok_or("no data")?;

    let price = if d.is_free.unwrap_or(false) {
        Some("Free".to_string())
    } else {
        d.price_overview.as_ref().map(|p| p.final_formatted.clone())
    };

    let release_date = d.release_date.as_ref().map(|r| r.date.clone());
    let release_year = extract_release_year(d.release_date.as_ref());

    Ok(GameDetails {
        app_id,
        name: d.name.clone(),
        header_image: d.header_image.clone(),
        short_description: d.short_description.clone(),
        price,
        discount_percent: d.price_overview.as_ref().map(|p| p.discount_percent),

        // PLAYLE Daily
        base_price: d.price_overview.as_ref().map(|p| p.initial),
        is_free: d.is_free.unwrap_or(false),
        game_type: d.game_type.clone(),
        release_year,

        genres: d.genres
            .as_ref()
            .map(|g| g.iter().map(|x| x.description.clone()).collect())
            .unwrap_or_default(),

        developers: d.developers.clone().unwrap_or_default(),
        publishers: d.publishers.clone().unwrap_or_default(),
        release_date,

        metacritic_score: d.metacritic.as_ref().and_then(|m| {
            m.score.as_ref().map(|v| {
                if let Some(n) = v.as_u64() {
                    n.to_string()
                } else {
                    v.as_str().unwrap_or("").to_string()
                }
            }).filter(|s| !s.is_empty())
        }),

        recommendations_total: d.recommendations.as_ref().and_then(|r| r.total),
        supported_languages: d.supported_languages.clone(),
    })
}

// ---------- Owned games ----------

#[derive(Debug, Deserialize)]
struct OwnedGamesResponse {
    response: OwnedGamesInner,
}

#[derive(Debug, Deserialize)]
struct OwnedGamesInner {
    games: Option<Vec<OwnedGameRaw>>,
}

#[derive(Debug, Deserialize)]
struct OwnedGameRaw {
    appid: u32,
    #[serde(default)]
    name: String,
    #[serde(rename = "playtime_forever")]
    playtime_forever: Option<u32>,
    #[serde(rename = "rtime_last_played")]
    rtime_last_played: Option<u64>,
}

pub async fn get_owned_games(
    api_key: &str,
    steam_id: &str,
) -> Result<Vec<OwnedGame>, String> {
    let url = format!(
        "{}/IPlayerService/GetOwnedGames/v1/?key={}&steamid={}&include_appinfo=true&include_played_free_games=true",
        STEAM_API,
        api_key,
        steam_id
    );

    let resp = client().get(&url).send().await.map_err(net_err)?;

    if !resp.status().is_success() {
        return Err(format!("GetOwnedGames failed: {}", resp.status()));
    }

    let parsed: OwnedGamesResponse = resp.json().await.map_err(net_err)?;
    let games = parsed.response.games.unwrap_or_default();

    Ok(games
        .into_iter()
        .map(|g| OwnedGame {
            app_id: g.appid,
            name: g.name,
            playtime_minutes: g.playtime_forever.unwrap_or(0),
            header_image: Some(format!(
                "https://cdn.cloudflare.steamstatic.com/steam/apps/{}/header.jpg",
                g.appid
            )),
            last_played: g.rtime_last_played.filter(|&t| t > 0),
            installed: false,
        })
        .collect())
}

// ---------- Achievements ----------

#[derive(Debug, Deserialize)]
struct PlayerAchievementsResponse {
    playerstats: PlayerStats,
}

#[derive(Debug, Deserialize)]
struct PlayerStats {
    achievements: Option<Vec<AchievementRaw>>,
}

#[derive(Debug, Deserialize)]
struct AchievementRaw {
    apiname: String,
    name: Option<String>,
    description: Option<String>,
    icon: Option<String>,
    #[serde(rename = "icongray")]
    icongray: Option<String>,
    hidden: Option<i32>,
    achieved: Option<i32>,
    #[serde(rename = "unlocktime")]
    unlocktime: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct AchievementSchemaResponse {
    game: AchievementSchemaGame,
}

#[derive(Debug, Deserialize)]
struct AchievementSchemaGame {
    #[serde(rename = "availableGameStats")]
    available_game_stats: Option<AvailableStats>,
}

#[derive(Debug, Deserialize)]
struct AvailableStats {
    achievements: Option<Vec<SchemaAchievement>>,
}

#[derive(Debug, Deserialize)]
struct SchemaAchievement {
    name: String,
    #[serde(rename = "displayName")]
    display_name: String,
    description: Option<String>,
    icon: Option<String>,
    #[serde(rename = "icongray")]
    icongray: Option<String>,
    hidden: Option<i32>,
}

pub async fn get_achievements(
    api_key: &str,
    steam_id: &str,
    app_id: u32,
) -> Result<AchievementStats, String> {
    let url = format!(
        "{}/ISteamUserStats/GetPlayerAchievements/v1/?key={}&steamid={}&appid={}&l=english",
        STEAM_API,
        api_key,
        steam_id,
        app_id
    );

    let resp = client().get(&url).send().await.map_err(net_err)?;
    let status = resp.status();

    if !status.is_success() {
        let body = resp.text().await.unwrap_or_default();

        if status.as_u16() == 400 && body.contains("Requested app has no stats") {
            return Ok(AchievementStats {
                app_id,
                total: 0,
                achieved: 0,
                percentage: 0.0,
                achievements: Vec::new(),
            });
        }

        return Err(format!("GetPlayerAchievements failed: {}", status));
    }

    let player: PlayerAchievementsResponse = resp.json().await.map_err(net_err)?;
    let player_achievements = player.playerstats.achievements.unwrap_or_default();

    let schema_url = format!(
        "{}/ISteamUserStats/GetSchemaForGame/v2/?key={}&appid={}&l=english",
        STEAM_API,
        api_key,
        app_id
    );

    let schema_resp = client()
        .get(&schema_url)
        .send()
        .await
        .map_err(net_err)?;

    if !schema_resp.status().is_success() {
        return Err(format!("GetSchemaForGame failed: {}", schema_resp.status()));
    }

    let schema: AchievementSchemaResponse =
        schema_resp.json().await.map_err(net_err)?;

    let schema_list = schema
        .game
        .available_game_stats
        .and_then(|s| s.achievements)
        .unwrap_or_default();

    let mut achievements = Vec::new();
    let mut achieved_count = 0u32;

    for pa in &player_achievements {
        let schema = schema_list.iter().find(|s| s.name == pa.apiname);
        let achieved = pa.achieved.unwrap_or(0) == 1;

        if achieved {
            achieved_count += 1;
        }

        achievements.push(Achievement {
            name: pa.apiname.clone(),
            display_name: schema
                .map(|s| s.display_name.clone())
                .or_else(|| pa.name.clone())
                .unwrap_or_else(|| pa.apiname.clone()),
            description: schema
                .and_then(|s| s.description.clone())
                .or_else(|| pa.description.clone())
                .unwrap_or_default(),
            icon: pa
                .icon
                .clone()
                .or_else(|| schema.and_then(|s| s.icon.clone())),
            icon_gray: pa
                .icongray
                .clone()
                .or_else(|| schema.and_then(|s| s.icongray.clone())),
            hidden: pa.hidden.unwrap_or(0) == 1
                || schema.and_then(|s| s.hidden).unwrap_or(0) == 1,
            achieved,
            unlock_time: pa.unlocktime.filter(|&t| t > 0),
        });
    }

    let total = achievements.len() as u32;

    let percentage = if total > 0 {
        (achieved_count as f64 / total as f64) * 100.0
    } else {
        0.0
    };

    Ok(AchievementStats {
        app_id,
        total,
        achieved: achieved_count,
        percentage,
        achievements,
    })
}

// ---------- Playtime ----------

pub async fn get_playtime(
    api_key: &str,
    steam_id: &str,
    app_id: u32,
) -> Result<u32, String> {
    let url = format!(
        "{}/IPlayerService/GetOwnedGames/v1/?key={}&steamid={}&include_appinfo=false&include_played_free_games=true&appids_filter[0]={}",
        STEAM_API,
        api_key,
        steam_id,
        app_id
    );

    let resp = client().get(&url).send().await.map_err(net_err)?;

    if !resp.status().is_success() {
        return Err(format!("GetOwnedGames failed: {}", resp.status()));
    }

    let parsed: OwnedGamesResponse = resp.json().await.map_err(net_err)?;

    Ok(parsed
        .response
        .games
        .and_then(|g| g.into_iter().find(|g| g.appid == app_id))
        .and_then(|g| g.playtime_forever)
        .unwrap_or(0))
}

// ---------- Top sellers ----------

#[derive(Deserialize)]
struct Featured {
    top_sellers: FeaturedList,
    specials: FeaturedList,
    new_releases: FeaturedList,
}

#[derive(Deserialize)]
struct FeaturedList {
    items: Vec<FeaturedItem>,
}

#[derive(Deserialize)]
struct FeaturedItem {
    id: u32,
    /// 0 is a single app; other values include bundles.
    #[serde(rename = "type")]
    kind: u8,
    name: String,
    header_image: Option<String>,
    final_price: Option<i64>,
    currency: Option<String>,
    discount_percent: Option<u8>,
}

pub async fn get_top_sellers(
    limit: usize,
    country_code: &str,
) -> Result<Vec<GameSummary>, String> {
    const HARDWARE: [u32; 4] = [1675200, 4165870, 4165890, 4165910];

    let country = store_country_code(country_code);

    let url = format!(
        "https://store.steampowered.com/api/featuredcategories?cc={}&l=en",
        country
    );

    let resp = client().get(&url).send().await.map_err(net_err)?;

    let data: Featured = resp
        .error_for_status()
        .map_err(net_err)?
        .json()
        .await
        .map_err(net_err)?;

    let mut seen = std::collections::HashSet::new();

    Ok(data
        .top_sellers
        .items
        .into_iter()
        .chain(data.specials.items)
        .chain(data.new_releases.items)
        .filter(|i| i.kind == 0 && !HARDWARE.contains(&i.id) && seen.insert(i.id))
        .take(limit)
        .map(|i| GameSummary {
            app_id: i.id,
            name: i.name,
            header_image: i.header_image,
            price: i.final_price.zip(i.currency).map(|(p, c)| {
                if p == 0 {
                    "Free".to_string()
                } else {
                    format_price(p, &c)
                }
            }),
            discount_percent: i.discount_percent.filter(|&d| d > 0),
            metacritic_score: None,
        })
        .collect())
}

// ---------- Public owned games (experimental, no API key) ----------

#[derive(Debug, Deserialize)]
struct SteamCommunityGamesXml {
    #[serde(rename = "game", default)]
    games: Vec<SteamCommunityGameXml>,
}

#[derive(Debug, Deserialize)]
struct SteamCommunityGameXml {
    #[serde(rename = "appID")]
    app_id: u32,
    name: String,
    #[serde(rename = "hoursOnRecord", default)]
    hours_on_record: String,
}

/// Loads owned games from the deprecated Steam Community XML endpoint.
/// This endpoint may redirect to login; if so, use the Web API key method.
pub async fn get_owned_games_public(
    steam_id: &str,
) -> Result<Vec<OwnedGame>, String> {
    let steam_id = steam_id.trim();

    if steam_id.is_empty() || !steam_id.chars().all(|c| c.is_ascii_digit()) {
        return Err("SteamID64 must contain digits only".into());
    }

    let url = format!(
        "https://steamcommunity.com/profiles/{}/games/?xml=1",
        steam_id
    );

    let response = client().get(&url).send().await.map_err(net_err)?;
    let status = response.status();
    let final_url = response.url().to_string();
    let body = response.text().await.map_err(net_err)?;

    if !status.is_success() {
        return Err(format!("Steam Community XML failed: {}", status));
    }

    if final_url.contains("/login")
        || body.contains("<html")
        || body.contains("<HTML")
    {
        return Err(
            "Steam returned a login/HTML page instead of the game-list XML. The keyless endpoint may be restricted; use a Steam Web API key.".into(),
        );
    }

    let parsed: SteamCommunityGamesXml = quick_xml::de::from_str(&body)
        .map_err(|e| format!("Could not parse Steam Community games XML: {e}"))?;

    Ok(parsed
        .games
        .into_iter()
        .map(|game| {
            let hours = game.hours_on_record.trim().parse::<f64>().unwrap_or(0.0);

            OwnedGame {
                app_id: game.app_id,
                name: game.name,
                playtime_minutes: (hours * 60.0).round() as u32,
                header_image: Some(format!(
                    "https://cdn.cloudflare.steamstatic.com/steam/apps/{}/header.jpg",
                    game.app_id
                )),
                last_played: None,
                installed: false,
            }
        })
        .collect())
}

fn extract_release_year(date: Option<&ReleaseDate>) -> Option<u16> {
    let date = date?.date.trim();

    date.split_whitespace()
        .find_map(|part| {
            let year = part.trim_matches(|c: char| !c.is_ascii_digit());

            if year.len() == 4 {
                year.parse::<u16>().ok()
            } else {
                None
            }
        })
}