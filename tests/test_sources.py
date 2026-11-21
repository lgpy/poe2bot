import asyncio

import pytest

from poe2bot.pob import PobError
from poe2bot.sources import SourceRef, fetch_code, parse_source


def test_pobb_link():
    want = SourceRef("url", "https://pobb.in/AbC123xyz/raw")
    assert parse_source("https://pobb.in/AbC123xyz") == want
    assert parse_source("pobb.in/AbC123xyz") == want
    assert parse_source("https://pobb.in/AbC123xyz/") == want
    assert parse_source("https://pobb.in/AbC123xyz/raw") == want


def test_pastebin_both_forms():
    want = SourceRef("url", "https://pastebin.com/raw/Qw3rTy12")
    assert parse_source("https://pastebin.com/Qw3rTy12") == want
    assert parse_source("pastebin.com/raw/Qw3rTy12") == want


def test_poe_ninja_link():
    assert parse_source("https://poe.ninja/poe2/pob/1a2b3c") == SourceRef("url", "https://poe.ninja/poe2/pob/raw/1a2b3c")


def test_raw_code_passthrough():
    assert parse_source("  eNrtfQlz2zq  ") == SourceRef("code", "  eNrtfQlz2zq  ")


def test_unknown_site_raises():
    with pytest.raises(PobError, match="pobb.in, poe.ninja and pastebin"):
        parse_source("https://example.com/build/123")


def test_link_in_angle_brackets():
    assert parse_source("<https://pobb.in/AbC123xyz>") == SourceRef("url", "https://pobb.in/AbC123xyz/raw")


class _Resp:
    def __init__(self, status, body=""):
        self.status = status
        self._body = body

    async def text(self):
        return self._body

    async def __aenter__(self):
        return self

    async def __aexit__(self, *a):
        return False


class _Session:
    def __init__(self, resp=None, exc=None):
        self.resp, self.exc = resp, exc

    def get(self, url, **kw):
        if self.exc:
            raise self.exc
        return self.resp


def test_fetch_ok_and_code_passthrough():
    ref = SourceRef("url", "https://pobb.in/x/raw")
    assert asyncio.run(fetch_code(ref, _Session(_Resp(200, "CODE")))) == "CODE"
    assert asyncio.run(fetch_code(SourceRef("code", "abc"), _Session())) == "abc"


class _BinaryResp(_Resp):
    async def text(self):
        raise UnicodeDecodeError("utf-8", b"\xff", 0, 1, "bad")


def test_fetch_binary_body_raises_poberror():
    ref = SourceRef("url", "https://pobb.in/x/raw")
    with pytest.raises(PobError, match="Couldn't fetch that link"):
        asyncio.run(fetch_code(ref, _Session(_BinaryResp(200))))


def test_link_with_query_or_fragment():
    assert parse_source("https://pobb.in/AbC123xyz?ref=reddit#top") == SourceRef("url", "https://pobb.in/AbC123xyz/raw")


def test_fetch_http_error_raises_poberror():
    ref = SourceRef("url", "https://pobb.in/x/raw")
    with pytest.raises(PobError, match="Couldn't fetch that link"):
        asyncio.run(fetch_code(ref, _Session(_Resp(404))))
    with pytest.raises(PobError, match="Couldn't fetch that link"):
        asyncio.run(fetch_code(ref, _Session(exc=asyncio.TimeoutError())))
