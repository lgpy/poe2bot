from poe2bot.roster import render_roster

NAMES = {1: "Wanners", 2: "Tal", 3: "Mako", 4: "Jess", 5: "Rook", 6: "Ash"}


def name_of(i):
    return NAMES.get(i, f"p{i}")


ROWS = [
    (1, "Minion Army Spirit Walker", "Huntress", "Spirit Walker"),
    (2, "Twister Spirit Walker", "Huntress", "Spirit Walker"),
    (3, "Lightning Spear Amazon", "Huntress", "Amazon"),
    (4, "Ice Strike Invoker", "Monk", "Invoker"),
    (4, "Backup Invoker", "Monk", "Invoker"),   # same player, same ascendancy: counted once
    (5, "Tempest Flurry", "Monk", "Invoker"),
    (6, "Contagion Lich", "Witch", "Lich"),
]


def test_exact_format():
    assert render_roster(ROWS, name_of) == [
        "🧙 **BUILDS** — 6 players · 7 builds\n"
        "\n**Huntress** — 3 players\n"
        "• *Spirit Walker* (2): Tal — Twister Spirit Walker, Wanners — Minion Army Spirit Walker\n"
        "• *Amazon* (1): Mako — Lightning Spear Amazon\n"
        "\n**Monk** — 2 players\n"
        "• *Invoker* (2): Jess — Backup Invoker, Jess — Ice Strike Invoker, Rook — Tempest Flurry\n"
        "\n**Witch** — 1 player\n"
        "• *Lich* (1): Ash — Contagion Lich"
    ]


def test_class_filter_case_insensitive():
    out = render_roster(ROWS, name_of, class_filter="monk")
    assert len(out) == 1
    assert out[0].startswith("🧙 **BUILDS — Monk** — 2 players · 3 builds\n")
    assert "Huntress" not in out[0] and "Witch" not in out[0]


def test_class_filter_nobody():
    assert render_roster(ROWS, name_of, class_filter="Druid") == ["Nobody is playing **Druid** yet."]


def test_unknown_class_and_no_ascendancy():
    rows = [(1, "Old build", "", ""), (2, "Fresh Witch", "Witch", "")]
    out = render_roster(rows, name_of)[0]
    assert "**Witch** — 1 player\n• *No ascendancy yet* (1): Tal — Fresh Witch" in out
    assert out.endswith("**Unknown class** — re-add these builds to fill it in\n• Wanners — Old build")


def test_empty():
    assert render_roster([], name_of) == ["No builds registered yet — add one with /build add."]


def test_long_roster_splits_under_limit():
    rows = [(i, f"Build number {i:03d} with a long name", "Monk", "Invoker") for i in range(200)]
    chunks = render_roster(rows, name_of, limit=2000)
    assert all(len(c) <= 2000 for c in chunks)
    joined = "\n".join(chunks)
    assert all(f"Build number {i:03d}" in joined for i in range(200))
