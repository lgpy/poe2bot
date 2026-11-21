import asyncio

import pytest

from poe2bot.catalog import (
    CatalogEntry, CatalogError, class_to_slot, fetch_catalog, parse_cargo_rows, parse_imageinfo,
)


def row(name, base, cls, drop="1", icon=None):
    return {"title": {"name": name, "base item": base, "class": cls, "drop enabled": drop,
                      "inventory icon": icon or f"File:{name} inventory icon.png"}}


def test_parse_unescapes_and_maps_slot():
    [e] = parse_cargo_rows([row("Kalandra&#039;s Touch", "Ring", "Ring")])
    assert e.name == "Kalandra's Touch"
    assert (e.base, e.item_class, e.slot, e.image_url) == ("Ring", "Ring", "Ring", "")
    assert e.wiki_url == "https://www.poe2wiki.net/wiki/Kalandra%27s_Touch"


def test_dedupe_prefers_drop_enabled():
    entries = parse_cargo_rows([
        row("Headhunter", "Leather Belt", "Belt", drop="0"),
        row("Headhunter", "Heavy Belt", "Belt", drop="1"),
        row("Headhunter", "Other Belt", "Belt", drop="1"),
    ])
    assert [(e.name, e.base) for e in entries] == [("Headhunter", "Heavy Belt")]


def test_class_to_slot_table():
    cases = {"One Hand Mace": "Weapon", "Two Hand Sword": "Weapon", "Bow": "Weapon", "Talisman": "Weapon",
             "Quiver": "Offhand", "Focus": "Offhand", "Shield": "Offhand", "Sceptre": "Offhand",
             "Life Flask": "Flask", "Mana Flask": "Flask", "Charm": "Charm", "Jewel": "Jewel",
             "Body Armour": "Body Armour", "Helmet": "Helmet", "Tablet": "Other", "Relic": "Other"}
    for cls, slot in cases.items():
        assert class_to_slot(cls) == slot, cls


def test_parse_imageinfo():
    resp = {"query": {
        "normalized": [{"from": "File:Trenchtimbre_inventory_icon.png", "to": "File:Trenchtimbre inventory icon.png"}],
        "pages": {"1": {"title": "File:Trenchtimbre inventory icon.png",
                        "imageinfo": [{"url": "https://www.poe2wiki.net/images/4/4a/Trenchtimbre_inventory_icon.png"}]},
                  "-1": {"title": "File:Missing.png", "missing": ""}}}}
    assert parse_imageinfo(resp) == {
        "File:Trenchtimbre inventory icon.png": "https://www.poe2wiki.net/images/4/4a/Trenchtimbre_inventory_icon.png"
    }


class _Resp:
    def __init__(self, status, payload):
        self.status, self._payload = status, payload

    async def json(self, content_type=None):
        if isinstance(self._payload, Exception):
            raise self._payload
        return self._payload

    async def __aenter__(self):
        return self

    async def __aexit__(self, *a):
        return False


class _Session:
    def __init__(self, responses):
        self.responses = list(responses)
        self.urls = []

    def get(self, url, params=None, **kw):
        self.urls.append(params or {})
        return self.responses.pop(0)


def test_fetch_catalog_pages_and_fills_images():
    page1 = {"cargoquery": [row(f"U{i:03d}", "Base", "Ring") for i in range(500)]}
    page2 = {"cargoquery": [row("Trenchtimbre", "Spiked Club", "One Hand Mace")]}
    def info(names):
        return {"query": {"pages": {str(i): {"title": f"File:{n} inventory icon.png",
                                              "imageinfo": [{"url": f"https://img/{n}.png"}]}
                                    for i, n in enumerate(names)}}}
    names = [f"U{i:03d}" for i in range(500)] + ["Trenchtimbre"]
    image_pages = [info(names[i:i + 50]) for i in range(0, len(names), 50)]
    session = _Session([_Resp(200, page1), _Resp(200, page2)] + [_Resp(200, p) for p in image_pages])
    entries = asyncio.run(fetch_catalog(session))
    assert len(entries) == 501
    t = next(e for e in entries if e.name == "Trenchtimbre")
    assert (t.base, t.slot, t.image_url) == ("Spiked Club", "Weapon", "https://img/Trenchtimbre.png")


def test_fetch_catalog_malformed_rows_raise_catalog_error():
    with pytest.raises(CatalogError):
        asyncio.run(fetch_catalog(_Session([_Resp(200, {"cargoquery": ["not a dict", 5]})])))
    good = {"cargoquery": [row("Headhunter", "Heavy Belt", "Belt")]}
    bad_info = {"query": {"pages": {"1": {"imageinfo": [{"url": "x"}]}}}}  # no title
    with pytest.raises(CatalogError):
        asyncio.run(fetch_catalog(_Session([_Resp(200, good), _Resp(200, bad_info)])))


def test_fetch_catalog_error_raises():
    with pytest.raises(CatalogError):
        asyncio.run(fetch_catalog(_Session([_Resp(500, {})])))
    with pytest.raises(CatalogError):
        asyncio.run(fetch_catalog(_Session([_Resp(200, ValueError("bad json"))])))
    with pytest.raises(CatalogError):
        asyncio.run(fetch_catalog(_Session([_Resp(200, {"cargoquery": []})])))  # empty = suspicious
