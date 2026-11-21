from poe2bot.farming import render_farms

NAMES = {1: "Wanners", 2: "Tal", 3: "Mako", 4: "Jess"}


def name_of(i):
    return NAMES.get(i, f"p{i}")


def test_exact_format_sorted_by_popularity_then_list_order():
    rows = [(1, "Ritual"), (2, "Breach"), (3, "Breach"), (4, "Breach"), (4, "Delirium"), (1, "Delirium")]
    assert render_farms(rows, name_of) == [
        "🌾 **FARMING** — 4 players\n"
        "\n**Breach** (3): Jess, Mako, Tal\n"
        "**Delirium** (2): Jess, Wanners\n"
        "**Ritual** (1): Wanners"
    ]


def test_empty():
    assert render_farms([], name_of) == ["Nobody has said what they're farming yet — use /farming."]


def test_many_players_wrap():
    rows = [(i, "Breach") for i in range(300)]
    chunks = render_farms(rows, name_of, limit=2000)
    assert all(len(c) <= 2000 for c in chunks)
    assert all(f"p{i}" in "\n".join(chunks) for i in range(5, 300))
