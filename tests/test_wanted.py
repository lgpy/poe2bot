from poe2bot.db import Need
from poe2bot.wanted import WantedLine, aggregate, render_list

NAMES = {1: "Jess", 2: "Mako", 3: "Rook"}


def name_of(i):
    return NAMES.get(i, f"p{i}")


def test_aggregate_groups_players_and_core_if_any():
    lines = aggregate([
        Need(2, "Headhunter", "Heavy Belt", "Belt", 1, False),
        Need(1, "Headhunter", "Heavy Belt", "Belt", 1, True),
    ])
    assert lines == [WantedLine("Headhunter", "Heavy Belt", "Belt", [(1, 1), (2, 1)], True)]


def test_render_tiers_exact_format():
    lines = aggregate([
        Need(1, "Headhunter", "Heavy Belt", "Belt", 1, True),
        Need(2, "Headhunter", "Heavy Belt", "Belt", 1, False),
        Need(3, "Kalandra's Touch", "Ring", "Ring", 2, True),
        Need(1, "Ventor's Gamble", "Gold Ring", "Ring", 1, False),
        Need(2, "Ventor's Gamble", "Gold Ring", "Ring", 1, False),
        Need(3, "Evergrasping Ring", "Pearl Ring", "Ring", 1, False),
        Need(3, "Soul Tether", "Utility Belt", "Belt", 1, False),
    ])
    assert render_list(lines, name_of) == [
        "📜 **WANTED UNIQUES** — 2 build-enabling · 3 nice-to-have · 3 players\n"
        "\n🔥 **BUILD-ENABLING — pick these up!**\n"
        "__Rings__\n"
        "• **Kalandra's Touch** (Ring) — Rook ×2\n"
        "__Belts__\n"
        "• **Headhunter** (Heavy Belt) — Jess, Mako **[2]**\n"
        "\n✨ **Nice to have**\n"
        "__Rings__: Ventor's Gamble (2), Evergrasping Ring\n"
        "__Belts__: Soul Tether"
    ]


def test_core_grouped_by_slot_then_demand():
    lines = aggregate([
        Need(1, "A Ring", "Ring", "Ring", 1, True),
        Need(1, "B Ring", "Ring", "Ring", 1, True),
        Need(2, "B Ring", "Ring", "Ring", 1, True),
        Need(1, "Belt One", "Belt", "Belt", 1, True),
        Need(1, "A Helm", "Helm", "Helmet", 1, True),
    ])
    out = render_list(lines, name_of)[0]
    # slots in gear order (Helmet, Ring, Belt); inside a slot, most-wanted first
    assert out.index("__Helmets__") < out.index("A Helm") < out.index("__Rings__")
    assert out.index("__Rings__") < out.index("B Ring") < out.index("A Ring") < out.index("__Belts__")
    assert out.index("__Belts__") < out.index("Belt One")


def test_only_nice_section_when_nothing_core():
    out = render_list(aggregate([Need(1, "Headhunter", "Heavy Belt", "Belt", 1)]), name_of)[0]
    assert out.startswith("📜 **WANTED UNIQUES** — 0 build-enabling · 1 nice-to-have · 1 player\n")
    assert "BUILD-ENABLING" not in out
    assert out.endswith("__Belts__: Headhunter")


def test_unknown_base_omits_parens():
    lines = aggregate([Need(1, "Trenchtimbre", "", "Weapon", 1, True)])
    assert render_list(lines, name_of)[0].endswith("• **Trenchtimbre** — Jess")


def test_empty():
    assert render_list([], name_of) == [
        "📜 **WANTED UNIQUES** — nothing wanted right now. Add a build with /build add."
    ]


def test_limit_counts_utf16_units():
    needs = [Need(1, f"🔥🔥🔥 Unique {i:03d}", "Base", "Ring", 1, True) for i in range(200)]
    for c in render_list(aggregate(needs), name_of, limit=2000):
        assert len(c.encode("utf-16-le")) // 2 <= 2000


def test_long_nice_slot_line_wraps_without_losing_items():
    needs = [Need(1, f"Nice Ring Number {i:03d}", "Ring", "Ring", 1) for i in range(300)]
    chunks = render_list(aggregate(needs), name_of, limit=2000)
    assert all(len(c) <= 2000 for c in chunks)
    joined = "\n".join(chunks)
    for i in range(300):
        assert f"Nice Ring Number {i:03d}" in joined


def test_splits_on_line_boundaries():
    needs = [Need(1 + i % 3, f"Unique Number {i:03d}", "Some Long Base Type", "Ring", 1, True) for i in range(300)]
    chunks = render_list(aggregate(needs), name_of, limit=2000)
    assert len(chunks) > 1
    assert all(len(c) <= 2000 for c in chunks)
    assert chunks[0].startswith("📜 **WANTED UNIQUES**")
    assert all("WANTED UNIQUES" not in c for c in chunks[1:])
    joined = "\n".join(chunks)
    for i in range(300):
        assert f"• **Unique Number {i:03d}** (Some Long Base Type) — " in joined
