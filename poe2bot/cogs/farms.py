"""/farming add|stop (what you're farming) and /farms (what the whole server is farming)."""
from __future__ import annotations

import discord
from discord import app_commands
from discord.ext import commands

from poe2bot.farming import render_farms
from poe2bot.mechanics import MECHANICS


def _now_farming(farms: list[str]) -> str:
    return f"Now you're farming: {', '.join(farms)}." if farms else "You're not farming anything right now."


class Farms(commands.Cog):
    farming = app_commands.Group(name="farming", description="Say which mechanics you're farming")

    def __init__(self, bot) -> None:
        self.bot = bot

    @farming.command(name="add", description="Start farming a mechanic")
    @app_commands.describe(mechanic="Pick a mechanic")
    @app_commands.choices(mechanic=[app_commands.Choice(name=m, value=m) for m in MECHANICS[:25]])
    async def add(self, interaction: discord.Interaction, mechanic: str) -> None:
        db, uid = self.bot.db, interaction.user.id
        match = next((m for m in MECHANICS if m.lower() == mechanic.strip().lower()), None)
        if match is None:
            await interaction.response.send_message(
                f"I don't know **{mechanic.strip()}**. Pick one from the list.", ephemeral=True)
            return
        current = db.farms_of(uid)
        if match in current:
            await interaction.response.send_message(
                f"You're already farming **{match}**. {_now_farming(current)}", ephemeral=True)
            return
        db.set_farms(uid, current + [match])
        db.touch_owner(uid)
        await interaction.response.send_message(_now_farming(db.farms_of(uid)), ephemeral=True)

    @farming.command(name="stop", description="Stop farming a mechanic")
    @app_commands.describe(mechanic="One of the mechanics you're farming")
    async def stop(self, interaction: discord.Interaction, mechanic: str) -> None:
        db, uid = self.bot.db, interaction.user.id
        current = db.farms_of(uid)
        match = next((m for m in current if m.lower() == mechanic.strip().lower()), None)
        if match is None:
            await interaction.response.send_message(
                f"You weren't farming **{mechanic.strip()}**. {_now_farming(current)}", ephemeral=True)
            return
        db.set_farms(uid, [m for m in current if m != match])
        db.touch_owner(uid)
        await interaction.response.send_message(_now_farming(db.farms_of(uid)), ephemeral=True)

    @stop.autocomplete("mechanic")
    async def stop_autocomplete(self, interaction: discord.Interaction, current: str):
        mine = self.bot.db.farms_of(interaction.user.id)
        return [app_commands.Choice(name=m, value=m) for m in mine if current.lower() in m.lower()][:25]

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
