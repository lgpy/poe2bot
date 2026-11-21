import base64
import zlib
from pathlib import Path

import pytest

from poe2bot.pob import PobError, UniqueNeed, normalize_slot, parse_pob

FIXTURE = Path(__file__).parent / "fixtures" / "pob2_format.xml"


def encode(xml: str) -> str:
    return base64.urlsafe_b64encode(zlib.compress(xml.encode("utf-8"))).decode("ascii")


def item(id_, rarity, name, base, extra=""):
    return f'<Item id="{id_}">Rarity: {rarity}\n{name}\n{base}\n{extra}</Item>'


def build_xml(items="", sets="", sockets="", build_attrs='className="Monk" ascendClassName="Invoker" mainSocketGroup="1"', skills=None):
    if skills is None:
        skills = '<Skills activeSkillSet="1"><SkillSet id="1"><Skill><Gem nameSpec="Ice Strike"/></Skill></SkillSet></Skills>'
    return (
        f"<PathOfBuilding2><Build {build_attrs}/>{skills}"
        f'<Tree activeSpec="1"><Spec><Sockets>{sockets}</Sockets></Spec></Tree>'
        f'<Items activeItemSet="1">{items}{sets}</Items></PathOfBuilding2>'
    )


def by_name(parsed):
    return {u.name: u for u in parsed.uniques}


def test_decodes_format_fixture():
    parsed = parse_pob(encode(FIXTURE.read_text(encoding="utf-8")))
    got = by_name(parsed)
    assert got["Headhunter"] == UniqueNeed("Headhunter", "Heavy Belt", "Belt", 1)
    assert got["Ventor's Gamble"] == UniqueNeed("Ventor's Gamble", "Gold Ring", "Ring", 2)
    assert got["Astramentis"] == UniqueNeed("Astramentis", "Stellar Amulet", "Amulet", 1)
    assert got["From Nothing"] == UniqueNeed("From Nothing", "Diamond", "Jewel", 1)
    assert "Unused Leftover" not in got
    assert "Doom Knuckle" not in got
    assert parsed.default_name == "Invoker – Ice Strike"
    # sorted by slot order: Amulet, Ring, Belt, Jewel
    assert [u.slot for u in parsed.uniques] == ["Amulet", "Ring", "Belt", "Jewel"]


def test_unique_from_item_set():
    xml = build_xml(item(1, "UNIQUE", "Headhunter", "Heavy Belt"), '<ItemSet id="1"><Slot name="Belt" itemId="1"/></ItemSet>')
    assert parse_pob(encode(xml)).uniques == [UniqueNeed("Headhunter", "Heavy Belt", "Belt", 1)]


def test_ignores_non_unique_and_unequipped():
    xml = build_xml(
        item(1, "RARE", "Doom Knuckle", "Iron Ring") + item(2, "UNIQUE", "Leftover", "Gold Ring"),
        '<ItemSet id="1"><Slot name="Ring 1" itemId="1"/></ItemSet>',
    )
    assert parse_pob(encode(xml)).uniques == []


def test_two_rings_count_two_not_four():
    xml = build_xml(
        item(1, "UNIQUE", "Ventor's Gamble", "Gold Ring") + item(2, "UNIQUE", "Ventor's Gamble", "Gold Ring"),
        '<ItemSet id="1"><Slot name="Ring 1" itemId="1"/><Slot name="Ring 2" itemId="2"/></ItemSet>'
        '<ItemSet id="2"><Slot name="Ring 1" itemId="1"/><Slot name="Ring 2" itemId="2"/></ItemSet>',
    )
    assert parse_pob(encode(xml)).uniques == [UniqueNeed("Ventor's Gamble", "Gold Ring", "Ring", 2)]


def test_max_across_sets():
    xml = build_xml(
        item(1, "UNIQUE", "Ventor's Gamble", "Gold Ring") + item(2, "UNIQUE", "Ventor's Gamble", "Gold Ring"),
        '<ItemSet id="1"><Slot name="Ring 1" itemId="1"/></ItemSet>'
        '<ItemSet id="2"><Slot name="Ring 1" itemId="1"/><Slot name="Ring 2" itemId="2"/></ItemSet>',
    )
    assert parse_pob(encode(xml)).uniques[0].count == 2


def test_tree_jewel():
    xml = build_xml(item(5, "UNIQUE", "From Nothing", "Diamond"), "", '<Socket nodeId="1" itemId="5"/><Socket nodeId="2" itemId="0"/>')
    assert parse_pob(encode(xml)).uniques == [UniqueNeed("From Nothing", "Diamond", "Jewel", 1)]


def test_extra_header_lines_and_crlf():
    text = "Item Class: Belts\r\nRarity: UNIQUE\r\nHeadhunter\r\nHeavy Belt\r\n"
    xml = build_xml(f'<Item id="1">{text}</Item>', '<ItemSet id="1"><Slot name="Belt" itemId="1"/></ItemSet>')
    u = parse_pob(encode(xml)).uniques[0]
    assert (u.name, u.base) == ("Headhunter", "Heavy Belt")


def test_tolerates_discord_formatting():
    code = encode(build_xml(item(1, "UNIQUE", "Headhunter", "Heavy Belt"), '<ItemSet id="1"><Slot name="Belt" itemId="1"/></ItemSet>'))
    half = len(code) // 2
    for wrapped in (f"```\n{code}\n```", f"`{code}`", f"  {code[:half]}\n {code[half:]}  ", f"```text\n{code}```"):
        assert parse_pob(wrapped).uniques[0].name == "Headhunter"


def test_unpadded_code_fenced_on_same_line():
    xml = build_xml(item(1, "UNIQUE", "Headhunter", "Heavy Belt"), '<ItemSet id="1"><Slot name="Belt" itemId="1"/></ItemSet>')
    # find a variant whose code needs no '=' padding
    for pad in range(6):
        code = encode(xml + " " * pad)
        if not code.endswith("="):
            break
    assert not code.endswith("=")
    for wrapped in (f"```{code}\n```", f"```{code}```", f"```xml\n{code}\n```", f"```txt\n{code}```"):
        assert parse_pob(wrapped).uniques[0].name == "Headhunter", wrapped[:12]


def test_garbage_raises():
    not_zlib = base64.urlsafe_b64encode(b"definitely not zlib data").decode()
    not_pob = encode("<html><body>hi</body></html>")
    for bad in ("hello", "", "   ", not_zlib, not_pob, encode("<<<not xml")):
        with pytest.raises(PobError):
            parse_pob(bad)


def test_default_name():
    xml = build_xml()
    assert parse_pob(encode(xml)).default_name == "Invoker – Ice Strike"
    xml = build_xml(build_attrs='className="Monk" ascendClassName="None" mainSocketGroup="1"')
    assert parse_pob(encode(xml)).default_name == "Monk – Ice Strike"
    xml = build_xml(build_attrs='className="Monk"', skills="")
    assert parse_pob(encode(xml)).default_name == "Monk"


def test_normalize_slot():
    cases = {
        "Weapon 1": "Weapon",
        "Weapon 1 Swap": "Weapon",
        "Weapon 2": "Offhand",
        "Weapon 2 Swap": "Offhand",
        "Ring 2": "Ring",
        "Ring 3": "Ring",
        "Flask 1": "Flask",
        "Charm 3": "Charm",
        "Body Armour": "Body Armour",
        "Helmet": "Helmet",
        "Ring 1 Jewel Socket 1": "Jewel",
        "Something Odd": "Other",
        "Arm 1": "Other",
    }
    for raw, want in cases.items():
        assert normalize_slot(raw) == want, raw
