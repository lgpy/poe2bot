"""Loads the real cogs into the bot (no Discord connection) and checks the command tree."""
import asyncio

from bot import EXTENSIONS, Poe2Bot
from poe2bot.cogs.builds import fit
from poe2bot.config import Config


def test_commands_register(tmp_path):
    async def run():
        bot = Poe2Bot(Config(token="x", guild_id=1, db_path=str(tmp_path / "w.db")))
        for ext in EXTENSIONS:
            await bot.load_extension(ext)
        names = {c.qualified_name for c in bot.tree.walk_commands()}
        await bot.close()
        return names

    names = asyncio.run(run())
    for want in ("build add", "build remove", "build list", "found", "unfound", "filter", "setup channel",
                 "want", "unwant", "unique", "setup refresh-uniques", "priority", "builds", "farming add", "farming stop", "farms"):
        assert want in names


def test_fit_truncates():
    lines = [f"line {i:04d} " + "x" * 40 for i in range(200)]
    out = fit(lines, limit=1900)
    assert len(out) <= 1900 + 30
    assert out.splitlines()[-1].startswith("…and ")
    assert fit(["a", "b"]) == "a\nb"
