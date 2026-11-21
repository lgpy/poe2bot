"""Tests for the Discord glue using small fakes (no network)."""
import asyncio
import base64
import json
import zlib

import discord

from poe2bot.cogs.builds import Builds
from poe2bot.db import Database
from poe2bot.errors import on_app_command_error
from poe2bot.list_service import CHANNEL_KEY, MESSAGES_KEY, ListService
from poe2bot.pob import UniqueNeed


class _HttpResp:
    status = 404
    reason = "Not Found"


def not_found():
    return discord.NotFound(_HttpResp(), "Unknown Message")


class FakeMessage:
    def __init__(self, channel, mid, content):
        self.channel, self.id, self.content = channel, mid, content

    async def edit(self, content, allowed_mentions=None):
        self.content = content

    async def delete(self):
        self.channel.messages.pop(self.id, None)


class FakeChannel:
    def __init__(self):
        self.messages = {}
        self._next = 1000

    async def fetch_message(self, mid):
        if mid not in self.messages:
            raise not_found()
        return self.messages[mid]

    async def send(self, content, allowed_mentions=None):
        self._next += 1
        m = FakeMessage(self, self._next, content)
        self.messages[m.id] = m
        return m

    def get_partial_message(self, mid):
        return self.messages.get(mid) or FakeMessage(self, mid, "")


class FakeBot:
    def __init__(self, channel, db):
        self.channel, self.db = channel, db
        self.http_session = None

    def get_channel(self, cid):
        return self.channel

    def get_guild(self, gid):
        return None


def test_deleted_first_message_leaves_no_orphans(tmp_path):
    db = Database(str(tmp_path / "g.db"))
    ch = FakeChannel()
    for mid in (1, 2, 3):
        ch.messages[mid] = FakeMessage(ch, mid, f"old {mid}")
    db.set_setting(CHANNEL_KEY, "42")
    db.set_setting(MESSAGES_KEY, json.dumps([1, 2, 3]))
    del ch.messages[1]  # someone deleted the first list message

    svc = ListService(FakeBot(ch, db), db, guild_id=1)
    asyncio.run(svc.refresh())

    assert all(not m.content.startswith("old") for m in ch.messages.values())
    assert sorted(ch.messages) == sorted(json.loads(db.get_setting(MESSAGES_KEY)))


# --- /build add -----------------------------------------------------------

def encode(xml):
    return base64.urlsafe_b64encode(zlib.compress(xml.encode())).decode()


EMPTY_BUILD = encode('<PathOfBuilding2><Build className="Monk"/><Items/></PathOfBuilding2>')
HH_BUILD = encode(
    '<PathOfBuilding2><Build className="Monk"/><Items>'
    '<Item id="1">Rarity: UNIQUE\nHeadhunter\nHeavy Belt\n</Item>'
    '<ItemSet id="1"><Slot name="Belt" itemId="1"/></ItemSet></Items></PathOfBuilding2>'
)


class Recorder:
    def __init__(self):
        self.calls = []
        self.views = []

    async def send(self, content=None, view=None, **kw):
        self.calls.append(content)
        self.views.append(view)


class FakeResponse:
    def __init__(self):
        self.done = False
        self.sent = []

    async def defer(self, **kw):
        self.done = True

    async def send_message(self, content=None, **kw):
        self.done = True
        self.sent.append(content)

    def is_done(self):
        return self.done


class FakeUser:
    id = 7
    guild_permissions = discord.Permissions.none()


class FakeInteraction:
    def __init__(self):
        self.user = FakeUser()
        self.response = FakeResponse()
        self.followup = Recorder()


class CountingList:
    def __init__(self):
        self.refreshes = 0

    async def refresh(self):
        self.refreshes += 1

    def name_of(self, i):
        return str(i)


class CogBot:
    def __init__(self, db):
        self.db = db
        self.list_service = CountingList()
        self.http_session = None


class FakeAttachment:
    def __init__(self, data, size=None):
        self._data = data
        self.size = len(data) if size is None else size
        self.filename = "build.txt"

    async def read(self):
        return self._data


def run_add(bot, **kw):
    inter = FakeInteraction()
    asyncio.run(Builds.add.callback(Builds(bot), inter, **kw))
    return inter


def test_empty_build_replacing_old_one_refreshes_list(tmp_path):
    db = Database(str(tmp_path / "a.db"))
    db.upsert_build(7, "Main", "s", [UniqueNeed("Headhunter", "Heavy Belt", "Belt", 1)])
    bot = CogBot(db)
    run_add(bot, link_or_code=EMPTY_BUILD, name="Main")
    assert bot.list_service.refreshes == 1
    assert db.remaining_needs() == []


