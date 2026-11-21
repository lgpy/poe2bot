"""/build add | remove | list"""
from __future__ import annotations

import discord
from discord import app_commands
from discord.ext import commands

from poe2bot.classes import CLASSES
from poe2bot.db import WISHLIST
from poe2bot.roster import render_roster
from poe2bot.game_build import looks_like_build_file, parse_build_file
from poe2bot.pob import PobError, UniqueNeed, parse_pob
from poe2bot.sources import fetch_code, parse_source


MAX_ATTACHMENT_BYTES = 1_000_000


def fit(lines: list[str], limit: int = 1900) -> str:
    """Join lines, cutting off with '…and N more' so a reply never exceeds Discord's limit."""
    out: list[str] = []
    size = 0
    for i, ln in enumerate(lines):
        if size + len(ln) + 1 > limit:
            out.append(f"…and {len(lines) - i} more")
            break
        out.append(ln)
        size += len(ln) + 1
    return "\n".join(out)


def is_admin(interaction: discord.Interaction) -> bool:
    perms = getattr(interaction.user, "guild_permissions", None)
    return bool(perms and perms.manage_guild)


def unique_line(u: UniqueNeed, found: dict[str, int]) -> str:
    qty = f" ×{u.count}" if u.count > 1 else ""
    done = " — already found ✅" if found.get(u.name.lower(), 0) >= u.count else ""
    return f"• {u.name}{_base(u)}{qty}{done}"


def _base(u: UniqueNeed) -> str:
    return f" ({u.base})" if u.base else ""


class CorePicker(discord.ui.View):
    """Dropdown shown after /build add: tick the uniques the build needs to work."""

    def __init__(self, bot, build_id: int, owner_id: int, names: list[str], preselected: set[str]) -> None:
        super().__init__(timeout=15 * 60)
        self.bot, self.build_id, self.owner_id = bot, build_id, owner_id
        self.left_out = max(len(names) - 25, 0)
        names = names[:25]  # Discord's limit for one dropdown
        self.offered = names
        self.select = discord.ui.Select(
            placeholder="Build-enabling uniques (optional)",
            min_values=0,
            max_values=len(names),
            options=[discord.SelectOption(label=n[:100], value=n[:100], default=n.lower() in preselected)
                     for n in names],
        )
        self.select.callback = self._on_select
        self.add_item(self.select)

    async def _on_select(self, interaction: discord.Interaction) -> None:
        await self.apply(interaction, list(self.select.values))

    async def apply(self, interaction: discord.Interaction, names: list[str]) -> None:
        if interaction.user.id != self.owner_id:
            await interaction.response.send_message("That isn't your build.", ephemeral=True)
            return
        db = self.bot.db
        if db.get_build(self.build_id) is None:
            await interaction.response.send_message(
                "This build was replaced or removed since — use the dropdown on your newest /build add reply.",
                ephemeral=True,
            )
            return
        db.set_core(self.build_id, names, offered=self.offered)
        db.touch_owner(self.owner_id)
        core = len(db.build_core(self.build_id))
        total = len(db.build_uniques(self.build_id))
        msg = f"Saved — {core} build-enabling, {total - core} nice to have. Change one later with /priority."
        if self.left_out:
            msg += f" ({self.left_out} more uniques didn't fit in the dropdown — use /priority for those.)"
        await interaction.response.send_message(msg, ephemeral=True)
        await self.bot.list_service.refresh()


