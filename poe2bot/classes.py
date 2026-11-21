"""PoE2 classes and their ascendancies.

Order matters: the game (and Maxroll .build files) name ascendancies "<Class><N>", N counting from 1
in this order. Source: PathOfBuilding-PoE2 src/TreeData/0_5/tree.json ("classes" → "ascendancies").
"""
from __future__ import annotations

import re

CLASSES: dict[str, list[str]] = {
    "Ranger": ["Deadeye", "Pathfinder"],
    "Huntress": ["Amazon", "Spirit Walker", "Ritualist"],
    "Warrior": ["Titan", "Warbringer", "Smith of Kitava"],
    "Mercenary": ["Tactician", "Witchhunter", "Gemling Legionnaire"],
    "Druid": ["Oracle", "Shaman"],
    "Witch": ["Infernalist", "Blood Mage", "Lich", "Abyssal Lich"],
    "Sorceress": ["Stormweaver", "Chronomancer", "Disciple of Varashta"],
    "Monk": ["Martial Artist", "Invoker", "Acolyte of Chayula"],
}

# Class icons uploaded to the server as custom emojis ("<:name:id>"); filled in by icons.ensure_icons.
_ICONS: dict[str, str] = {}


def set_class_icons(mapping: dict[str, str]) -> None:
    _ICONS.clear()
    _ICONS.update(mapping)


def class_icon(class_name: str) -> str:
    return _ICONS.get(class_name, "")


_CLASS_OF = {asc.lower(): cls for cls, ascs in CLASSES.items() for asc in ascs}


def class_of_ascendancy(ascendancy: str) -> str:
    return _CLASS_OF.get(ascendancy.strip().lower(), "")


def from_game_id(game_id: str) -> tuple[str, str]:
    """'Huntress2' -> ('Huntress', 'Spirit Walker'); unknown -> ('', '')."""
    s = (game_id or "").strip()
    if not s:
        return "", ""
    if s.lower() in _CLASS_OF:
        return _CLASS_OF[s.lower()], next(a for a in CLASSES[_CLASS_OF[s.lower()]] if a.lower() == s.lower())
    m = re.fullmatch(r"([A-Za-z]+?)(\d*)", s)
    if not m:
        return "", ""
    cls = next((c for c in CLASSES if c.lower() == m.group(1).lower()), "")
    if not cls:
        return "", ""
    n = int(m.group(2)) if m.group(2) else 0
    ascs = CLASSES[cls]
    return cls, (ascs[n - 1] if 1 <= n <= len(ascs) else "")
