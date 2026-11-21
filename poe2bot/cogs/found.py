"""/found and /unfound"""
from __future__ import annotations

import discord
from discord import app_commands
from discord.ext import commands


class Found(commands.Cog):
    def __init__(self, bot) -> None:
        self.bot = bot

    def _my_needs(self, user_id: int) -> dict[str, tuple[str, int]]:
        """lower(name) -> (display name, remaining) for this player's still-needed uniques."""
        return {
            n.name.lower(): (n.name, n.remaining)
            for n in self.bot.db.remaining_needs()
            if n.owner_id == user_id
        }

    @app_commands.command(name="found", description="Mark a unique you were looking for as found")
    @app_commands.describe(unique="The unique you got")
    async def found(self, interaction: discord.Interaction, unique: str) -> None:
        uid = interaction.user.id
        needs = self._my_needs(uid)
        key = unique.strip().lower()
        if key not in needs:
            await interaction.response.send_message(f"**{unique.strip()}** isn't on your list.", ephemeral=True)
            return
        display, _ = needs[key]
        self.bot.db.mark_found(uid, display, source="manual")
        self.bot.db.touch_owner(uid)
        left = self._my_needs(uid).get(key, (display, 0))[1]
        if left:
            msg = f"Marked **{display}** found. Remaining: {left}"
        else:
            msg = f"Marked **{display}** found — off your list."
        await interaction.response.send_message(msg, ephemeral=True)
        await self.bot.list_service.refresh()

    @found.autocomplete("unique")
    async def found_autocomplete(self, interaction: discord.Interaction, current: str):
        names = sorted(d for d, _ in self._my_needs(interaction.user.id).values())
        return [app_commands.Choice(name=n[:100], value=n[:100]) for n in names if current.lower() in n.lower()][:25]

    @app_commands.command(name="unfound", description="Undo a /found (puts the unique back on your list)")
    @app_commands.describe(unique="The unique to put back")
    async def unfound(self, interaction: discord.Interaction, unique: str) -> None:
        uid = interaction.user.id
        counts = {k.lower(): (k, v) for k, v in self.bot.db.found_counts(uid).items()}
        key = unique.strip().lower()
        if key not in counts:
            await interaction.response.send_message(f"**{unique.strip()}** isn't marked found.", ephemeral=True)
            return
        display, _ = counts[key]
        left = self.bot.db.unmark_found(uid, display)
        self.bot.db.touch_owner(uid)
        await interaction.response.send_message(
            f"Put **{display}** back on your list (found count now {left}).", ephemeral=True
        )
        await self.bot.list_service.refresh()

    @unfound.autocomplete("unique")
    async def unfound_autocomplete(self, interaction: discord.Interaction, current: str):
        names = sorted(self.bot.db.found_counts(interaction.user.id))
        return [app_commands.Choice(name=n[:100], value=n[:100]) for n in names if current.lower() in n.lower()][:25]


async def setup(bot) -> None:
    await bot.add_cog(Found(bot))
