
import asyncio
import time

from fastapi import FastAPI, Request
from fastapi.responses import JSONResponse
from datetime import datetime, timezone

from app.routers import fortnite, steam

app = FastAPI(
    title="PLAYLE API",
    description="Backend API for PLAYLE Desktop",
    version="1.0.0",
)

app.include_router(steam.router)
app.include_router(fortnite.router)


# Requests per IP per 60-second window.
RATE_LIMITS = {
    "/api/steam/profile": 30,
    "/api/steam/library": 20,
    "/api/steam/recent": 30,
    "/api/fortnite/stats": 20,
    "/api/fortnite/shop": 20,
}

ACHIEVEMENTS_LIMIT = 30
WINDOW_SECONDS = 60

# (IP, endpoint) -> (window start, request count)
request_counts: dict[tuple[str, str], tuple[float, int]] = {}

rate_limit_lock = asyncio.Lock()


def get_client_ip(request: Request) -> str:
    """
    Render runs behind a reverse proxy.
    X-Forwarded-For contains the original client IP.
    """
    forwarded = request.headers.get("x-forwarded-for")

    if forwarded:
        return forwarded.split(",")[0].strip()

    if request.client:
        return request.client.host

    return "unknown"


def get_limit(path: str) -> int | None:
    if path in RATE_LIMITS:
        return RATE_LIMITS[path]

    if path.startswith("/api/steam/achievements/"):
        return ACHIEVEMENTS_LIMIT

    return None


@app.middleware("http")
async def rate_limit_middleware(request: Request, call_next):
    path = request.url.path
    limit = get_limit(path)

    if limit is None:
        return await call_next(request)

    # Only limit actual API requests.
    if request.method != "GET":
        return await call_next(request)

    ip = get_client_ip(request)
    key = (ip, path)
    now = time.monotonic()

    async with rate_limit_lock:
        # Remove expired entries to prevent unlimited memory growth.
        expired = [
            entry
            for entry, (started, _) in request_counts.items()
            if now - started >= WINDOW_SECONDS
        ]

        for entry in expired:
            request_counts.pop(entry, None)

        started, count = request_counts.get(key, (now, 0))

        if now - started >= WINDOW_SECONDS:
            started = now
            count = 0

        if count >= limit:
            retry_after = max(
                1,
                int(WINDOW_SECONDS - (now - started))
            )

            return JSONResponse(
                status_code=429,
                content={
                    "detail": "Too many requests. Please try again later.",
                    "retry_after": retry_after,
                },
                headers={
                    "Retry-After": str(retry_after),
                },
            )

        request_counts[key] = (started, count + 1)

    return await call_next(request)


@app.get("/")
async def root():
    return {
        "name": "PLAYLE API",
        "version": "1.0.0",
        "status": "online",
    }


@app.get("/health")
async def health():
    return {
        "status": "healthy",
        "timestamp": datetime.now(timezone.utc).isoformat(),
    }


@app.get("/api")
async def api_info():
    return {
        "message": "Welcome to PLAYLE API",
        "version": "1.0.0",
    }