class Builds(commands.Cog):
    build = app_commands.Group(name="build", description="Register the builds you're playing")

    def __init__(self, bot) -> None:
        self.bot = bot

    def _found_lower(self, user_id: int) -> dict[str, int]:
        return {k.lower(): v for k, v in self.bot.db.found_counts(user_id).items()}

    @build.command(name="add", description="Add a build from a Path of Building link, code, or .txt file")
    @app_commands.describe(
        link_or_code="pobb.in / poe.ninja / pastebin link, or a pasted PoB code",
        file="For big builds: a .txt file containing the PoB code",
        name="Optional name; reusing one of your build names replaces that build",
    )
    async def add(
        self,
        interaction: discord.Interaction,
        link_or_code: str | None = None,
        file: discord.Attachment | None = None,
        name: str | None = None,
    ) -> None:
        await interaction.response.defer(ephemeral=True, thinking=True)
        try:
            if file is not None:
                if file.size > MAX_ATTACHMENT_BYTES:
                    raise PobError("That file is too large to be a PoB code.")
                code = (await file.read()).decode("utf-8", errors="replace")
                source = f"(file: {file.filename})"
                if looks_like_build_file(code):
                    parsed = parse_build_file(code)
                    code = None
            elif link_or_code and link_or_code.strip():
                ref = parse_source(link_or_code)
                code = await fetch_code(ref, self.bot.http_session)
                source = link_or_code.strip()
            else:
                raise PobError(
                    "Give me a pobb.in / poe.ninja / pastebin link, a PoB code, or attach the code as a .txt file."
                )
            if code is not None:
                parsed = parse_pob(code)
        except PobError as e:
            await interaction.followup.send(str(e), ephemeral=True)
            return

        db = self.bot.db
        uid = interaction.user.id
        build_name = (name or parsed.default_name).strip()[:100] or "Unnamed build"
        if build_name.lower() == WISHLIST.lower():
            build_name = f"{build_name} (build)"  # the Wishlist name is reserved for /want
        replaced = db.build_exists(uid, build_name)
        build_id = db.upsert_build(uid, build_name, source, parsed.uniques,
                                   class_name=parsed.class_name, ascendancy=parsed.ascendancy)

        if not parsed.uniques:
            msg = f"Saved **{build_name}**, but it has no uniques — nothing added to the list."
            if replaced:
                msg += " (replaced your previous build with this name)"
            await interaction.followup.send(msg, ephemeral=True)
            await self.bot.list_service.refresh()
            return
        found = self._found_lower(uid)
        header = f"Added **{build_name}** — {len(parsed.uniques)} uniques:"
        if replaced:
            header += " (replaced your previous build with this name)"
        lines = [header] + [unique_line(u, found) for u in parsed.uniques]
        lines.append("\nWhich of these does your build **need to work**? Pick them below (optional) — "
                     "they go in the 🔥 section of the list; the rest are nice to have.")
        picker = CorePicker(self.bot, build_id, uid, [u.name for u in parsed.uniques], db.build_core(build_id))
        await interaction.followup.send(fit(lines), view=picker, ephemeral=True)
        await self.bot.list_service.refresh()

    @app_commands.command(name="builds", description="See what everyone is playing, grouped by class")
    @app_commands.describe(class_name="Only show one class", public="Post it in the channel for everyone")
    @app_commands.rename(class_name="class")
    @app_commands.choices(class_name=[app_commands.Choice(name=c, value=c) for c in CLASSES])
    async def builds(self, interaction: discord.Interaction, class_name: str | None = None,
                     public: bool = False) -> None:
        chunks = render_roster(self.bot.db.roster(), self.bot.list_service.name_of, class_filter=class_name)
        await interaction.response.send_message(chunks[0], ephemeral=not public,
                                                allowed_mentions=discord.AllowedMentions.none())
        for extra in chunks[1:]:
            await interaction.followup.send(extra, ephemeral=not public,
                                            allowed_mentions=discord.AllowedMentions.none())

    @build.command(name="remove", description="Remove one of your builds")
    @app_commands.describe(build="The build to remove")
    async def remove(self, interaction: discord.Interaction, build: str) -> None:
        db = self.bot.db
        row = db.get_build(int(build)) if build.isdigit() else None
        if row is None:
            await interaction.response.send_message("I couldn't find that build.", ephemeral=True)
            return
        if row.owner_id != interaction.user.id and not is_admin(interaction):
            await interaction.response.send_message("That's not your build.", ephemeral=True)
            return
        db.remove_build(row.id)
        await interaction.response.send_message(f"Removed **{row.name}**.", ephemeral=True)
        await self.bot.list_service.refresh()

    @remove.autocomplete("build")
    async def remove_autocomplete(self, interaction: discord.Interaction, current: str):
        db = self.bot.db
        admin = is_admin(interaction)
        rows = db.list_builds(None if admin else interaction.user.id)
        names = self.bot.list_service.name_of
        choices = []
        for r in rows:
            label = r.name if not admin else f"{r.name} — {names(r.owner_id)}"
            if current.lower() in label.lower():
                choices.append(app_commands.Choice(name=label[:100], value=str(r.id)))
        return choices[:25]

    @build.command(name="list", description="Show a player's builds and the uniques they still need")
    @app_commands.describe(player="Whose builds (defaults to you)")
    async def list_(self, interaction: discord.Interaction, player: discord.Member | None = None) -> None:
        target = player or interaction.user
        db = self.bot.db
        rows = db.list_builds(target.id)
        if not rows:
            who = "You have" if target.id == interaction.user.id else f"{target.display_name} has"
            await interaction.response.send_message(f"{who} no builds registered.", ephemeral=True)
            return
        found = self._found_lower(target.id)
        lines: list[str] = []
        for r in rows:
            lines.append(f"**{r.name}**")
            uniques = db.build_uniques(r.id)
            if not uniques:
                lines.append("• (no uniques)")
            for u in uniques:
                qty = f" ×{u.count}" if u.count > 1 else ""
                tick = " ✅" if found.get(u.name.lower(), 0) >= u.count else ""
                lines.append(f"• {u.name}{_base(u)}{qty}{tick}")
        await interaction.response.send_message(fit(lines), ephemeral=True)


async def setup(bot) -> None:
    await bot.add_cog(Builds(bot))
