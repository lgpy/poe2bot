"""What everyone is farming: mechanics with player counts and names."""
from __future__ import annotations

from collections import defaultdict
from typing import Callable

from poe2bot.mechanics import MECHANICS, icon
from poe2bot.text import split_messages, wrap_items


def _index(m: str) -> int:
    return MECHANICS.index(m) if m in MECHANICS else len(MECHANICS)


def render_farms(rows: list[tuple[int, str]], name_of: Callable[[int], str], limit: int = 2000) -> list[str]:
    """rows: (owner_id, mechanic)."""
    if not rows:
        return ["Nobody has said what they're farming yet — use /farming."]
    by_mech: dict[str, set[int]] = defaultdict(set)
    for owner, mech in rows:
        by_mech[mech].add(owner)
    players = {o for o, _ in rows}
    out = [f"🌾 **FARMING** — {len(players)} player{'s' if len(players) != 1 else ''}", ""]
    for mech in sorted(by_mech, key=lambda m: (-len(by_mech[m]), _index(m), m)):
        names = sorted((name_of(o) for o in by_mech[mech]), key=str.lower)
        label = f"{icon(mech)} **{mech}**" if icon(mech) else f"**{mech}**"
        out += wrap_items(f"{label} ({len(names)}): ", f"{label} (cont.): ", names)
    return split_messages(out, limit)
