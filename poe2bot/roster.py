"""Who's playing what: builds grouped by class and ascendancy, with player counts."""
from __future__ import annotations

from collections import defaultdict
from typing import Callable

from poe2bot.classes import class_icon
from poe2bot.text import split_messages, wrap_items

NO_ASC = "No ascendancy yet"


def _plural(n: int, word: str) -> str:
    return f"{n} {word}" if n == 1 else f"{n} {word}s"


def render_roster(rows: list[tuple[int, str, str, str]], name_of: Callable[[int], str],
                  class_filter: str | None = None, limit: int = 2000) -> list[str]:
    """rows: (owner_id, build name, class, ascendancy)."""
    if class_filter:
        rows = [r for r in rows if r[2].lower() == class_filter.strip().lower()]
        if not rows:
            return [f"Nobody is playing **{class_filter.strip()}** yet."]
    if not rows:
        return ["No builds registered yet — add one with /build add."]

    known = [r for r in rows if r[2]]
    unknown = [r for r in rows if not r[2]]
    tree: dict[str, dict[str, list[tuple[int, str]]]] = defaultdict(lambda: defaultdict(list))
    for owner, build, cls, asc in known:
        tree[cls][asc or NO_ASC].append((owner, build))

    def players(entries) -> int:
        return len({o for o, _ in entries})

    title = f"BUILDS — {known[0][2]}" if class_filter and known else "BUILDS"
    out = [f"🧙 **{title}** — {_plural(len({r[0] for r in rows}), 'player')} · {_plural(len(rows), 'build')}"]

    def entry(owner: int, build: str) -> str:
        return f"{name_of(owner)} — {build}"

    def class_players(cls: str) -> int:
        return players([e for entries in tree[cls].values() for e in entries])

    for cls in sorted(tree, key=lambda c: (-class_players(c), c)):
        label = f"{class_icon(cls)} **{cls}**" if class_icon(cls) else f"**{cls}**"
        out += ["", f"{label} — {_plural(class_players(cls), 'player')}"]
        ascs = tree[cls]
        for asc in sorted(ascs, key=lambda a: (-players(ascs[a]), a == NO_ASC, a)):
            entries = sorted(ascs[asc], key=lambda e: (name_of(e[0]).lower(), e[1].lower()))
            out += wrap_items(f"• *{asc}* ({players(entries)}): ", f"• *{asc}* (cont.): ",
                              [entry(o, b) for o, b in entries])
    if unknown:
        out += ["", "**Unknown class** — re-add these builds to fill it in"]
        entries = sorted(unknown, key=lambda r: (name_of(r[0]).lower(), r[1].lower()))
        out += wrap_items("• ", "• ", [entry(o, b) for o, b, _, _ in entries])
    return split_messages(out, limit)
