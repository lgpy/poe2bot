"""/want, /unwant and /unique — add uniques by name and look them up."""
from __future__ import annotations

import asyncio
import io
import logging

import aiohttp
import discord
from discord import app_commands
from discord.ext import commands

from poe2bot.catalog import CatalogError, fetch_catalog

log = logging.getLogger(__name__)
NOT_LOADED = "The unique list hasn't loaded yet — an admin can run /setup refresh-uniques."
CATALOG_MAX_AGE_DAYS = 7
MIN_CATALOG_SIZE = 200  # PoE2 has ~480 uniques; far fewer means the wiki answered with partial data


_IMAGE_CACHE: dict[str, bytes] = {}
_MAX_IMAGE_BYTES = 2_000_000


async def fetch_image(session, url: str) -> bytes | None:
    """Download a unique's picture (cached in memory). Returns None on any failure."""
    if url in _IMAGE_CACHE:
        return _IMAGE_CACHE[url]
    if session is None:
        return None
    try:
        async with session.get(url, timeout=aiohttp.ClientTimeout(total=8)) as resp:
            if resp.status != 200 or not resp.headers.get("Content-Type", "").startswith("image/"):
                return None
            buf = bytearray()
            async for chunk in resp.content.iter_chunked(64 * 1024):
                buf += chunk
                if len(buf) > _MAX_IMAGE_BYTES:
                    return None
            data = bytes(buf)
    except (aiohttp.ClientError, asyncio.TimeoutError):
        return None
    if not data or len(data) > _MAX_IMAGE_BYTES:
        return None
    _IMAGE_CACHE[url] = data
    return data


def unknown(name: str) -> str:
    return f"I don't know a unique called **{name.strip()}**. Pick one from the suggestions."


async def refresh_catalog(bot, force: bool = False) -> int | None:
    """Reload the catalog from the wiki when stale (or forced). Returns the count, or None if skipped.
    Raises CatalogError on failure; the existing catalog is kept."""
    age = bot.db.catalog_age_days()
    if not force and age is not None and age < CATALOG_MAX_AGE_DAYS:
        return None
    entries = await fetch_catalog(bot.http_session)
    existing = bot.db.catalog_count()
    if len(entries) < MIN_CATALOG_SIZE or len(entries) < existing // 2:
        raise CatalogError(f"wiki returned only {len(entries)} uniques (had {existing}); looks incomplete")
    bot.db.replace_catalog(entries)
    log.info("Loaded %d uniques from the PoE2 wiki", len(entries))
    await bot.list_service.refresh()  # show bases that were just filled in
    return len(entries)


