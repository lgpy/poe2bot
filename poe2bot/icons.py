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

from poe2bot import classes, mechanics
from poe2bot.classes import CLASSES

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


CLASS_ASSETS = Path(__file__).parent / "assets" / "classes"


def class_emoji_name(class_name: str) -> str:
    return (PREFIX + "class_" + re.sub(r"[^a-z0-9]+", "_", class_name.lower()).strip("_"))[:32]


def class_icon_files() -> dict[str, Path]:
    """Class icons that have been dropped into assets/classes/<class>.png (e.g. monk.png)."""
    return {c: CLASS_ASSETS / f"{c.lower()}.png" for c in CLASSES if (CLASS_ASSETS / f"{c.lower()}.png").exists()}


def _all_icons() -> dict[str, tuple[str, str, Path]]:
    """emoji name -> (kind, key, image) for every icon the bot manages."""
    out = {emoji_name(m): ("mechanic", m, p) for m, p in ICON_FILES.items()}
    out.update({class_emoji_name(c): ("class", c, p) for c, p in class_icon_files().items()})
    return out


def assets_fingerprint() -> str:
    """Changes whenever an icon image (or the set of icons) changes."""
    h = hashlib.sha256()
    for name, (_, _, path) in sorted(_all_icons().items()):
        h.update(name.encode())
        h.update(path.read_bytes())
    return h.hexdigest()[:16]


async def ensure_icons(guild, replace: bool = False) -> tuple[int, list[str]]:
    """Make sure every mechanic (and class, if its image exists) has its custom emoji on the server,
    uploading missing ones, then switch the bot to use them. With replace=True the bot's emojis are
    re-uploaded (new images). Emojis for icons that were removed are deleted.
    Returns (how many were uploaded, problems)."""
    icons = _all_icons()
    wanted = set(icons)
    problems: list[str] = []
    for e in list(guild.emojis):
        if e.name.startswith(PREFIX) and (e.name not in wanted or replace):
            try:
                await e.delete(reason="PoE2 bot: replacing mechanic icon")
            except discord.HTTPException:
                problems.append("The bot needs the **Manage Expressions** permission to replace the icons.")
                return 0, problems
    existing = {e.name: e for e in guild.emojis}
    found: dict[str, dict[str, str]] = {"mechanic": {}, "class": {}}
    added = 0
    for name, (kind, key, path) in icons.items():
        emoji = existing.get(name)
        if emoji is None:
            try:
                emoji = await guild.create_custom_emoji(name=name, image=path.read_bytes(),
                                                        reason=f"PoE2 bot: {kind} icon")
                added += 1
            except discord.Forbidden:
                problems.append("The bot needs the **Manage Expressions** permission to upload the icons.")
                break
            except discord.HTTPException as e:  # e.g. the server is out of emoji slots
                problems.append(f"Couldn't upload the {key} icon: {e.text or e}")
                continue
        found[kind][key] = str(emoji)
    mechanics.set_custom_icons(found["mechanic"])
    classes.set_class_icons(found["class"])
    return added, problems