def test_add_from_attachment(tmp_path):
    db = Database(str(tmp_path / "b.db"))
    bot = CogBot(db)
    inter = run_add(bot, file=FakeAttachment(HH_BUILD.encode()))
    assert [n.name for n in db.remaining_needs()] == ["Headhunter"]
    assert "Headhunter" in inter.followup.calls[-1]


def test_add_from_game_build_file(tmp_path):
    import json as _json
    data = {"name": "Spirit Walker", "inventory_slots": [
        {"inventory_id": "Ring1", "slot_x": 0, "slot_y": 0, "level_interval": [1, 100],
         "additional_text": "Ring", "unique_name": "Kalandra's Touch"}]}
    db = Database(str(tmp_path / "e.db"))
    inter = run_add(CogBot(db), file=FakeAttachment(("﻿" + _json.dumps(data)).encode("utf-8")))
    assert [n.name for n in db.remaining_needs()] == ["Kalandra's Touch"]
    assert "Spirit Walker" in inter.followup.calls[-1]


TWO_UNIQUES = encode(
    '<PathOfBuilding2><Build className="Monk"/><Items>'
    '<Item id="1">Rarity: UNIQUE\nHeadhunter\nHeavy Belt\n</Item>'
    '<Item id="2">Rarity: UNIQUE\nVentor\'s Gamble\nGold Ring\n</Item>'
    '<ItemSet id="1"><Slot name="Belt" itemId="1"/><Slot name="Ring 1" itemId="2"/></ItemSet>'
    '</Items></PathOfBuilding2>'
)


def test_add_offers_build_enabling_picker(tmp_path):
    from poe2bot.cogs.builds import CorePicker
    db = Database(str(tmp_path / "p.db"))
    bot = CogBot(db)
    inter = run_add(bot, link_or_code=TWO_UNIQUES, name="Main")
    view = inter.followup.views[-1]
    assert isinstance(view, CorePicker)
    assert sorted(o.value for o in view.select.options) == ["Headhunter", "Ventor's Gamble"]

    # someone else can't use it
    other = FakeInteraction()
    other.user = type("U", (), {"id": 99})()
    asyncio.run(view.apply(other, ["Headhunter"]))
    assert all(not n.core for n in db.remaining_needs())
    assert "isn't your build" in other.response.sent[-1]

    owner = FakeInteraction()
    asyncio.run(view.apply(owner, ["Headhunter"]))
    assert {n.name: n.core for n in db.remaining_needs()} == {"Headhunter": True, "Ventor's Gamble": False}
    assert "1 build-enabling" in owner.response.sent[-1]
    assert bot.list_service.refreshes == 2


def test_old_picker_after_build_replaced_is_honest(tmp_path):
    db = Database(str(tmp_path / "r.db"))
    bot = CogBot(db)
    first = run_add(bot, link_or_code=TWO_UNIQUES, name="Main").followup.views[-1]
    run_add(bot, link_or_code=TWO_UNIQUES, name="Main")  # replaces the build (new id)
    owner = FakeInteraction()
    asyncio.run(first.apply(owner, ["Headhunter"]))
    assert "replaced or removed" in owner.response.sent[-1]
    assert all(not n.core for n in db.remaining_needs())


def test_readding_build_keeps_core_marks_and_preselects(tmp_path):
    db = Database(str(tmp_path / "q.db"))
    bot = CogBot(db)
    inter = run_add(bot, link_or_code=TWO_UNIQUES, name="Main")
    asyncio.run(inter.followup.views[-1].apply(FakeInteraction(), ["Ventor's Gamble"]))
    inter = run_add(bot, link_or_code=TWO_UNIQUES, name="Main")
    defaults = {o.value: o.default for o in inter.followup.views[-1].select.options}
    assert defaults == {"Headhunter": False, "Ventor's Gamble": True}


class PublicResponse(FakeResponse):
    def __init__(self):
        super().__init__()
        self.ephemeral = []

    async def send_message(self, content=None, ephemeral=False, **kw):
        self.done = True
        self.sent.append(content)
        self.ephemeral.append(ephemeral)


