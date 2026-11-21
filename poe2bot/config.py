"""Load bot settings from the environment / .env file."""
from __future__ import annotations

import os
from dataclasses import dataclass

from dotenv import load_dotenv


@dataclass(frozen=True)
class Config:
    token: str
    guild_id: int
    db_path: str


def _require(name: str) -> str:
    value = os.environ.get(name, "").strip()
    if not value:
        raise SystemExit(
            f"Missing {name}. Copy .env.example to .env and fill in {name}."
        )
    return value


def load_config() -> Config:
    load_dotenv()
    token = _require("DISCORD_TOKEN")
    guild_raw = _require("GUILD_ID")
    try:
        guild_id = int(guild_raw)
    except ValueError:
        raise SystemExit("GUILD_ID must be a number (your Discord server id).")
    db_path = os.environ.get("DB_PATH", "").strip() or "poe2bot.db"
    return Config(token=token, guild_id=guild_id, db_path=db_path)
