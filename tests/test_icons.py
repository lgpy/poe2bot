import asyncio

import discord

from poe2bot import mechanics
from poe2bot.icons import ICON_FILES, emoji_name, ensure_icons
from poe2bot.mechanics import MECHANICS


class _Resp:
    status = 403
    reason = "Forbidden"


class FakeEmoji:
    def __init__(self, name, eid, guild=None):
        self.name, self.id, self.guild = name, eid, guild

    def __str__(self):
        return f"<:{self.name}:{self.id}>"

    async def delete(self, reason=None):
        self.guild.emojis.remove(self)


class FakeGuild:
    def __init__(self, existing=(), forbidden=False):
        self.emojis = [FakeEmoji(n, 100 + i, self) for i, n in enumerate(existing)]
        self.forbidden = forbidden
        self.created = []

    async def create_custom_emoji(self, *, name, image, reason=None):
        if self.forbidden:
            raise discord.Forbidden(_Resp(), "Missing Permissions")
        assert image[:4] == b"\x89PNG"
        e = FakeEmoji(name, 900 + len(self.created), self)
        self.created.append(name)
        self.emojis.append(e)
        return e


def teardown_function():
    mechanics.set_custom_icons({})


def test_every_mechanic_has_an_icon_file():
    assert set(ICON_FILES) == set(MECHANICS)
    for f in ICON_FILES.values():
        assert f.exists() and f.read_bytes()[:4] == b"\x89PNG" and f.stat().st_size < 256 * 1024


def test_emoji_names_are_valid():
    for m in MECHANICS:
        n = emoji_name(m)
        assert 2 <= len(n) <= 32 and n.replace("_", "").isalnum()
    assert emoji_name("Vaal temple / Incursion") == "poe2_vaal_temple_incursion"


def test_uploads_missing_and_reuses_existing():
    guild = FakeGuild(existing=[emoji_name("Breach")])
    added, problems = asyncio.run(ensure_icons(guild))
    assert problems == []
    assert added == len(MECHANICS) - 1
    assert emoji_name("Breach") not in guild.created
    assert mechanics.icon("Breach") == f"<:{emoji_name('Breach')}:100>"
    assert mechanics.icon("Ritual").startswith(f"<:{emoji_name('Ritual')}:")
    # second run uploads nothing
    added, _ = asyncio.run(ensure_icons(guild))
    assert added == 0


def test_replace_swaps_images_and_removes_retired_icons():
    retired = "poe2_pinnacle_bosses"
    guild = FakeGuild(existing=[emoji_name(m) for m in MECHANICS] + [retired, "someone_elses_emoji"])
    added, problems = asyncio.run(ensure_icons(guild, replace=True))
    assert problems == []
    assert added == len(MECHANICS)  # every icon re-uploaded with the new image
    names = [e.name for e in guild.emojis]
    assert retired not in names and "someone_elses_emoji" in names
    assert sorted(n for n in names if n.startswith("poe2_")) == sorted(emoji_name(m) for m in MECHANICS)


def test_retired_icons_removed_even_without_replace():
    guild = FakeGuild(existing=["poe2_pinnacle_bosses"])
    asyncio.run(ensure_icons(guild))
    assert "poe2_pinnacle_bosses" not in [e.name for e in guild.emojis]


def test_sync_replaces_only_when_images_change(tmp_path):
    from poe2bot.db import Database
    from poe2bot.icons import sync_icons
    db = Database(str(tmp_path / "i.db"))
    guild = FakeGuild(existing=[emoji_name(m) for m in MECHANICS])  # uploaded by an older version
    added, _ = asyncio.run(sync_icons(guild, db))
    assert added == len(MECHANICS)  # unknown fingerprint -> replaced
    added, _ = asyncio.run(sync_icons(guild, db))
    assert added == 0  # same images -> left alone


def test_class_icons_uploaded_when_files_exist(tmp_path, monkeypatch):
    from poe2bot import classes, icons
    from poe2bot.roster import render_roster
    png = next(iter(ICON_FILES.values())).read_bytes()
    (tmp_path / "monk.png").write_bytes(png)
    monkeypatch.setattr(icons, "CLASS_ASSETS", tmp_path)
    guild = FakeGuild()
    try:
        asyncio.run(ensure_icons(guild))
        assert "poe2_class_monk" in guild.created and "poe2_class_witch" not in guild.created
        assert classes.class_icon("Monk").startswith("<:poe2_class_monk:")
        out = render_roster([(1, "Ice Strike", "Monk", "Invoker")], lambda i: "Jess")[0]
        assert f"{classes.class_icon('Monk')} **Monk** — 1 player" in out
    finally:
        classes.set_class_icons({})


def test_assets_fingerprint_is_stable():
    from poe2bot.icons import assets_fingerprint
    assert assets_fingerprint() == assets_fingerprint() and len(assets_fingerprint()) >= 8


def test_no_permission_falls_back_to_plain_emoji():
    guild = FakeGuild(forbidden=True)
    added, problems = asyncio.run(ensure_icons(guild))
    assert added == 0 and problems and "Manage Expressions" in problems[0]
    assert mechanics.icon("Breach") == mechanics.ICONS["Breach"]
