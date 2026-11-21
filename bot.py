"""Start the PoE2 wanted-uniques bot:  python bot.py"""
from __future__ import annotations

import logging

import aiohttp
import discord
from discord.ext import commands, tasks

from poe2bot.catalog import CatalogError
from poe2bot.cogs.wishlist import refresh_catalog
from poe2bot.config import Config, load_config
from poe2bot.db import Database
from poe2bot.errors import on_app_command_error
from poe2bot.icons import sync_icons
from poe2bot.list_service import ListService

EXTENSIONS = ("poe2bot.cogs.builds", "poe2bot.cogs.found", "poe2bot.cogs.wishlist", "poe2bot.cogs.admin",
              "poe2bot.cogs.housekeeping", "poe2bot.cogs.farms")
log = logging.getLogger("poe2bot")


class Poe2Bot(commands.Bot):
    def __init__(self, cfg: Config) -> None:
        intents = discord.Intents.default()
        intents.members = True  # needed to show players' display names
        super().__init__(command_prefix=commands.when_mentioned, intents=intents)
        self.cfg = cfg
        self.db = Database(cfg.db_path)
        self.list_service = ListService(self, self.db, cfg.guild_id)
        self.http_session: aiohttp.ClientSession | None = None

    async def setup_hook(self) -> None:
        self.http_session = aiohttp.ClientSession(headers={"User-Agent": "poe2-wanted-uniques-bot"})
        for ext in EXTENSIONS:
            await self.load_extension(ext)
        self.tree.on_error = on_app_command_error
        guild = discord.Object(id=self.cfg.guild_id)
        self.tree.copy_global_to(guild=guild)
        synced = await self.tree.sync(guild=guild)
        log.info("Synced %d commands to server %s", len(synced), self.cfg.guild_id)
        self.catalog_loop.start()

    @tasks.loop(hours=24)
    async def catalog_loop(self) -> None:
        """Daily check; only actually downloads when the catalog is over a week old (or empty)."""
        try:
            await refresh_catalog(self)
        except CatalogError as e:
            log.warning("Couldn't refresh the unique list from the wiki (%s); keeping the existing one.", e)
        except Exception:
            log.exception("Unexpected error refreshing the unique list; keeping the existing one.")

    @catalog_loop.before_loop
    async def _before_catalog_loop(self) -> None:
        await self.wait_until_ready()

    async def on_ready(self) -> None:
        log.info("Logged in as %s", self.user)
        guild = self.get_guild(self.cfg.guild_id)
        if guild is not None:
            try:
                added, problems = await sync_icons(guild, self.db)
                for p in problems:
                    log.warning("Mechanic icons: %s", p.replace("**", ""))
                if added:
                    log.info("Uploaded %d mechanic icons as server emojis", added)
            except Exception:
                log.exception("Couldn't set up mechanic icons; using plain emojis")
        await self.list_service.refresh()  # catch up after downtime

    async def close(self) -> None:
        if self.http_session:
            await self.http_session.close()
        await super().close()


def main() -> None:
    cfg = load_config()
    discord.utils.setup_logging(level=logging.INFO)
    Poe2Bot(cfg).run(cfg.token, log_handler=None)


if __name__ == "__main__":
    main()
