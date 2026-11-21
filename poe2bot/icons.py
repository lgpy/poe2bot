"""Game icons for farming mechanics, uploaded to the Discord server as custom emojis.

Images come from the PoE2 wiki (poe2wiki.net) and live in poe2bot/assets/mechanics/.
If the bot can't upload them (no "Manage Expressions" permission), the plain emojis in
mechanics.ICONS are used instead.
"""
from __future__ import annotations

import hashlib
import logging
import re
from pathlib import Path

import discord

from poe2bot import mechanics

log = logging.getLogger(__name__)
ASSETS = Path(__file__).parent / "assets" / "mechanics"

ICON_FILES: dict[str, Path] = {
    "Breach": ASSETS / "breach.png",
    "Delirium": ASSETS / "delirium.png",
    "Ritual": ASSETS / "ritual.png",
    "Expedition": ASSETS / "expedition.png",
    "Abyss": ASSETS / "abyss.png",
    "Essences": ASSETS / "essences.png",
    "Trial of the Sekhemas": ASSETS / "sekhemas.png",
    "Trial of Chaos": ASSETS / "chaos.png",
    "Vaal temple / Incursion": ASSETS / "vaal.png",
    "Runes of Aldur": ASSETS / "aldur.png",
}


def emoji_name(mechanic: str) -> str:
    slug = re.sub(r"[^a-z0-9]+", "_", mechanic.lower()).strip("_")
    return (PREFIX + slug)[:32]


PREFIX = "poe2_"
FINGERPRINT_KEY = "icons_fingerprint"


async def sync_icons(guild, db) -> tuple[int, list[str]]:
    """Upload icons, replacing the server's copies if the images changed since the last upload."""
    fp = assets_fingerprint()
    added, problems = await ensure_icons(guild, replace=db.get_setting(FINGERPRINT_KEY) != fp)
    if not problems:
        db.set_setting(FINGERPRINT_KEY, fp)
    return added, problems


def assets_fingerprint() -> str:
    """Changes whenever an icon image (or the set of mechanics) changes."""
    h = hashlib.sha256()
    for mech, path in sorted(ICON_FILES.items()):
        h.update(mech.encode())
        h.update(path.read_bytes())
    return h.hexdigest()[:16]


async def ensure_icons(guild, replace: bool = False) -> tuple[int, list[str]]:
    """Make sure every mechanic has its custom emoji on the server (uploading missing ones),
    then switch the bot to use them. With replace=True the bot's emojis are re-uploaded (new images).
    Emojis for mechanics that were removed from the list are deleted.
    Returns (how many were uploaded, problems)."""
    wanted = {emoji_name(m) for m in ICON_FILES}
    problems: list[str] = []
    for e in list(guild.emojis):
        if e.name.startswith(PREFIX) and (e.name not in wanted or replace):
            try:
                await e.delete(reason="PoE2 bot: replacing mechanic icon")
            except discord.HTTPException:
                problems.append("The bot needs the **Manage Expressions** permission to replace the icons.")
                return 0, problems
    existing = {e.name: e for e in guild.emojis}
    found: dict[str, str] = {}
    added = 0
    for mech, path in ICON_FILES.items():
        name = emoji_name(mech)
        emoji = existing.get(name)
        if emoji is None:
            try:
                emoji = await guild.create_custom_emoji(name=name, image=path.read_bytes(),
                                                        reason="PoE2 bot: mechanic icon")
                added += 1
            except discord.Forbidden:
                problems.append("The bot needs the **Manage Expressions** permission to upload the icons.")
                break
            except discord.HTTPException as e:  # e.g. the server is out of emoji slots
                problems.append(f"Couldn't upload the {mech} icon: {e.text or e}")
                continue
        found[mech] = str(emoji)
    mechanics.set_custom_icons(found)
    return added, problems