def test_add_saves_class_and_builds_command(tmp_path):
    db = Database(str(tmp_path / "cls.db"))
    bot = CogBot(db)
    xml = ('<PathOfBuilding2><Build className="Monk" ascendClassName="Invoker"/><Items>'
           '<Item id="1">Rarity: UNIQUE\nHeadhunter\nHeavy Belt\n</Item>'
           '<ItemSet id="1"><Slot name="Belt" itemId="1"/></ItemSet></Items></PathOfBuilding2>')
    run_add(bot, link_or_code=encode(xml), name="Ice Strike")
    assert db.roster() == [(7, "Ice Strike", "Monk", "Invoker")]

    inter = FakeInteraction()
    inter.response = PublicResponse()
    asyncio.run(Builds.builds.callback(Builds(bot), inter, class_name=None, public=False))
    assert "**Monk** — 1 player" in inter.response.sent[-1]
    assert inter.response.ephemeral[-1] is True

    inter = FakeInteraction()
    inter.response = PublicResponse()
    asyncio.run(Builds.builds.callback(Builds(bot), inter, class_name="Witch", public=True))
    assert inter.response.sent[-1] == "Nobody is playing **Witch** yet."
    assert inter.response.ephemeral[-1] is False


def test_add_needs_link_or_file(tmp_path):
    bot = CogBot(Database(str(tmp_path / "c.db")))
    inter = run_add(bot)
    assert "link" in (inter.followup.calls + inter.response.sent)[-1].lower()


def test_add_rejects_huge_attachment(tmp_path):
    db = Database(str(tmp_path / "d.db"))
    inter = run_add(CogBot(db), file=FakeAttachment(b"x", size=5_000_000))
    assert "too large" in inter.followup.calls[-1].lower()
    assert db.list_builds() == []


# --- /want, /unwant, /unique ---------------------------------------------

from poe2bot.catalog import CatalogEntry  # noqa: E402
from poe2bot.cogs.wishlist import Wishlist  # noqa: E402

HH_ENTRY = CatalogEntry("Headhunter", "Heavy Belt", "Belt", "Belt",
                        "https://img/hh.png", "https://www.poe2wiki.net/wiki/Headhunter")


def wish_bot(tmp_path, catalog=True):
    db = Database(str(tmp_path / "w.db"))
    if catalog:
        db.replace_catalog([HH_ENTRY])
    return CogBot(db)


def call(cmd, bot, **kw):
    inter = FakeInteraction()
    asyncio.run(cmd.callback(Wishlist(bot), inter, **kw))
    return inter


def test_want_unknown_refused(tmp_path):
    bot = wish_bot(tmp_path)
    inter = call(Wishlist.want, bot, unique="Not A Real Item")
    assert "don't know a unique called **Not A Real Item**" in inter.response.sent[-1]
    assert bot.db.list_builds() == []
    assert bot.list_service.refreshes == 0


def test_want_then_unwant(tmp_path):
    bot = wish_bot(tmp_path)
    inter = call(Wishlist.want, bot, unique="headhunter")
    assert "Added **Headhunter** to your wishlist — the list shows you wanting 1." in inter.response.sent[-1]
    assert [n.name for n in bot.db.remaining_needs()] == ["Headhunter"]
    inter = call(Wishlist.unwant, bot, unique="Headhunter")
    assert bot.db.remaining_needs() == []
    assert bot.list_service.refreshes == 2
    inter = call(Wishlist.unwant, bot, unique="Headhunter")
    assert "isn't on your wishlist" in inter.response.sent[-1]


class EmbedFollowup:
    def __init__(self):
        self.embeds, self.files = [], []

    async def send(self, content=None, embed=None, file=None, **kw):
        self.embeds.append(embed)
        self.files.append(file)


def unique_call(bot, name):
    inter = FakeInteraction()
    inter.followup = EmbedFollowup()
    asyncio.run(Wishlist.unique.callback(Wishlist(bot), inter, name=name))
    return inter


