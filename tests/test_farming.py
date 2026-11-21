from poe2bot.farming import render_farms
from poe2bot.mechanics import ICONS, MECHANICS

NAMES = {1: "Wanners", 2: "Tal", 3: "Mako", 4: "Jess"}


def name_of(i):
    return NAMES.get(i, f"p{i}")


def test_every_mechanic_has_an_icon():
    assert set(ICONS) == set(MECHANICS)
    assert all(ICONS[m] for m in MECHANICS)


def test_exact_format_sorted_by_popularity_then_list_order():
    rows = [(1, "Ritual"), (2, "Breach"), (3, "Breach"), (4, "Breach"), (4, "Delirium"), (1, "Delirium")]
    assert render_farms(rows, name_of) == [
        "🌾 **FARMING** — 4 players\n"
        f"\n{ICONS['Breach']} **Breach** (3): Jess, Mako, Tal\n"
        f"{ICONS['Delirium']} **Delirium** (2): Jess, Wanners\n"
        f"{ICONS['Ritual']} **Ritual** (1): Wanners"
    ]


def test_unknown_mechanic_still_renders():
    out = render_farms([(1, "Heist")], name_of)[0]
    assert out.endswith("**Heist** (1): Wanners")


def test_empty():
    assert render_farms([], name_of) == ["Nobody has said what they're farming yet — use /farming."]


def test_many_players_wrap():
    rows = [(i, "Breach") for i in range(300)]
    chunks = render_farms(rows, name_of, limit=2000)
    assert all(len(c) <= 2000 for c in chunks)
    assert all(f"p{i}" in "\n".join(chunks) for i in range(5, 300))
