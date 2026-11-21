"""Build a PoE2 loot-filter snippet that highlights the base types of wanted uniques.

Two tiers: build-enabling bases get a loud block (first, so it wins), nice-to-have bases a quieter one.
"""
from __future__ import annotations

from datetime import date

from poe2bot.wanted import WantedLine

_CORE_STYLE = [
    "    SetFontSize 45",
    "    SetTextColor 255 255 255 255",
    "    SetBorderColor 255 0 255 255",
    "    SetBackgroundColor 175 96 37 255",
    "    PlayAlertSound 6 300",
    "    PlayEffect Pink",
    "    MinimapIcon 0 Pink Star",
]
_NICE_STYLE = [
    "    SetFontSize 40",
    "    SetTextColor 255 255 255 255",
    "    SetBorderColor 175 96 37 255",
    "    MinimapIcon 2 Brown Circle",
]


def _bases(lines: list[WantedLine]) -> set[str]:
    return {l.base for l in lines if '"' not in l.base and l.base.strip()}


def _block(title: str, bases: set[str], style: list[str]) -> list[str]:
    return [f"# {title}", "Show", "    Rarity Unique",
            "    BaseType == " + " ".join(f'"{b}"' for b in sorted(bases)), *style]


def build_filter(lines: list[WantedLine], today: date | None = None) -> str:
    today = today or date.today()
    out = [
        "# PoE2 wanted uniques — paste at the TOP of your filter",
        f"# Generated {today.isoformat()}. Highlights base types; other uniques on these bases light up too.",
    ]
    core = _bases([l for l in lines if l.core])
    nice = _bases([l for l in lines if not l.core]) - core
    if not core and not nice:
        out.append("# Nothing wanted right now.")
    if core:
        out += _block("Build-enabling", core, _CORE_STYLE)
    if nice:
        if core:
            out.append("")
        out += _block("Nice to have", nice, _NICE_STYLE)
    return "\n".join(out) + "\n"
