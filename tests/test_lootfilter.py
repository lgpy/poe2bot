from datetime import date

from poe2bot.lootfilter import build_filter
from poe2bot.wanted import WantedLine

D = date(2026, 11, 21)
HEADER = (
    "# PoE2 wanted uniques — paste at the TOP of your filter\n"
    "# Generated 2026-11-21. Highlights base types; other uniques on these bases light up too.\n"
)
CORE_STYLE = (
    "    SetFontSize 45\n"
    "    SetTextColor 255 255 255 255\n"
    "    SetBorderColor 255 0 255 255\n"
    "    SetBackgroundColor 175 96 37 255\n"
    "    PlayAlertSound 6 300\n"
    "    PlayEffect Pink\n"
    "    MinimapIcon 0 Pink Star\n"
)
NICE_STYLE = (
    "    SetFontSize 40\n"
    "    SetTextColor 255 255 255 255\n"
    "    SetBorderColor 175 96 37 255\n"
    "    MinimapIcon 2 Brown Circle\n"
)


def wl(name, base, core=False):
    return WantedLine(name, base, "Ring", [(1, 1)], core)


def test_two_tier_blocks_core_first():
    out = build_filter([
        wl("Headhunter", "Heavy Belt", core=True),
        wl("Ventor's Gamble", "Gold Ring"),
        wl("Kalandra's Touch", "Ring", core=True),
        wl("Other", "Heavy Belt"),  # base already loud via core → not repeated in nice block
    ], today=D)
    assert out == (
        HEADER
        + "# Build-enabling\nShow\n    Rarity Unique\n" + '    BaseType == "Heavy Belt" "Ring"\n' + CORE_STYLE
        + "\n# Nice to have\nShow\n    Rarity Unique\n" + '    BaseType == "Gold Ring"\n' + NICE_STYLE
    )


def test_only_nice():
    out = build_filter([wl("A", "Gold Ring"), wl("B", "Gold Ring")], today=D)
    assert out == HEADER + "# Nice to have\nShow\n    Rarity Unique\n" + '    BaseType == "Gold Ring"\n' + NICE_STYLE


def test_empty():
    assert build_filter([], today=D) == HEADER + "# Nothing wanted right now.\n"


def test_quotes_in_base_skipped():
    out = build_filter([wl("A", 'Bad "Base'), wl("B", "Gold Ring")], today=D)
    assert '    BaseType == "Gold Ring"\n' in out
    assert "Bad" not in out
    assert build_filter([wl("A", 'Bad "Base')], today=D).endswith("# Nothing wanted right now.\n")
