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


# Game icons uploaded to the server as custom emojis ("<:name:id>"); filled in by icons.ensure_icons.
_CUSTOM: dict[str, str] = {}


def set_custom_icons(mapping: dict[str, str]) -> None:
    _CUSTOM.clear()
    _CUSTOM.update(mapping)


def icon(mechanic: str) -> str:
    """The game icon if it's on the server, else the plain emoji."""
    return _CUSTOM.get(mechanic) or ICONS.get(mechanic, "")
