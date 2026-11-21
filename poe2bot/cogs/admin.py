"""/setup channel, /filter, and reposting the list if someone deletes it."""
from __future__ import annotations

import io

import discord
from discord import app_commands
from discord.ext import commands

from poe2bot.catalog import CatalogError
from poe2bot.cogs.builds import is_admin
from poe2bot.cogs.wishlist import refresh_catalog
from poe2bot.icons import sync_icons
from poe2bot.lootfilter import build_filter
from poe2bot.list_service import CHANNEL_KEY
from poe2bot.wanted import aggregate


class Admin(commands.Cog):
    setup_group = app_commands.Group(
        name="setup",
        description="Bot setup (admins only)",
        default_permissions=discord.Permissions(manage_guild=True),
    )

    def __init__(self, bot) -> None:
        self.bot = bot

    @setup_group.command(name="channel", description="Choose the channel where the wanted list lives")
    @app_commands.describe(channel="Channel for the wanted-uniques list")
    async def channel(self, interaction: discord.Interaction, channel: discord.TextChannel) -> None:
        if not is_admin(interaction):
            await interaction.response.send_message("Only admins (Manage Server) can do that.", ephemeral=True)
            return
        await interaction.response.defer(ephemeral=True)
        await self.bot.list_service.clear_messages()
        self.bot.db.set_setting(CHANNEL_KEY, str(channel.id))
        await self.bot.list_service.refresh()
        await interaction.followup.send(f"The wanted list now lives in {channel.mention}.", ephemeral=True)

    @setup_group.command(name="refresh-uniques", description="Reload the list of PoE2 uniques from the wiki")
    async def refresh_uniques(self, interaction: discord.Interaction) -> None:
        if not is_admin(interaction):
            await interaction.response.send_message("Only admins (Manage Server) can do that.", ephemeral=True)
            return
        await interaction.response.defer(ephemeral=True, thinking=True)
        try:
            count = await refresh_catalog(self.bot, force=True)
        except CatalogError:
            await interaction.followup.send("Couldn't reach the PoE2 wiki — kept the existing list.", ephemeral=True)
            return
        await interaction.followup.send(f"Loaded {count} uniques.", ephemeral=True)

    @setup_group.command(name="icons", description="Upload the game icons for farming mechanics as server emojis")
    async def icons(self, interaction: discord.Interaction) -> None:
        if not is_admin(interaction):
            await interaction.response.send_message("Only admins (Manage Server) can do that.", ephemeral=True)
            return
        await interaction.response.defer(ephemeral=True, thinking=True)
        added, problems = await sync_icons(interaction.guild, self.bot.db)
        msg = f"Done — uploaded {added} new icon(s)." if not problems else "\n".join(problems)
        await interaction.followup.send(msg, ephemeral=True)

    @app_commands.command(name="filter", description="Download a loot-filter snippet for the wanted uniques")
    async def filter_(self, interaction: discord.Interaction) -> None:
        text = build_filter(aggregate(self.bot.db.remaining_needs()))
        file = discord.File(io.BytesIO(text.encode("utf-8")), filename="wanted-uniques.filter")
        await interaction.response.send_message(
            "Paste this at the **top** of your loot filter file.", file=file, ephemeral=True
        )

    @commands.Cog.listener()
    async def on_raw_message_delete(self, payload: discord.RawMessageDeleteEvent) -> None:
        if payload.message_id in self.bot.list_service.message_ids():
            await self.bot.list_service.refresh()


async def setup(bot) -> None:
    await bot.add_cog(Admin(bot))
