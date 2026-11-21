import asyncio
from datetime import datetime, timedelta, timezone

import discord

from poe2bot.cogs.housekeeping import KeepView, run_housekeeping
from poe2bot.db import Database
from poe2bot.pob import UniqueNeed

HH = UniqueNeed("Headhunter", "Heavy Belt", "Belt", 1)


class _Resp:
    status = 403
    reason = "Forbidden"


class FakeDMUser:
    def __init__(self, uid, closed=False):
        self.id, self.closed, self.sent = uid, closed, []

    async def send(self, content=None, view=None, **kw):
        if self.closed:
            raise discord.Forbidden(_Resp(), "Cannot send messages to this user")
        self.sent.append((content, view))


class FakeGuild:
    chunked = True

    def __init__(self, member_ids):
        self.member_ids = set(member_ids)

    def get_member(self, uid):
        return object() if uid in self.member_ids else None


class FakeList:
    guild_id = 1

    def __init__(self):
        self.refreshes = 0

    async def refresh(self):
        self.refreshes += 1


class FakeBot:
    def __init__(self, db, members, closed=()):
        self.db = db
        self.list_service = FakeList()
        self.guild = FakeGuild(members)
        self.users = {m: FakeDMUser(m, m in closed) for m in members}

    def get_guild(self, gid):
        return self.guild

    async def fetch_user(self, uid):
        return self.users[uid]


def age(db, build_id, days, column="last_active"):
    t = (datetime.now(timezone.utc) - timedelta(days=days)).isoformat(timespec="seconds")
    db._conn.execute(f"UPDATE builds SET {column} = ? WHERE id = ?", (t, build_id))
    db._conn.commit()


def test_leavers_removed_stale_warned_expired_removed(tmp_path):
    db = Database(str(tmp_path / "h.db"))
    db.upsert_build(1, "leaver build", "s", [HH])          # owner 1 left the server
    stale = db.upsert_build(2, "Old Build", "s", [HH])     # owner 2: stale -> DM
    age(db, stale, 25)
    expired = db.upsert_build(3, "Ignored", "s", [HH])     # owner 3: warned 4 days ago -> removed
    age(db, expired, 30)
    db.mark_warned([expired])
    age(db, expired, 4, "warned_at")
    db.upsert_build(4, "Active", "s", [HH])                # owner 4: fine

    bot = FakeBot(db, members=[2, 3, 4])
    result = asyncio.run(run_housekeeping(bot))

    assert result == {"left": 1, "expired": 1, "warned": 1}
    assert db.owners() == {2, 4}
    content, view = bot.users[2].sent[-1]
    assert "Old Build" in content and isinstance(view, KeepView)
    assert bot.list_service.refreshes == 1
    # running again doesn't DM twice
    asyncio.run(run_housekeeping(bot))
    assert len(bot.users[2].sent) == 1


def test_closed_dms_still_get_grace_period(tmp_path):
    db = Database(str(tmp_path / "c.db"))
    b = db.upsert_build(2, "Old", "s", [HH])
    age(db, b, 25)
    bot = FakeBot(db, members=[2], closed=[2])
    assert asyncio.run(run_housekeeping(bot))["warned"] == 1
    assert db.owners() == {2}  # not removed yet


def test_unchunked_guild_does_not_remove_leavers(tmp_path):
    db = Database(str(tmp_path / "u.db"))
    db.upsert_build(1, "a", "s", [HH])
    bot = FakeBot(db, members=[])
    bot.guild.chunked = False
    assert asyncio.run(run_housekeeping(bot))["left"] == 0
    assert db.owners() == {1}


def test_keep_after_removal_is_honest(tmp_path):
    db = Database(str(tmp_path / "g.db"))

    class Inter:
        user = type("U", (), {"id": 2})()

        class response:
            sent = []

            @classmethod
            async def send_message(cls, content=None, **kw):
                cls.sent.append(content)

    bot = type("B", (), {"db": db})()
    asyncio.run(KeepView(bot).keep(Inter()))
    assert "already removed" in Inter.response.sent[-1]


def test_keep_button_resets(tmp_path):
    db = Database(str(tmp_path / "k.db"))
    b = db.upsert_build(2, "Old", "s", [HH])
    age(db, b, 25)
    db.mark_warned([b])

    class Inter:
        user = type("U", (), {"id": 2})()

        class response:
            sent = []

            @classmethod
            async def send_message(cls, content=None, **kw):
                cls.sent.append(content)

    bot = type("B", (), {"db": db})()

    async def go():
        await KeepView(bot).keep(Inter())

    asyncio.run(go())
    assert db.stale_builds(21) == [] and db.expired_builds(0) == []
    assert "stay on the list" in Inter.response.sent[-1]
