"""Turn what a player pasted (a link or a raw PoB code) into a PoB code."""
from __future__ import annotations

import asyncio
import re
from dataclasses import dataclass
from typing import Literal

import aiohttp

from poe2bot.pob import PobError

_UNSUPPORTED = "I can read pobb.in, poe.ninja and pastebin links, or a pasted PoB code."
_FETCH_FAILED = "Couldn't fetch that link — check it opens in your browser and try again."

_RULES = [
    (re.compile(r"^(?:https?://)?(?:www\.)?pobb\.in/(?:u/[\w-]+/)?([\w-]+)(?:/raw)?/?$", re.I),
     "https://pobb.in/{}/raw"),
    (re.compile(r"^(?:https?://)?(?:www\.)?pastebin\.com/(?:raw/)?(\w+)/?$", re.I),
     "https://pastebin.com/raw/{}"),
    # Raw endpoint not verified from here (site blocks scripted access); confirm in the live test.
    (re.compile(r"^(?:https?://)?(?:www\.)?poe\.ninja/poe2/pob/(?:raw/)?([\w-]+)/?$", re.I),
     "https://poe.ninja/poe2/pob/raw/{}"),
]


@dataclass(frozen=True)
class SourceRef:
    kind: Literal["code", "url"]
    value: str


def parse_source(text: str) -> SourceRef:
    s = text.strip().strip("<>").strip()
    looks_like_url = bool(re.match(r"^(https?://|www\.)", s, re.I)) or bool(
        re.match(r"^[\w.-]+\.[a-z]{2,}/", s, re.I)
    )
    if not looks_like_url:
        return SourceRef("code", text)
    s = re.split(r"[?#]", s, maxsplit=1)[0]
    for pattern, raw in _RULES:
        m = pattern.match(s)
        if m:
            return SourceRef("url", raw.format(m.group(1)))
    raise PobError(_UNSUPPORTED)


async def fetch_code(ref: SourceRef, session: aiohttp.ClientSession) -> str:
    if ref.kind == "code":
        return ref.value
    try:
        async with session.get(ref.value, timeout=aiohttp.ClientTimeout(total=10)) as resp:
            if resp.status != 200:
                raise PobError(_FETCH_FAILED)
            return await resp.text()
    except PobError:
        raise
    except (aiohttp.ClientError, asyncio.TimeoutError, UnicodeDecodeError):
        raise PobError(_FETCH_FAILED)
