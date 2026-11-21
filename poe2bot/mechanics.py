"""Mechanics players can say they're farming (/farming). Edit this list when the league changes.
Order here is the order shown in the dropdown and used to break ties in /farms.
Every mechanic needs an icon (an emoji) in ICONS."""

MECHANICS: list[str] = [
    "Breach",
    "Delirium",
    "Ritual",
    "Expedition",
    "Abyss",
    "Essences",
    "Trial of the Sekhemas",
    "Trial of Chaos",
    "Pinnacle bosses",
    "Vaal temple / Incursion",
    "Runes of Aldur",
]

ICONS: dict[str, str] = {
    "Breach": "🖐️",
    "Delirium": "🌫️",
    "Ritual": "🩸",
    "Expedition": "⛏️",
    "Abyss": "🕳️",
    "Essences": "🔮",
    "Trial of the Sekhemas": "🏜️",
    "Trial of Chaos": "🎲",
    "Pinnacle bosses": "👑",
    "Vaal temple / Incursion": "🛕",
    "Runes of Aldur": "🗿",
}


def icon(mechanic: str) -> str:
    return ICONS.get(mechanic, "")
