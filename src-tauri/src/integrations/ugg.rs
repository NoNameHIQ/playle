use reqwest::Client;
use serde::Serialize;
use serde_json::{json, Value};
use std::time::Duration;

const UGG_API_URL: &str = "https://u.gg/api";

const URL_QUERY: &str = r#"
query Url($url: String!, $anonId: String) {
    url(url: $url, anonId: $anonId) {
        success
        __typename
    }
}
"#;

const LIVE_GAME_QUERY: &str = r#"
query LiveGameExists(
    $regionId: String!,
    $riotUserName: String!,
    $riotTagLine: String!
) {
    liveGameExists(
        regionId: $regionId,
        riotUserName: $riotUserName,
        riotTagLine: $riotTagLine
    )
}
"#;

const RANK_SNAPSHOTS_QUERY: &str = r#"
query getSummonerRankSnapshots(
    $queueType: [Int],
    $regionId: String!,
    $riotUserName: String!,
    $riotTagLine: String!
) {
    getSummonerRankSnapshots(
        queueType: $queueType,
        regionId: $regionId,
        riotUserName: $riotUserName,
        riotTagLine: $riotTagLine
    ) {
        insertedAt
        losses
        lp
        promoProgress
        queueId
        rank
        tier
        wins
    }
}
"#;

const MATCH_SUMMARIES_QUERY: &str = r#"
query FetchMatchSummaries(
    $championId: [Int],
    $page: Int,
    $queueType: [Int],
    $duoRiotUserName: String,
    $duoRiotTagLine: String,
    $regionId: String!,
    $role: [Int],
    $seasonIds: [Int]!,
    $riotUserName: String!,
    $riotTagLine: String!
) {
    fetchPlayerMatchSummaries(
        championId: $championId
        page: $page
        queueType: $queueType
        duoRiotUserName: $duoRiotUserName
        duoRiotTagLine: $duoRiotTagLine
        regionId: $regionId
        role: $role
        seasonIds: $seasonIds
        riotUserName: $riotUserName
        riotTagLine: $riotTagLine
    ) {
        finishedMatchSummaries
        totalNumMatches
        matchSummaries {
            assists
            augments
            championId
            cs
            damage
            deaths
            gold
            items
            jungleCs
            killParticipation
            kills
            level
            matchCreationTime
            matchDuration
            matchId
            maximumKillStreak
            primaryStyle
            queueType
            regionId
            role
            runes
            subStyle
            summonerName
            riotUserName
            riotTagLine
            summonerSpells
            psHardCarry
            psTeamPlay
            lpInfo {
                lp
                placement
                promoProgress
                promoTarget
                promotedTo {
                    tier
                    rank
                }
            }
            teamA {
                championId
                summonerName
                riotUserName
                riotTagLine
                teamId
                role
                hardCarry
                teamplay
                placement
                playerSubteamId
            }
            teamB {
                championId
                summonerName
                riotUserName
                riotTagLine
                teamId
                role
                hardCarry
                teamplay
                placement
                playerSubteamId
            }
            version
            visionScore
            win
            roleQuestCompletion
            roleBoundItem
            laneResult
        }
    }
}
"#;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct GraphqlRequest<'a> {
    operation_name: &'a str,
    query: &'a str,
    variables: Value,
}

#[derive(Debug, serde::Deserialize)]
struct GraphqlError {
    message: String,
}

#[derive(Debug, serde::Deserialize)]
struct GraphqlResponse {
    data: Option<Value>,
    errors: Option<Vec<GraphqlError>>,
}

fn create_client() -> Result<Client, String> {
    Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent("PLAYLE/0.4.5")
        .build()
        .map_err(|e| format!("Failed to create U.GG HTTP client: {e}"))
}

async fn post_graphql(
    operation_name: &str,
    query: &str,
    variables: Value,
) -> Result<Value, String> {
    let client = create_client()?;

    let request = GraphqlRequest {
        operation_name,
        query,
        variables,
    };

    let response = client
        .post(UGG_API_URL)
        .header("Content-Type", "application/json")
        .header("Origin", "https://u.gg")
        .header("Referer", "https://u.gg/")
        .json(&request)
        .send()
        .await
        .map_err(|e| format!("U.GG request failed: {e}"))?;

    let status = response.status();

    let body = response
        .text()
        .await
        .map_err(|e| format!("Failed to read U.GG response: {e}"))?;

    if !status.is_success() {
        return Err(format!(
            "U.GG returned HTTP {}: {}",
            status,
            body.chars().take(500).collect::<String>()
        ));
    }

    let response: GraphqlResponse = serde_json::from_str(&body)
        .map_err(|e| format!("Invalid U.GG response: {e}"))?;

    if let Some(errors) = response.errors {
        if !errors.is_empty() {
            let messages = errors
                .into_iter()
                .map(|error| error.message)
                .collect::<Vec<_>>()
                .join("; ");

            return Err(format!("U.GG GraphQL error: {messages}"));
        }
    }

    response
        .data
        .ok_or_else(|| "U.GG returned an empty GraphQL response".to_string())
}