def test_unique_embed_fields(tmp_path, monkeypatch):
    from poe2bot.cogs import wishlist as wl

    async def fake_image(session, url):
        assert url == "https://img/hh.png"
        return b"\x89PNG fake"

    monkeypatch.setattr(wl, "fetch_image", fake_image)
    bot = wish_bot(tmp_path)
    inter = unique_call(bot, "Headhunter")
    e = inter.followup.embeds[-1]
    assert e.title == "Headhunter" and e.url == HH_ENTRY.wiki_url
    # picture is attached by the bot (Discord can't hotlink the wiki)
    assert e.thumbnail.url == "attachment://unique.png"
    assert inter.followup.files[-1].filename == "unique.png"
    fields = {f.name: f.value for f in e.fields}
    assert fields["Base"] == "Heavy Belt" and fields["Class"] == "Belt"
    assert fields["Wanted by"] == "Nobody's looking for this right now."
    assert "poe2wiki.net" in e.footer.text

    bot.db.upsert_build(5, "a", "s", [UniqueNeed("Headhunter", "Heavy Belt", "Belt", 2)])
    bot.db.upsert_build(6, "a", "s", [UniqueNeed("Headhunter", "Heavy Belt", "Belt", 1)])
    inter = unique_call(bot, "headhunter")
    fields = {f.name: f.value for f in inter.followup.embeds[-1].fields}
    assert fields["Wanted by"] == "5 ×2, 6"


def test_unique_without_picture_still_sends_card(tmp_path, monkeypatch):
    from poe2bot.cogs import wishlist as wl

    async def no_image(session, url):
        return None

    monkeypatch.setattr(wl, "fetch_image", no_image)
    inter = unique_call(wish_bot(tmp_path), "Headhunter")
    assert inter.followup.embeds[-1].title == "Headhunter"
    assert inter.followup.files[-1] is None


def test_want_reply_is_honest_when_already_found(tmp_path):
    bot = wish_bot(tmp_path)
    bot.db.upsert_build(7, "Main", "s", [UniqueNeed("Headhunter", "Heavy Belt", "Belt", 1)])
    bot.db.mark_found(7, "Headhunter")
    inter = call(Wishlist.want, bot, unique="Headhunter")
    assert "already marked it found" in inter.response.sent[-1]


def test_want_reply_is_honest_when_build_already_wants_it(tmp_path):
    bot = wish_bot(tmp_path)
    bot.db.upsert_build(7, "Main", "s", [UniqueNeed("Headhunter", "Heavy Belt", "Belt", 2)])
    inter = call(Wishlist.want, bot, unique="Headhunter")
    assert "the list shows you wanting 2" in inter.response.sent[-1]
    assert "already wants" in inter.response.sent[-1]


def test_refresh_catalog_redraws_list(tmp_path, monkeypatch):
    from poe2bot.cogs import wishlist as wl

    async def fake_fetch(session):
        return [HH_ENTRY] * 1 + [CatalogEntry(f"U{i}", "B", "Ring", "Ring", "", "") for i in range(300)]

    monkeypatch.setattr(wl, "fetch_catalog", fake_fetch)
    bot = wish_bot(tmp_path, catalog=False)
    assert asyncio.run(wl.refresh_catalog(bot)) == 301
    assert bot.list_service.refreshes == 1


def test_refresh_catalog_rejects_suspiciously_small_result(tmp_path, monkeypatch):
    import pytest as _pytest
    from poe2bot.catalog import CatalogError
    from poe2bot.cogs import wishlist as wl

    async def tiny(session):
        return [HH_ENTRY]

    monkeypatch.setattr(wl, "fetch_catalog", tiny)
    bot = wish_bot(tmp_path)  # has a 1-entry catalog already
    bot.db.replace_catalog([CatalogEntry(f"U{i}", "B", "Ring", "Ring", "", "") for i in range(400)])
    with _pytest.raises(CatalogError):
        asyncio.run(wl.refresh_catalog(bot, force=True))
    assert bot.db.catalog_get("U399") is not None


def test_want_core_flag(tmp_path):
    bot = wish_bot(tmp_path)
    inter = call(Wishlist.want, bot, unique="Headhunter", core=True)
    assert [n.core for n in bot.db.remaining_needs()] == [True]
    assert "build-enabling" in inter.response.sent[-1]


def test_priority_toggles(tmp_path):
    bot = wish_bot(tmp_path)
    call(Wishlist.want, bot, unique="Headhunter")
    inter = call(Wishlist.priority, bot, unique="headhunter")
    assert "now **build-enabling**" in inter.response.sent[-1]
    assert [n.core for n in bot.db.remaining_needs()] == [True]
    inter = call(Wishlist.priority, bot, unique="Headhunter")
    assert "now **nice to have**" in inter.response.sent[-1]
    inter = call(Wishlist.priority, bot, unique="Mageblood")
    assert "isn't on your list" in inter.response.sent[-1]


