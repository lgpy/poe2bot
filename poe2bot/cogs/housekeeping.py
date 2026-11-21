"""Keep the list honest: drop builds from people who left, and builds nobody has touched in weeks.

A build untouched for STALE_DAYS gets its owner a DM with a "Keep my builds" button. No answer
within GRACE_DAYS (or DMs closed) and it's removed. Any activity by the player (/found, /want, …)
resets the clock.
"""
from __future__ import annotations

import logging
from collections import defaultdict

import discord
from discord.ext import commands, tasks

log = logging.getLogger(__name__)
STALE_DAYS = 21
GRACE_DAYS = 3
KEEP_ID = "poe2bot:keep-builds"


class KeepView(discord.ui.View):
    """Persistent button (survives restarts) in the reminder DM."""

    def __init__(self, bot) -> None:
        super().__init__(timeout=None)
        self.bot = bot

    @discord.ui.button(label="Keep my builds", style=discord.ButtonStyle.success, custom_id=KEEP_ID)
    async def keep_button(self, interaction: discord.Interaction, button: discord.ui.Button) -> None:
        await self.keep(interaction)

    async def keep(self, interaction: discord.Interaction) -> None:
        if self.bot.db.touch_owner(interaction.user.id):
            msg = "Done — your builds stay on the list. 👍"
        else:
            msg = "Those builds were already removed from the list — re-add them with /build add."
        await interaction.response.send_message(msg, ephemeral=True)


async def run_housekeeping(bot) -> dict:
    db = bot.db
    result = {"left": 0, "expired": 0, "warned": 0}

    guild = bot.get_guild(bot.list_service.guild_id)
    if guild is not None and getattr(guild, "chunked", False):  # only trust the member list once it's complete
        for owner in db.owners():
            if guild.get_member(owner) is None:
                db.remove_owner_builds(owner)
                result["left"] += 1

    for b in db.expired_builds(GRACE_DAYS):
        db.remove_build(b.id)
        result["expired"] += 1

    by_owner: dict[int, list] = defaultdict(list)
    for b in db.stale_builds(STALE_DAYS):
        by_owner[b.owner_id].append(b)
    for owner, builds in by_owner.items():
        names = ", ".join(f"**{b.name}**" for b in builds)
        text = (f"Hi! Your build(s) {names} on the PoE2 wanted-uniques list haven't been touched in "
                f"{STALE_DAYS} days. Still playing? Click below to keep them — otherwise they'll be "
                f"removed from the list in {GRACE_DAYS} days.")
        try:
            user = await bot.fetch_user(owner)
            await user.send(text, view=KeepView(bot))
        except discord.HTTPException:
            log.info("Couldn't DM %s about stale builds; they'll expire after the grace period.", owner)
        db.mark_warned([b.id for b in builds])
        result["warned"] += 1

    if result["left"] or result["expired"]:
        await bot.list_service.refresh()
    return result


class Housekeeping(commands.Cog):
    def __init__(self, bot) -> None:
        self.bot = bot

    async def cog_load(self) -> None:
        self.bot.add_view(KeepView(self.bot))  # handle button clicks from older DMs after restarts
        self.loop.start()

    async def cog_unload(self) -> None:
        self.loop.cancel()

    @tasks.loop(hours=6)
    async def loop(self) -> None:
        try:
            result = await run_housekeeping(self.bot)
            if any(result.values()):
                log.info("Housekeeping: %s", result)
        except Exception:
            log.exception("Housekeeping failed")

    @loop.before_loop
    async def _before(self) -> None:
        await self.bot.wait_until_ready()


async def setup(bot) -> None:
    await bot.add_cog(Housekeeping(bot))