fn validate_profile(
    riot_user_name: &str,
    riot_tag_line: &str,
    region_id: &str,
) -> Result<(), String> {
    if riot_user_name.trim().is_empty() {
        return Err("Riot ID name cannot be empty".into());
    }

    if riot_tag_line.trim().is_empty() {
        return Err("Riot ID tagline cannot be empty".into());
    }

    if region_id.trim().is_empty()
        || !region_id.chars().all(|c| c.is_ascii_alphanumeric())
    {
        return Err("Invalid U.GG region ID".into());
    }

    Ok(())
}

// Opens/initializes the player's U.GG profile URL.
#[tauri::command]
pub async fn ugg_open_profile(
    riot_user_name: String,
    riot_tag_line: String,
    region_id: String,
    anon_id: Option<String>,
) -> Result<Value, String> {
    validate_profile(&riot_user_name, &riot_tag_line, &region_id)?;

    let profile_slug = format!(
        "{}-{}",
        urlencoding::encode(riot_user_name.trim()),
        urlencoding::encode(riot_tag_line.trim())
    );

    let profile_url = format!(
        "/lol/profile/{}/{}/overview",
        region_id.to_lowercase(),
        profile_slug
    );

    let data = post_graphql(
        "Url",
        URL_QUERY,
        json!({
            "url": profile_url,
            "anonId": anon_id
        }),
    )
    .await?;

    Ok(data)
}

// Returns the player's ranked LP snapshots.
#[tauri::command]
pub async fn ugg_get_rank_snapshots(
    riot_user_name: String,
    riot_tag_line: String,
    region_id: String,
    queue_type: Option<Vec<i32>>,
) -> Result<Value, String> {
    validate_profile(&riot_user_name, &riot_tag_line, &region_id)?;

    let data = post_graphql(
        "getSummonerRankSnapshots",
        RANK_SNAPSHOTS_QUERY,
        json!({
            "riotUserName": riot_user_name.trim(),
            "riotTagLine": riot_tag_line.trim(),
            "regionId": region_id.to_lowercase(),
            "queueType": queue_type
        }),
    )
    .await?;

    Ok(data)
}

// Checks whether the player is currently in a live game.
#[tauri::command]
pub async fn ugg_live_game_exists(
    riot_user_name: String,
    riot_tag_line: String,
    region_id: String,
) -> Result<bool, String> {
    validate_profile(&riot_user_name, &riot_tag_line, &region_id)?;

    let data = post_graphql(
        "LiveGameExists",
        LIVE_GAME_QUERY,
        json!({
            "riotUserName": riot_user_name.trim(),
            "riotTagLine": riot_tag_line.trim(),
            "regionId": region_id.to_lowercase()
        }),
    )
    .await?;

    data.get("liveGameExists")
        .and_then(Value::as_bool)
        .ok_or_else(|| "U.GG returned an invalid live-game response".into())
}

// Returns the player's match history.
#[tauri::command]
pub async fn ugg_get_match_history(
    riot_user_name: String,
    riot_tag_line: String,
    region_id: String,
    season_ids: Vec<i32>,
    page: Option<i32>,
    queue_type: Option<Vec<i32>>,
    champion_id: Option<Vec<i32>>,
    role: Option<Vec<i32>>,
    duo_riot_user_name: Option<String>,
    duo_riot_tag_line: Option<String>,
) -> Result<Value, String> {
    validate_profile(&riot_user_name, &riot_tag_line, &region_id)?;

    if season_ids.is_empty() {
        return Err("At least one season ID is required".into());
    }

    if page.is_some_and(|value| value < 1) {
        return Err("Page must be at least 1".into());
    }

    let data = post_graphql(
        "FetchMatchSummaries",
        MATCH_SUMMARIES_QUERY,
        json!({
            "riotUserName": riot_user_name.trim(),
            "riotTagLine": riot_tag_line.trim(),
            "regionId": region_id.to_lowercase(),
            "seasonIds": season_ids,
            "page": page.unwrap_or(1),
            "queueType": queue_type,
            "championId": champion_id,
            "role": role,
            "duoRiotUserName": duo_riot_user_name,
            "duoRiotTagLine": duo_riot_tag_line
        }),
    )
    .await?;

    Ok(data)
}
