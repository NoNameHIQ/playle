import os
from dotenv import load_dotenv

load_dotenv()

STEAM_API_KEY = os.getenv("STEAM_API_KEY")
FORTNITE_API_KEY = os.getenv("FORTNITE_API_KEY")

if not STEAM_API_KEY:
    raise RuntimeError("STEAM_API_KEY is missing from .env")
