
import httpx

from fastapi import APIRouter, HTTPException, Query

from app.config import STEAM_API_KEY

router = APIRouter(prefix="/api/steam", tags=["Steam"])

STEAM_API = "https://api.steampowered.com"


async def steam_get(endpoint: str, params: dict, timeout: int = 20):
    url = f"{STEAM_API}/{endpoint}"

    try:
        async with httpx.AsyncClient(timeout=timeout) as client:
            response = await client.get(url, params=params)
            response.raise_for_status()
            return response.json()

    except httpx.HTTPError:
        raise HTTPException(
            status_code=502,
            detail="Steam API is unavailable"
        )


@router.get("/profile")
async def get_profile(
    steamid: str = Query(..., min_length=17, max_length=17)
):
    data = await steam_get(
        "ISteamUser/GetPlayerSummaries/v2/",
        {
            "key": STEAM_API_KEY,
            "steamids": steamid,
        },
    )

    players = data.get("response", {}).get("players", [])

    if not players:
        raise HTTPException(
            status_code=404,
            detail="Steam profile not found"
        )

    return players[0]


@router.get("/library")
async def get_library(
    steamid: str = Query(..., min_length=17, max_length=17)
):
    data = await steam_get(
        "IPlayerService/GetOwnedGames/v1/",
        {
            "key": STEAM_API_KEY,
            "steamid": steamid,
            "include_appinfo": 1,
            "include_played_free_games": 1,
            "format": "json",
        },
    )

    return data.get("response", {})


@router.get("/recent")
async def get_recent_games(
    steamid: str = Query(..., min_length=17, max_length=17),
    count: int = Query(10, ge=1, le=100)
):
    data = await steam_get(
        "IPlayerService/GetRecentlyPlayedGames/v1/",
        {
            "key": STEAM_API_KEY,
            "steamid": steamid,
            "count": count,
            "format": "json",
        },
    )

    return data.get("response", {})


@router.get("/achievements/{appid}")
async def get_achievements(
    appid: int,
    steamid: str = Query(..., min_length=17, max_length=17)
):
    params = {
        "key": STEAM_API_KEY,
        "steamid": steamid,
        "appid": appid,
    }

    player_data = await steam_get(
        "ISteamUserStats/GetPlayerAchievements/v1/",
        params,
    )

    player_stats = player_data.get("playerstats", {})

    if player_stats.get("success") is False:
        raise HTTPException(
            status_code=404,
            detail="Achievements are unavailable for this game"
        )

    schema_data = await steam_get(
        "ISteamUserStats/GetSchemaForGame/v2/",
        {
            "key": STEAM_API_KEY,
            "appid": appid,
        },
    )

    schema_achievements = (
        schema_data
        .get("game", {})
        .get("availableGameStats", {})
        .get("achievements", [])
    )

    player_achievements = player_stats.get("achievements", [])

    player_map = {
        achievement.get("apiname"): achievement
        for achievement in player_achievements
    }

    achievements = []

    for schema in schema_achievements:
        name = schema.get("name", "")
        player = player_map.get(name, {})

        achieved = bool(player.get("achieved", 0))
        unlock_time = player.get("unlocktime", 0)

        achievements.append({
            "name": name,
            "display_name": schema.get("displayName", name),
            "description": schema.get("description", ""),
            "icon": schema.get("icon"),
            "icon_gray": schema.get("icongray"),
            "hidden": bool(schema.get("hidden", 0)),
            "achieved": achieved,
            "unlock_time": unlock_time if unlock_time else None,
        })

    total = len(achievements)
    achieved = sum(1 for item in achievements if item["achieved"])

    return {
        "app_id": appid,
        "total": total,
        "achieved": achieved,
        "percentage": round(achieved / total * 100, 2) if total else 0.0,
        "achievements": achievements,
    }