def test_activity_keeps_builds_fresh(tmp_path):
    from datetime import datetime, timedelta, timezone
    bot = wish_bot(tmp_path)
    bid = bot.db.upsert_build(7, "Main", "s", [UniqueNeed("Headhunter", "Heavy Belt", "Belt", 1)])
    old = (datetime.now(timezone.utc) - timedelta(days=30)).isoformat(timespec="seconds")
    bot.db._conn.execute("UPDATE builds SET last_active = ? WHERE id = ?", (old, bid))
    bot.db._conn.commit()
    assert bot.db.stale_builds(21)
    call(Wishlist.priority, bot, unique="Headhunter")
    assert bot.db.stale_builds(21) == []


def test_catalog_empty_message(tmp_path):
    bot = wish_bot(tmp_path, catalog=False)
    for cmd, kw in ((Wishlist.want, {"unique": "Headhunter"}), (Wishlist.unique, {"name": "Headhunter"})):
        inter = call(cmd, bot, **kw)
        assert "hasn't loaded yet" in inter.response.sent[-1]


def test_build_named_wishlist_does_not_clobber_wishlist(tmp_path):
    bot = wish_bot(tmp_path)
    call(Wishlist.want, bot, unique="Headhunter")
    run_add(bot, link_or_code=EMPTY_BUILD, name="wishlist")
    assert [n.name for n in bot.db.remaining_needs()] == ["Headhunter"]


# --- /farming and /farms ------------------------------------------------

from poe2bot.cogs.farms import FarmPicker, Farms  # noqa: E402


class ViewResponse(FakeResponse):
    def __init__(self):
        super().__init__()
        self.views, self.ephemeral = [], []

    async def send_message(self, content=None, view=None, ephemeral=False, **kw):
        self.done = True
        self.sent.append(content)
        self.views.append(view)
        self.ephemeral.append(ephemeral)


async def _make_picker(bot):
    return FarmPicker(bot, 7, [])


def test_farming_picker_preselects_and_saves(tmp_path):
    db = Database(str(tmp_path / "f.db"))
    db.set_farms(7, ["Ritual"])
    bot = CogBot(db)
    inter = FakeInteraction()
    inter.response = ViewResponse()
    asyncio.run(Farms.farming.callback(Farms(bot), inter))
    view = inter.response.views[-1]
    assert isinstance(view, FarmPicker)
    assert {o.value for o in view.select.options if o.default} == {"Ritual"}
    assert view.select.min_values == 0
    # dropdown shows the game icon once it's on the server
    from poe2bot import mechanics
    mechanics.set_custom_icons({"Breach": "<:poe2_breach:1234567890123456789>"})
    try:
        v2 = asyncio.run(_make_picker(bot))
        breach = next(o for o in v2.select.options if o.value == "Breach")
        assert breach.emoji.id == 1234567890123456789 and breach.emoji.name == "poe2_breach"
    finally:
        mechanics.set_custom_icons({})

    owner = FakeInteraction()
    asyncio.run(view.apply(owner, ["Breach", "Delirium"]))
    assert db.farms_of(7) == ["Breach", "Delirium"]
    assert "🖐️ Breach, 🌫️ Delirium" in owner.response.sent[-1]

    asyncio.run(view.apply(owner, []))
    assert db.farms_of(7) == []
    assert "not farming anything" in owner.response.sent[-1]

    other = FakeInteraction()
    other.user = type("U", (), {"id": 99})()
    asyncio.run(view.apply(other, ["Breach"]))
    assert db.farms_of(99) == [] and "isn't your" in other.response.sent[-1]


def test_farms_command_public_and_private(tmp_path):
    db = Database(str(tmp_path / "g.db"))
    db.set_farms(7, ["Breach"])
    bot = CogBot(db)
    inter = FakeInteraction()
    inter.response = PublicResponse()
    asyncio.run(Farms.farms.callback(Farms(bot), inter, public=False))
    assert "**Breach** (1): 7" in inter.response.sent[-1] and inter.response.ephemeral[-1] is True
    inter = FakeInteraction()
    inter.response = PublicResponse()
    asyncio.run(Farms.farms.callback(Farms(bot), inter, public=True))
    assert inter.response.ephemeral[-1] is False


# --- error handler --------------------------------------------------------

def test_error_handler_replies_before_and_after_response():
    fresh = FakeInteraction()
    asyncio.run(on_app_command_error(fresh, RuntimeError("boom")))
    assert fresh.response.sent and "went wrong" in fresh.response.sent[0]

    deferred = FakeInteraction()
    deferred.response.done = True
    asyncio.run(on_app_command_error(deferred, RuntimeError("boom")))
    assert deferred.followup.calls and "went wrong" in deferred.followup.calls[0]
