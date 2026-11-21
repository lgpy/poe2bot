"""Read PoE2's native build-planner files (.build JSON — what Maxroll's planner exports).

Each entry in ``inventory_slots`` is one item for one stage; stages are told apart by
``level_interval``. Uniques carry ``unique_name``; the first line of ``additional_text``
is the base type, wrapped in display markup like ``<rgb(..)>{<b>{...}}``.
"""
from __future__ import annotations

import json
import re
from collections import Counter

from poe2bot.classes import from_game_id
from poe2bot.pob import SLOT_ORDER, ParsedBuild, PobError, UniqueNeed

_NOT_BUILD = "That file doesn't look like a PoE2 .build or Path of Building file."

_SLOT_MAP = {
    "Helm": "Helmet", "BodyArmour": "Body Armour", "Gloves": "Gloves", "Boots": "Boots",
    "Amulet": "Amulet", "Belt": "Belt", "Ring": "Ring", "Weapon": "Weapon", "Offhand": "Offhand",
    "Trinket": "Charm", "Flask": "Flask", "Jewel": "Jewel",
}


def looks_like_build_file(text: str) -> bool:
    return text.lstrip("﻿ \t\r\n").startswith("{")


def _slot(inventory_id: str) -> str:
    return _SLOT_MAP.get(re.sub(r"\d+$", "", inventory_id or ""), "Other")


def _base(additional_text: str, unique_name: str) -> str:
    first = (additional_text or "").replace("\r", "").split("\n", 1)[0]
    plain = re.sub(r"<[^<>]*>\{", "", first).replace("{", "").replace("}", "").strip()
    plain = re.sub(r"\s*\([^()]*Base\)$", "", plain).strip()
    return "" if plain.lower() == unique_name.lower() else plain


def parse_build_file(text: str) -> ParsedBuild:
    try:
        data = json.loads(text.lstrip("﻿"))
    except ValueError:
        raise PobError(_NOT_BUILD)
    if not isinstance(data, dict) or not isinstance(data.get("inventory_slots"), list):
        raise PobError(_NOT_BUILD)

    stages: dict[tuple, Counter] = {}
    base_of: dict[str, str] = {}
    slot_of: dict[str, str] = {}
    for entry in data["inventory_slots"]:
        if not isinstance(entry, dict):
            continue
        name = str(entry.get("unique_name") or "").strip()
        if not name:
            continue
        stage = tuple(entry.get("level_interval") or ())
        stages.setdefault(stage, Counter())[name] += 1
        slot_of.setdefault(name, _slot(str(entry.get("inventory_id", ""))))
        base = _base(str(entry.get("additional_text") or ""), name)
        if base and not base_of.get(name):
            base_of[name] = base

    totals: Counter = Counter()
    for c in stages.values():
        totals |= c  # max per unique across stages
    needs = [UniqueNeed(n, base_of.get(n, ""), slot_of[n], c) for n, c in totals.items()]
    needs.sort(key=lambda u: (SLOT_ORDER.index(u.slot), u.name.lower()))
    name = str(data.get("name") or "").strip() or "Unnamed build"
    class_name, ascendancy = from_game_id(str(data.get("ascendancy") or ""))
    return ParsedBuild(default_name=name, uniques=needs, class_name=class_name, ascendancy=ascendancy)
