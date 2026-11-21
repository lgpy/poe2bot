"""Build a PoE2 loot-filter block that highlights the base types of wanted uniques."""
from __future__ import annotations

from datetime import date

from poe2bot.wanted import WantedLine

_STYLE = [
    "    SetFontSize 45",
    "    SetTextColor 255 255 255 255",
    "    SetBorderColor 255 0 255 255",
    "    SetBackgroundColor 175 96 37 255",
    "    PlayAlertSound 6 300",
    "    PlayEffect Pink",
    "    MinimapIcon 0 Pink Star",
]


def build_filter(lines: list[WantedLine], today: date | None = None) -> str:
    today = today or date.today()
    out = [
        "# PoE2 wanted uniques — paste at the TOP of your filter",
        f"# Generated {today.isoformat()}. Highlights base types; other uniques on these bases light up too.",
    ]
    bases = sorted({l.base for l in lines if '"' not in l.base and l.base.strip()})
    if not bases:
        out.append("# Nothing wanted right now.")
    else:
        out += ["Show", "    Rarity Unique", "    BaseType == " + " ".join(f'"{b}"' for b in bases), *_STYLE]
    return "\n".join(out) + "\n"
