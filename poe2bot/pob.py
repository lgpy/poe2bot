"""Decode a Path of Building (PoE2) build code and pull out the uniques it uses.

A PoB code is URL-safe base64 of zlib-compressed XML. Format reference:
PathOfBuilding-PoE2 Modules/Build.lua, Classes/ItemsTab.lua, Classes/PassiveSpec.lua.
"""
from __future__ import annotations

import base64
import binascii
import re
import zlib
from collections import Counter
from dataclasses import dataclass
from xml.etree import ElementTree as ET

SLOT_ORDER: list[str] = [
    "Weapon", "Offhand", "Helmet", "Body Armour", "Gloves", "Boots",
    "Amulet", "Ring", "Belt", "Flask", "Charm", "Jewel", "Other",
]

_MAX_XML_BYTES = 20 * 1024 * 1024  # guard against zip bombs
_NOT_POB = "That doesn't look like a Path of Building code."


class PobError(Exception):
    """Raised with a message that can be shown to the player as-is."""


@dataclass(frozen=True)
class UniqueNeed:
    name: str
    base: str
    slot: str
    count: int


@dataclass(frozen=True)
class ParsedBuild:
    default_name: str
    uniques: list[UniqueNeed]
    class_name: str = ""
    ascendancy: str = ""


def normalize_slot(pob_slot: str) -> str:
    s = pob_slot.strip()
    if "Jewel Socket" in s:
        return "Jewel"
    if s.startswith("Weapon 1"):
        return "Weapon"
    if s.startswith("Weapon 2"):
        return "Offhand"
    for group in ("Ring", "Flask", "Charm"):
        if re.fullmatch(rf"{group}( \d+)?", s):
            return group
    if s in ("Helmet", "Body Armour", "Gloves", "Boots", "Amulet", "Belt"):
        return s
    return "Other"


def _clean_code(code: str) -> str:
    # Only strip known fence language tags: a PoB code is itself [A-Za-z0-9_-]+ and
    # would otherwise be mistaken for one when the fence opens on the same line.
    s = re.sub(r"```(?:text|txt|xml|pob)?(?=[ \t]*\r?\n)", "", code, flags=re.I)
    s = s.replace("`", "")
    s = re.sub(r"\s+", "", s)
    return s.replace("+", "-").replace("/", "_")


def decode_pob(code: str) -> ET.Element:
    s = _clean_code(code)
    if not s:
        raise PobError(_NOT_POB)
    try:
        raw = base64.urlsafe_b64decode(s + "=" * (-len(s) % 4))
        d = zlib.decompressobj()
        xml_bytes = d.decompress(raw, _MAX_XML_BYTES)
        if d.unconsumed_tail:
            raise PobError("That build is too large to read.")
        root = ET.fromstring(xml_bytes)
    except PobError:
        raise
    except (binascii.Error, ValueError, zlib.error, ET.ParseError):
        raise PobError(_NOT_POB)
    if not root.tag.startswith("PathOfBuilding"):
        raise PobError(_NOT_POB)
    return root


def _read_unique(item: ET.Element) -> tuple[str, str] | None:
    lines = [ln.strip() for ln in "".join(item.itertext()).splitlines()]
    for i, ln in enumerate(lines):
        if ln.startswith("Rarity:"):
            if ln.split(":", 1)[1].strip().upper() != "UNIQUE":
                return None
            rest = [x for x in lines[i + 1:] if x]
            if len(rest) < 2:
                return None
            return rest[0], rest[1]
    return None


def _default_name(root: ET.Element) -> str:
    build = root.find("Build")
    attrs = build.attrib if build is not None else {}
    asc = attrs.get("ascendClassName", "").strip()
    cls = asc if asc and asc != "None" else attrs.get("className", "").strip()
    skill_name = ""
    skills = root.find("Skills")
    if skills is not None:
        sets = skills.findall("SkillSet")
        if sets:
            active = skills.get("activeSkillSet", "1")
            container = next((s for s in sets if s.get("id") == active), sets[0])
        else:
            container = skills
        skill_list = container.findall("Skill")
        try:
            idx = int(attrs.get("mainSocketGroup", "1")) - 1
        except ValueError:
            idx = 0
        if skill_list:
            skill = skill_list[idx] if 0 <= idx < len(skill_list) else skill_list[0]
            gem = next((g for g in skill.findall("Gem") if g.get("nameSpec")), None)
            if gem is not None:
                skill_name = gem.get("nameSpec", "").strip()
    cls = cls or "Unknown build"
    return f"{cls} – {skill_name}" if skill_name else cls


def parse_pob(code: str) -> ParsedBuild:
    root = decode_pob(code)
    items_el = root.find("Items")
    uniques: dict[str, tuple[str, str]] = {}  # item id -> (name, base)
    if items_el is not None:
        for it in items_el.findall("Item"):
            info = _read_unique(it)
            if info:
                uniques[it.get("id", "")] = info

    base_of: dict[str, str] = {}
    slot_of: dict[str, str] = {}

    def tally(pairs: list[tuple[str, str]]) -> Counter:
        c: Counter = Counter()
        for item_id, slot in pairs:
            if item_id in uniques:
                name, base = uniques[item_id]
                c[name] += 1
                base_of.setdefault(name, base)
                slot_of.setdefault(name, slot)
        return c

    gear_max: Counter = Counter()
    if items_el is not None:
        for item_set in items_el.findall("ItemSet"):
            pairs = [(s.get("itemId", "0"), normalize_slot(s.get("name", ""))) for s in item_set.findall("Slot")]
            gear_max |= tally(pairs)  # | keeps the max per key

    jewel_max: Counter = Counter()
    tree = root.find("Tree")
    if tree is not None:
        for spec in tree.findall("Spec"):
            pairs = [(s.get("itemId", "0"), "Jewel") for s in spec.iter("Socket")]
            jewel_max |= tally(pairs)

    totals = gear_max + jewel_max
    needs = [UniqueNeed(n, base_of[n], slot_of[n], c) for n, c in totals.items() if c > 0]
    needs.sort(key=lambda u: (SLOT_ORDER.index(u.slot), u.name.lower()))
    build = root.find("Build")
    attrs = build.attrib if build is not None else {}
    asc = attrs.get("ascendClassName", "").strip()
    return ParsedBuild(
        default_name=_default_name(root),
        uniques=needs,
        class_name=attrs.get("className", "").strip(),
        ascendancy="" if asc in ("", "None") else asc,
    )
