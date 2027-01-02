"""Fortnite integration: Battle Royale stats and the item shop.

Data comes from Fortnite-API.com (https://fortnite-api.com).
Stats need FORTNITE_API_KEY from .env. The item shop needs no key.

Draft: field names follow the current Fortnite-API.com v2 responses.
"""

import httpx

from fastapi import APIRouter, HTTPException, Query

from app.config import FORTNITE_API_KEY

router = APIRouter(prefix="/api/fortnite", tags=["Fortnite"])

FORTNITE_API = "https://fortnite-api.com"


async def fortnite_get(
    path: str,
    params: dict,
    api_key: str | None = None,
    timeout: int = 20,
) -> dict:
    headers = {"Accept": "application/json"}

    if api_key:
        headers["Authorization"] = api_key

    try:
        async with httpx.AsyncClient(timeout=timeout) as client:
            response = await client.get(
                f"{FORTNITE_API}{path}",
                params=params,
                headers=headers,
            )
            if response.status_code >= 400:
                raise HTTPException(
                    status_code=response.status_code,
                    detail=fortnite_error(response),
                )
            return response.json()

    except httpx.HTTPError:
        raise HTTPException(
            status_code=502,
            detail="Fortnite API is unavailable",
        )


def fortnite_error(response: httpx.Response) -> str:
    try:
        body = response.json()
    except ValueError:
        return response.text[:300] or "Fortnite API error"

    if isinstance(body, dict):
        error = body.get("error")

        if isinstance(error, str):
            return error

        if isinstance(error, dict) and error.get("message"):
            return str(error["message"])

    return "Fortnite API error"


def mode_stats(raw: dict | None) -> dict | None:
    if not isinstance(raw, dict):
        return None

    def num(key: str) -> float:
        value = raw.get(key)
        return float(value) if isinstance(value, (int, float)) else 0.0

    return {
        "wins": num("wins"),
        "kills": num("kills"),
        "deaths": num("deaths"),
        "kd": num("kd"),
        "matches": num("matches"),
        "winRate": num("winRate"),
        "minutesPlayed": num("minutesPlayed"),
        "score": num("score"),
        "killsPerMatch": num("killsPerMatch"),
        "top10": raw.get("top10"),
        "top25": raw.get("top25"),
        "updatedAt": raw.get("lastModified"),
    }


@router.get("/stats")
async def get_stats(
    name: str = Query(..., min_length=1, max_length=64),
    account_type: str = Query("epic", alias="accountType"),
    time_window: str = Query("lifetime", alias="timeWindow"),
):
    if not FORTNITE_API_KEY:
        raise HTTPException(
            status_code=500,
            detail="FORTNITE_API_KEY is missing from .env",
        )

    data = await fortnite_get(
        "/v2/stats/br/v2",
        {
            "name": name,
            "accountType": account_type,
            "timeWindow": time_window,
        },
        api_key=FORTNITE_API_KEY,
    )

    stats_data = data.get("data")

    if not stats_data:
        error = data.get("error")
        message = error.get("message") if isinstance(error, dict) else error
        raise HTTPException(
            status_code=404,
            detail=message or "Player not found",
        )

    account = stats_data.get("account") or {}
    battle_pass = stats_data.get("battlePass") or {}
    groups = ((stats_data.get("stats") or {}).get("all")) or {}

    return {
        "name": account.get("name") or name,
        "picture": account.get("picture"),
        "battlePassLevel": battle_pass.get("level"),
        "battlePassProgress": battle_pass.get("progress"),
        "overall": mode_stats(groups.get("overall")),
        "solo": mode_stats(groups.get("solo")),
        "duo": mode_stats(groups.get("duo")),
        "squad": mode_stats(groups.get("squad")),
    }


@router.get("/shop")
async def get_shop(language: str = Query("en", min_length=2, max_length=5)):
    data = await fortnite_get("/v2/shop", {"language": language})

    shop = data.get("data")

    if not shop:
        raise HTTPException(
            status_code=502,
            detail="Item shop is unavailable",
        )

    items = []

    for entry in shop.get("entries") or []:
        section = ((entry.get("layout") or {}).get("name")) or ""
        regular_price = entry.get("regularPrice")
        final_price = entry.get("finalPrice")

        bundle = entry.get("bundle")

        if isinstance(bundle, dict) and bundle.get("name"):
            bundle_type = (bundle.get("type") or {}).get("name") or "Bundle"

            items.append({
                "id": entry.get("offerId") or f"bundle-{len(items)}",
                "name": bundle["name"],
                "description": bundle.get("description") or "",
                "itemType": bundle_type,
                "rarity": "Bundle",
                "rarityValue": "bundle",
                "image": bundle.get("image"),
                "featuredImage": bundle.get("image"),
                "regularPrice": regular_price,
                "finalPrice": final_price,
                "section": section,
            })
            continue

        for item in entry.get("items") or []:
            if not item.get("name"):
                continue

            rarity = item.get("rarity") or {}
            images = item.get("images") or {}

            items.append({
                "id": item.get("id") or f"item-{len(items)}",
                "name": item["name"],
                "description": item.get("description") or "",
                "itemType": (item.get("type") or {}).get("name") or "Item",
                "rarity": rarity.get("displayValue") or "Common",
                "rarityValue": rarity.get("value") or "",
                "image": images.get("icon"),
                "featuredImage": images.get("featured"),
                "regularPrice": regular_price,
                "finalPrice": final_price,
                "section": section,
            })

    return {
        "date": shop.get("date"),
        "vbuckIcon": shop.get("vbuckIcon"),
        "items": items,
    }
