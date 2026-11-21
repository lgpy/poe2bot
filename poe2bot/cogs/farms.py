"""/farming (set what you're farming) and /farms (what the whole server is farming)."""
from __future__ import annotations

import discord
from discord import app_commands
from discord.ext import commands

from poe2bot.farming import render_farms
from poe2bot.mechanics import MECHANICS, icon


class FarmPicker(discord.ui.View):
    """Dropdown with every mechanic; your current farms are pre-ticked."""

    def __init__(self, bot, owner_id: int, current: list[str]) -> None:
        super().__init__(timeout=15 * 60)
        self.bot, self.owner_id = bot, owner_id
        options = MECHANICS[:25]
        self.select = discord.ui.Select(
            placeholder="What are you farming right now?",
            min_values=0,
            max_values=len(options),
            options=[discord.SelectOption(label=m, value=m, default=m in current,
                                          emoji=discord.PartialEmoji.from_str(icon(m)) if icon(m) else None)
                     for m in options],
        )
        self.select.callback = self._on_select
        self.add_item(self.select)

    async def _on_select(self, interaction: discord.Interaction) -> None:
        await self.apply(interaction, list(self.select.values))

    async def apply(self, interaction: discord.Interaction, mechanics: list[str]) -> None:
        if interaction.user.id != self.owner_id:
            await interaction.response.send_message("That isn't your list — run /farming yourself.", ephemeral=True)
            return
        db = self.bot.db
        db.set_farms(self.owner_id, mechanics)
        db.touch_owner(self.owner_id)
        now = [f"{icon(m)} {m}".strip() for m in db.farms_of(self.owner_id)]
        msg = f"Saved — you're farming: {', '.join(now)}." if now else "Saved — you're not farming anything right now."
        await interaction.response.send_message(msg, ephemeral=True)


class Farms(commands.Cog):
    def __init__(self, bot) -> None:
        self.bot = bot

    @app_commands.command(name="farming", description="Set which mechanics you're farming right now")
    async def farming(self, interaction: discord.Interaction) -> None:
        uid = interaction.user.id
        current = self.bot.db.farms_of(uid)
        intro = "Tick what you're farming now, untick what you've stopped."
        if current:
            intro += f" (Currently: {', '.join(current)}.)"
        await interaction.response.send_message(intro, view=FarmPicker(self.bot, uid, current), ephemeral=True)

    @app_commands.command(name="farms", description="See what everyone on the server is farming")
    @app_commands.describe(public="Post it in the channel for everyone")
    async def farms(self, interaction: discord.Interaction, public: bool = False) -> None:
        chunks = render_farms(self.bot.db.all_farms(), self.bot.list_service.name_of)
        none = discord.AllowedMentions.none()
        await interaction.response.send_message(chunks[0], ephemeral=not public, allowed_mentions=none)
        for extra in chunks[1:]:
            await interaction.followup.send(extra, ephemeral=not public, allowed_mentions=none)


async def setup(bot) -> None:
    await bot.add_cog(Farms(bot))
