"""Combine everyone's needs into the shared list and render it as Discord messages."""
from __future__ import annotations

from dataclasses import dataclass
from typing import Callable

from poe2bot.db import Need
from poe2bot.pob import SLOT_ORDER

SLOT_PLURAL = {
    "Weapon": "Weapons", "Offhand": "Off-hands", "Helmet": "Helmets", "Body Armour": "Body Armours",
    "Gloves": "Gloves", "Boots": "Boots", "Amulet": "Amulets", "Ring": "Rings", "Belt": "Belts",
    "Flask": "Flasks", "Charm": "Charms", "Jewel": "Jewels", "Other": "Other",
}
EMPTY_TEXT = "📜 **WANTED UNIQUES** — nothing wanted right now. Add a build with /build add."


@dataclass(frozen=True)
class WantedLine:
    name: str
    base: str
    slot: str
    wanters: list[tuple[int, int]]  # (owner_id, remaining)


def _slot_index(slot: str) -> int:
    return SLOT_ORDER.index(slot) if slot in SLOT_ORDER else len(SLOT_ORDER)


def aggregate(needs: list[Need]) -> list[WantedLine]:
    grouped: dict[str, dict] = {}
    for n in needs:
        g = grouped.setdefault(n.name.lower(), {"name": n.name, "base": n.base, "slot": n.slot, "wanters": []})
        g["wanters"].append((n.owner_id, n.remaining))
    lines = [WantedLine(g["name"], g["base"], g["slot"], sorted(g["wanters"])) for g in grouped.values()]
    lines.sort(key=lambda l: (_slot_index(l.slot), l.name.lower()))
    return lines


def _units(s: str) -> int:
    """Length as Discord counts it (UTF-16 code units)."""
    return len(s.encode("utf-16-le")) // 2


def _plural(n: int, word: str) -> str:
    return f"{n} {word}" if n == 1 else f"{n} {word}s"


def render_list(lines: list[WantedLine], name_of: Callable[[int], str], limit: int = 2000) -> list[str]:
    if not lines:
        return [EMPTY_TEXT]
    players = {owner for l in lines for owner, _ in l.wanters}
    out = [f"📜 **WANTED UNIQUES** — {_plural(len(lines), 'item')}, {_plural(len(players), 'player')}"]
    current_slot = None
    for l in lines:
        if l.slot != current_slot:
            current_slot = l.slot
            out += ["", f"__{SLOT_PLURAL.get(l.slot, l.slot)}__"]
        who = ", ".join(name_of(o) + (f" ×{r}" if r > 1 else "") for o, r in l.wanters)
        base = f" ({l.base})" if l.base else ""
        out.append(f"• **{l.name}**{base} — {who}")

    chunks: list[str] = []
    buf: list[str] = []
    size = 0
    for ln in out:
        line = ln
        while _units(line) > limit:  # a single absurdly long line is truncated rather than breaking the split
            line = line[:-1]
        extra = _units(line) + (1 if buf else 0)
        if buf and size + extra > limit:
            chunks.append("\n".join(buf).strip("\n"))
            buf, size = [], 0
            extra = _units(line)
        if not buf and line == "":
            continue
        buf.append(line)
        size += extra
    if buf:
        chunks.append("\n".join(buf).strip("\n"))
    return chunks
