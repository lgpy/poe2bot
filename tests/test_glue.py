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

    async def send(self, content=None, **kw):
        self.calls.append(content)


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


def test_add_needs_link_or_file(tmp_path):
    bot = CogBot(Database(str(tmp_path / "c.db")))
    inter = run_add(bot)
    assert "link" in (inter.followup.calls + inter.response.sent)[-1].lower()


def test_add_rejects_huge_attachment(tmp_path):
    db = Database(str(tmp_path / "d.db"))
    inter = run_add(CogBot(db), file=FakeAttachment(b"x", size=5_000_000))
    assert "too large" in inter.followup.calls[-1].lower()
    assert db.list_builds() == []


# --- error handler --------------------------------------------------------

def test_error_handler_replies_before_and_after_response():
    fresh = FakeInteraction()
    asyncio.run(on_app_command_error(fresh, RuntimeError("boom")))
    assert fresh.response.sent and "went wrong" in fresh.response.sent[0]

    deferred = FakeInteraction()
    deferred.response.done = True
    asyncio.run(on_app_command_error(deferred, RuntimeError("boom")))
    assert deferred.followup.calls and "went wrong" in deferred.followup.calls[0]
