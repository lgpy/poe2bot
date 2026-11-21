"""Catch-all for slash-command errors so players never see a command hang."""
from __future__ import annotations

import logging

import discord

log = logging.getLogger(__name__)
SORRY = "Something went wrong running that command — please try again. (The error was logged for the admin.)"


async def on_app_command_error(interaction: discord.Interaction, error: Exception) -> None:
    log.error("Command failed", exc_info=error)
    try:
        if interaction.response.is_done():
            await interaction.followup.send(SORRY, ephemeral=True)
        else:
            await interaction.response.send_message(SORRY, ephemeral=True)
    except discord.HTTPException:
        pass
