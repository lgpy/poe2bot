from poe2bot.db import Need
from poe2bot.wanted import WantedLine, aggregate, render_list

NAMES = {1: "Jess", 2: "Mako", 3: "Rook"}


def name_of(i):
    return NAMES.get(i, f"p{i}")


def test_aggregate_groups_players():
    lines = aggregate([
        Need(2, "Headhunter", "Heavy Belt", "Belt", 1),
        Need(1, "Headhunter", "Heavy Belt", "Belt", 1),
    ])
    assert lines == [WantedLine("Headhunter", "Heavy Belt", "Belt", [(1, 1), (2, 1)])]


def test_sort_order():
    lines = aggregate([
        Need(1, "Zebra", "Heavy Belt", "Belt", 1),
        Need(1, "Ventor's Gamble", "Gold Ring", "Ring", 1),
        Need(1, "Abyss", "Heavy Belt", "Belt", 1),
        Need(1, "Crown", "Circlet", "Helmet", 1),
    ])
    assert [l.name for l in lines] == ["Crown", "Ventor's Gamble", "Abyss", "Zebra"]


def test_render_exact_format():
    lines = aggregate([
        Need(1, "Headhunter", "Heavy Belt", "Belt", 1),
        Need(2, "Headhunter", "Heavy Belt", "Belt", 1),
        Need(3, "Ventor's Gamble", "Gold Ring", "Ring", 1),
    ])
    assert render_list(lines, name_of) == [
        "📜 **WANTED UNIQUES** — 2 items, 3 players\n"
        "\n__Rings__\n"
        "• **Ventor's Gamble** (Gold Ring) — Rook\n"
        "\n__Belts__\n"
        "• **Headhunter** (Heavy Belt) — Jess, Mako"
    ]


def test_singular_header():
    lines = aggregate([Need(1, "Headhunter", "Heavy Belt", "Belt", 1)])
    assert render_list(lines, name_of)[0].startswith("📜 **WANTED UNIQUES** — 1 item, 1 player\n")


def test_quantity_suffix():
    lines = aggregate([Need(1, "Ventor's Gamble", "Gold Ring", "Ring", 2)])
    assert render_list(lines, name_of)[0].endswith("• **Ventor's Gamble** (Gold Ring) — Jess ×2")


def test_unknown_base_omits_parens():
    lines = aggregate([Need(1, "Trenchtimbre", "", "Weapon", 1)])
    assert render_list(lines, name_of)[0].endswith("• **Trenchtimbre** — Jess")


def test_empty():
    assert render_list([], name_of) == [
        "📜 **WANTED UNIQUES** — nothing wanted right now. Add a build with /build add."
    ]


def test_limit_counts_utf16_units():
    # Discord measures length in UTF-16 code units; emoji are 2 units each.
    needs = [Need(1, f"🔥🔥🔥 Unique {i:03d}", "Base", "Ring", 1) for i in range(200)]
    for c in render_list(aggregate(needs), name_of, limit=2000):
        assert len(c.encode("utf-16-le")) // 2 <= 2000


def test_splits_on_line_boundaries():
    needs = [Need(1 + i % 3, f"Unique Number {i:03d}", "Some Long Base Type", "Ring", 1) for i in range(300)]
    chunks = render_list(aggregate(needs), name_of, limit=2000)
    assert len(chunks) > 1
    assert all(len(c) <= 2000 for c in chunks)
    assert chunks[0].startswith("📜 **WANTED UNIQUES**")
    assert all("WANTED UNIQUES" not in c for c in chunks[1:])
    joined = "\n".join(chunks)
    for i in range(300):
        assert f"• **Unique Number {i:03d}** (Some Long Base Type) — " in joined
    all_lines = [ln for c in chunks for ln in c.split("\n")]
    assert all(ln == "" or ln.startswith(("📜", "__", "•")) for ln in all_lines)
