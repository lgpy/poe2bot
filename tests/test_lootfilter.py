from datetime import date

from poe2bot.lootfilter import build_filter
from poe2bot.wanted import WantedLine

D = date(2026, 11, 21)


def wl(name, base):
    return WantedLine(name, base, "Ring", [(1, 1)])


def test_exact_block():
    out = build_filter([wl("Headhunter", "Heavy Belt"), wl("Ventor's Gamble", "Gold Ring")], today=D)
    assert out == (
        "# PoE2 wanted uniques — paste at the TOP of your filter\n"
        "# Generated 2026-11-21. Highlights base types; other uniques on these bases light up too.\n"
        "Show\n"
        "    Rarity Unique\n"
        '    BaseType == "Gold Ring" "Heavy Belt"\n'
        "    SetFontSize 45\n"
        "    SetTextColor 255 255 255 255\n"
        "    SetBorderColor 255 0 255 255\n"
        "    SetBackgroundColor 175 96 37 255\n"
        "    PlayAlertSound 6 300\n"
        "    PlayEffect Pink\n"
        "    MinimapIcon 0 Pink Star\n"
    )


def test_dedupes_bases():
    out = build_filter([wl("A", "Gold Ring"), wl("B", "Gold Ring")], today=D)
    assert '    BaseType == "Gold Ring"\n' in out


def test_empty():
    assert build_filter([], today=D) == (
        "# PoE2 wanted uniques — paste at the TOP of your filter\n"
        "# Generated 2026-11-21. Highlights base types; other uniques on these bases light up too.\n"
        "# Nothing wanted right now.\n"
    )


def test_quotes_in_base_skipped():
    out = build_filter([wl("A", 'Bad "Base'), wl("B", "Gold Ring")], today=D)
    assert '    BaseType == "Gold Ring"\n' in out
    assert "Bad" not in out
    assert build_filter([wl("A", 'Bad "Base')], today=D).endswith("# Nothing wanted right now.\n")
