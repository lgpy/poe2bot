"""Catalog of every PoE2 unique, pulled from the PoE2 wiki's public Cargo API."""
from __future__ import annotations

import asyncio
import html
from dataclasses import dataclass, replace
from urllib.parse import quote

import aiohttp

API = "https://www.poe2wiki.net/w/api.php"
WIKI = "https://www.poe2wiki.net/wiki/"
_PAGE = 500
_IMG_BATCH = 50

_WEAPONS = {"Bow", "Crossbow", "Dagger", "One Hand Mace", "Two Hand Mace", "One Hand Sword",
            "Two Hand Sword", "Quarterstaff", "Spear", "Staff", "Wand", "Talisman", "Claw",
            "One Hand Axe", "Two Hand Axe", "Flail", "Trap"}
_OFFHANDS = {"Buckler", "Focus", "Quiver", "Shield", "Sceptre"}
_SAME = {"Amulet", "Belt", "Body Armour", "Boots", "Gloves", "Helmet", "Ring", "Charm", "Jewel"}


class CatalogError(Exception):
    pass


@dataclass(frozen=True)
class CatalogEntry:
    name: str
    base: str
    item_class: str
    slot: str
    image_url: str
    wiki_url: str


def class_to_slot(item_class: str) -> str:
    c = item_class.strip()
    if c in _WEAPONS:
        return "Weapon"
    if c in _OFFHANDS:
        return "Offhand"
    if c.endswith("Flask"):
        return "Flask"
    if c in _SAME:
        return c
    return "Other"


def _wiki_url(name: str) -> str:
    return WIKI + quote(name.replace(" ", "_"), safe="_()-,.")


def parse_cargo_rows(rows: list[dict]) -> list[CatalogEntry]:
    best: dict[str, tuple[bool, CatalogEntry, str]] = {}
    for r in rows:
        t = r.get("title", {}) if isinstance(r, dict) else {}
        name = html.unescape(str(t.get("name") or "")).strip()
        if not name:
            continue
        cls = html.unescape(str(t.get("class") or "")).strip()
        entry = CatalogEntry(
            name=name,
            base=html.unescape(str(t.get("base item") or "")).strip(),
            item_class=cls,
            slot=class_to_slot(cls),
            image_url="",
            wiki_url=_wiki_url(name),
        )
        icon = html.unescape(str(t.get("inventory icon") or "")).strip()
        drop = str(t.get("drop enabled") or "") == "1"
        key = name.lower()
        if key not in best or (drop and not best[key][0]):
            best[key] = (drop, entry, icon)
    return [e for _, e, _ in best.values()]


def _icons(rows: list[dict]) -> dict[str, str]:
    """lower(name) -> icon file title, using the same preference as parse_cargo_rows."""
    out: dict[str, tuple[bool, str]] = {}
    for r in rows:
        t = r.get("title", {})
        name = html.unescape(str(t.get("name") or "")).strip().lower()
        icon = html.unescape(str(t.get("inventory icon") or "")).strip()
        drop = str(t.get("drop enabled") or "") == "1"
        if name and icon and (name not in out or (drop and not out[name][0])):
            out[name] = (drop, icon)
    return {k: v for k, (_, v) in out.items()}


def parse_imageinfo(resp: dict) -> dict[str, str]:
    pages = (resp.get("query") or {}).get("pages") or {}
    out = {}
    for p in pages.values():
        info = p.get("imageinfo")
        if info and info[0].get("url"):
            out[p["title"]] = info[0]["url"]
    return out


async def _get_json(session, params: dict) -> dict:
    try:
        async with session.get(API, params=params, timeout=aiohttp.ClientTimeout(total=30)) as resp:
            if resp.status != 200:
                raise CatalogError(f"wiki returned HTTP {resp.status}")
            data = await resp.json(content_type=None)
    except CatalogError:
        raise
    except (aiohttp.ClientError, asyncio.TimeoutError, ValueError) as e:
        raise CatalogError(f"wiki request failed: {e}") from e
    if not isinstance(data, dict):
        raise CatalogError("wiki returned unexpected data")
    return data


async def fetch_catalog(session) -> list[CatalogEntry]:
    rows: list[dict] = []
    offset = 0
    while True:
        data = await _get_json(session, {
            "action": "cargoquery", "format": "json", "tables": "items",
            "fields": "items.name,items.base_item,items.class,items.inventory_icon,items.drop_enabled",
            "where": 'items.rarity="Unique"', "limit": str(_PAGE), "offset": str(offset),
        })
        batch = data.get("cargoquery")
        if not isinstance(batch, list):
            raise CatalogError("wiki returned unexpected data")
        rows += batch
        if len(batch) < _PAGE:
            break
        offset += _PAGE
    rows = [r for r in rows if isinstance(r, dict) and isinstance(r.get("title"), dict)]
    try:
        entries = parse_cargo_rows(rows)
        icons = _icons(rows)
    except (AttributeError, KeyError, TypeError, IndexError) as e:
        raise CatalogError(f"wiki returned malformed rows: {e}") from e
    if not entries:
        raise CatalogError("wiki returned no uniques")

    titles = sorted(set(icons.values()))
    urls: dict[str, str] = {}
    for i in range(0, len(titles), _IMG_BATCH):
        data = await _get_json(session, {
            "action": "query", "format": "json", "prop": "imageinfo", "iiprop": "url",
            "titles": "|".join(titles[i:i + _IMG_BATCH]),
        })
        try:
            urls.update(parse_imageinfo(data))
        except (AttributeError, KeyError, TypeError, IndexError) as e:
            raise CatalogError(f"wiki returned malformed image data: {e}") from e
    return [replace(e, image_url=urls.get(icons.get(e.name.lower(), ""), "")) for e in entries]