class Wishlist(commands.Cog):
    def __init__(self, bot) -> None:
        self.bot = bot

    def _loaded(self) -> bool:
        return self.bot.db.catalog_age_days() is not None

    async def _catalog_choices(self, current: str):
        return [app_commands.Choice(name=n[:100], value=n[:100]) for n in self.bot.db.catalog_search(current)]

    @app_commands.command(name="want", description="Add a unique to your wishlist by name")
    @app_commands.describe(unique="Start typing a unique's name",
                           core="Does your build need it to work? (puts it in the 🔥 section)")
    async def want(self, interaction: discord.Interaction, unique: str, core: bool = False) -> None:
        if not self._loaded():
            await interaction.response.send_message(NOT_LOADED, ephemeral=True)
            return
        entry = self.bot.db.catalog_get(unique)
        if entry is None:
            await interaction.response.send_message(unknown(unique), ephemeral=True)
            return
        db, uid = self.bot.db, interaction.user.id
        count = db.wishlist_add(uid, entry, core=core)
        db.touch_owner(uid)
        showing = next((r for o, r in db.wanters(entry.name) if o == uid), 0)
        if showing == 0:
            msg = (f"Added **{entry.name}** to your wishlist, but you've already marked it found, "
                   "so it isn't on the list. Use /unfound if you need another.")
        else:
            msg = f"Added **{entry.name}** to your wishlist — the list shows you wanting {showing}."
            if db.other_builds_want(uid, entry.name) >= count:
                msg += " One of your builds already wants it, so the list counts the bigger number, not both."
            if core:
                msg += " Marked as **build-enabling** 🔥."
        await interaction.response.send_message(msg, ephemeral=True)
        await self.bot.list_service.refresh()

    @want.autocomplete("unique")
    async def want_autocomplete(self, interaction: discord.Interaction, current: str):
        return await self._catalog_choices(current)

    @app_commands.command(name="unwant", description="Remove a unique from your wishlist")
    @app_commands.describe(unique="A unique on your wishlist")
    async def unwant(self, interaction: discord.Interaction, unique: str) -> None:
        uid = interaction.user.id
        match = next((n for n in self.bot.db.wishlist_items(uid) if n.lower() == unique.strip().lower()), None)
        if match is None:
            await interaction.response.send_message(f"**{unique.strip()}** isn't on your wishlist.", ephemeral=True)
            return
        left = self.bot.db.wishlist_remove(uid, match)
        self.bot.db.touch_owner(uid)
        msg = f"Removed one **{match}** from your wishlist" + (f" (still want {left})." if left else ".")
        await interaction.response.send_message(msg, ephemeral=True)
        await self.bot.list_service.refresh()

    @unwant.autocomplete("unique")
    async def unwant_autocomplete(self, interaction: discord.Interaction, current: str):
        names = self.bot.db.wishlist_items(interaction.user.id)
        return [app_commands.Choice(name=n[:100], value=n[:100]) for n in names if current.lower() in n.lower()][:25]

    @app_commands.command(name="priority", description="Switch one of your uniques between build-enabling and nice to have")
    @app_commands.describe(unique="A unique on your list")
    async def priority(self, interaction: discord.Interaction, unique: str) -> None:
        state = self.bot.db.toggle_core(interaction.user.id, unique)
        self.bot.db.touch_owner(interaction.user.id)
        if state is None:
            await interaction.response.send_message(f"**{unique.strip()}** isn't on your list.", ephemeral=True)
            return
        tier = "**build-enabling** 🔥" if state else "**nice to have**"
        await interaction.response.send_message(f"**{unique.strip()}** is now {tier}.", ephemeral=True)
        await self.bot.list_service.refresh()

    @priority.autocomplete("unique")
    async def priority_autocomplete(self, interaction: discord.Interaction, current: str):
        mine = sorted({(n.name, n.core) for n in self.bot.db.remaining_needs() if n.owner_id == interaction.user.id})
        return [app_commands.Choice(name=f"{n} — {'🔥 build-enabling' if c else 'nice to have'}"[:100], value=n[:100])
                for n, c in mine if current.lower() in n.lower()][:25]

    @app_commands.command(name="unique", description="Look up a unique: picture, base type and who wants it")
    @app_commands.describe(name="Start typing a unique's name")
    async def unique(self, interaction: discord.Interaction, name: str) -> None:
        if not self._loaded():
            await interaction.response.send_message(NOT_LOADED, ephemeral=True)
            return
        entry = self.bot.db.catalog_get(name)
        if entry is None:
            await interaction.response.send_message(unknown(name), ephemeral=True)
            return
        await interaction.response.defer(ephemeral=True, thinking=True)
        name_of = self.bot.list_service.name_of
        wanters = self.bot.db.wanters(entry.name)
        wanted = ", ".join(name_of(o) + (f" ×{r}" if r > 1 else "") for o, r in wanters)
        embed = discord.Embed(title=entry.name, url=entry.wiki_url, colour=discord.Colour.from_rgb(175, 96, 37))
        embed.add_field(name="Base", value=entry.base or "—", inline=True)
        embed.add_field(name="Class", value=entry.item_class or "—", inline=True)
        embed.add_field(name="Wanted by", value=wanted or "Nobody's looking for this right now.", inline=False)
        embed.set_footer(text="Data & images: poe2wiki.net")
        # Discord's image proxy can't fetch from the wiki (bot protection), so the bot attaches the picture itself.
        file = None
        data = await fetch_image(self.bot.http_session, entry.image_url) if entry.image_url else None
        if data:
            file = discord.File(io.BytesIO(data), filename="unique.png")
            embed.set_thumbnail(url="attachment://unique.png")
        if file is not None:
            await interaction.followup.send(embed=embed, file=file, ephemeral=True)
        else:
            await interaction.followup.send(embed=embed, ephemeral=True)

    @unique.autocomplete("name")
    async def unique_autocomplete(self, interaction: discord.Interaction, current: str):
        return await self._catalog_choices(current)


async def setup(bot) -> None:
    await bot.add_cog(Wishlist(bot))
