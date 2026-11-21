"""Owns the shared wanted-uniques message(s) and keeps them current."""
from __future__ import annotations

import asyncio
import json
import logging

import discord

from poe2bot.db import Database
from poe2bot.wanted import aggregate, render_list

log = logging.getLogger(__name__)

CHANNEL_KEY = "list_channel_id"
MESSAGES_KEY = "list_message_ids"
NO_MENTIONS = discord.AllowedMentions.none()


class ListService:
    def __init__(self, bot: discord.Client, db: Database, guild_id: int) -> None:
        self.bot = bot
        self.db = db
        self.guild_id = guild_id
        self._lock = asyncio.Lock()

    def name_of(self, user_id: int) -> str:
        guild = self.bot.get_guild(self.guild_id)
        member = guild.get_member(user_id) if guild else None
        return member.display_name if member else "(left server)"

    def message_ids(self) -> list[int]:
        return json.loads(self.db.get_setting(MESSAGES_KEY) or "[]")

    async def _channel(self) -> discord.abc.Messageable | None:
        raw = self.db.get_setting(CHANNEL_KEY)
        if not raw:
            return None
        channel = self.bot.get_channel(int(raw))
        if channel is None:
            try:
                channel = await self.bot.fetch_channel(int(raw))
            except (discord.NotFound, discord.Forbidden):
                log.warning("List channel %s is gone or not visible; run /setup channel again.", raw)
                return None
        return channel

    async def clear_messages(self) -> None:
        """Delete the current list messages (used when moving the list to a new channel)."""
        async with self._lock:
            channel = await self._channel()
            if channel is not None:
                for mid in self.message_ids():
                    try:
                        await channel.get_partial_message(mid).delete()
                    except discord.HTTPException:
                        pass
            self.db.set_setting(MESSAGES_KEY, "[]")

    async def refresh(self) -> None:
        async with self._lock:
            try:
                await self._refresh()
            except discord.Forbidden:
                log.warning("Missing permission to post/edit the list (needs Send Messages + Read Message History).")
            except discord.HTTPException:
                log.exception("Discord error while refreshing the list")

    async def _refresh(self) -> None:
        channel = await self._channel()
        if channel is None:
            return
        chunks = render_list(aggregate(self.db.remaining_needs()), self.name_of, limit=1900)

        msgs: list[discord.Message] = []
        missing = False
        for mid in self.message_ids():
            try:
                msgs.append(await channel.fetch_message(mid))
            except discord.NotFound:
                missing = True
        if missing:
            # One of our messages was deleted: remove every survivor and repost so order stays right.
            for m in msgs:
                try:
                    await m.delete()
                except discord.HTTPException:
                    pass
            msgs = []

        new_ids: list[int] = []
        for i, chunk in enumerate(chunks):
            if i < len(msgs):
                if msgs[i].content != chunk:
                    await msgs[i].edit(content=chunk, allowed_mentions=NO_MENTIONS)
                new_ids.append(msgs[i].id)
            else:
                m = await channel.send(chunk, allowed_mentions=NO_MENTIONS)
                new_ids.append(m.id)
        self.db.set_setting(MESSAGES_KEY, json.dumps(new_ids))
        for m in msgs[len(chunks):]:
            try:
                await m.delete()
            except discord.HTTPException:
                pass
