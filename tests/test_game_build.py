"""PoE2's native .build files (what Maxroll's planner exports)."""
import json

import pytest

from poe2bot.game_build import looks_like_build_file, parse_build_file
from poe2bot.pob import PobError, UniqueNeed


def slot(inv, interval, text="", unique=None, x=0):
    s = {"inventory_id": inv, "slot_x": x, "slot_y": 0, "level_interval": interval, "additional_text": text}
    if unique:
        s["unique_name"] = unique
    return s


# Shaped after a real Maxroll export: first line of additional_text is the base, wrapped in markup.
STAGE1, STAGE2 = [95, 95], [96, 100]
SAMPLE = {
    "name": "Minion Army Spirit Walker",
    "author": "Unknown Author",
    "ascendancy": "Huntress2",
    "passives": [],
    "skills": [],
    "inventory_slots": [
        slot("Flask1", STAGE1, "Gargantuan Life Flask\r\n\r\n<b>{<m>{Stat Priority}}", "Blood of the Warrior"),
        slot("Weapon1", STAGE1, "<rgb(175, 96, 37)>{<b>{<m>{Trenchtimbre}}}\r\n\r\nnotes", "Trenchtimbre"),
        slot("Ring2", STAGE1, "Pearl Ring\r\n\r\nstuff", "Evergrasping Ring"),
        slot("Ring1", STAGE1, "Topaz Ring\r\nrare ring notes"),
        slot("Trinket1", STAGE1, "Thawing Charm\r\n...", "Nascent Hope", x=3),
        slot("Helm1", STAGE1, "<rgb(162, 207, 251)>{<b>{<m>{Runeforged Kamasan Tiara (Int Base)}}}\r\n"),
        slot("Flask1", STAGE2, "Gargantuan Life Flask\r\n", "Blood of the Warrior"),
        slot("Weapon1", STAGE2, "<rgb(175, 96, 37)>{<b>{<m>{Trenchtimbre}}}", "Trenchtimbre"),
        slot("Ring1", STAGE2, "Ring", "Kalandra's Touch"),
        slot("Trinket1", STAGE2, "Thawing Charm", "Nascent Hope", x=3),
        slot("Trinket1", STAGE2, "Golden Charm", "Rite of Passage", x=4),
        slot("Weapon2", STAGE2, "Grand Spear (Str/Dex Base)"),
    ],
}


def by_name(parsed):
    return {u.name: u for u in parsed.uniques}


def test_reads_sample_uniques_across_stages():
    parsed = parse_build_file(json.dumps(SAMPLE))
    got = by_name(parsed)
    assert set(got) == {"Blood of the Warrior", "Trenchtimbre", "Evergrasping Ring", "Nascent Hope",
                        "Kalandra's Touch", "Rite of Passage"}
    assert got["Blood of the Warrior"] == UniqueNeed("Blood of the Warrior", "Gargantuan Life Flask", "Flask", 1)
    assert got["Evergrasping Ring"] == UniqueNeed("Evergrasping Ring", "Pearl Ring", "Ring", 1)
    assert got["Kalandra's Touch"] == UniqueNeed("Kalandra's Touch", "Ring", "Ring", 1)
    assert got["Rite of Passage"] == UniqueNeed("Rite of Passage", "Golden Charm", "Charm", 1)
    assert parsed.default_name == "Minion Army Spirit Walker"


def test_base_unknown_when_text_only_repeats_the_unique_name():
    got = by_name(parse_build_file(json.dumps(SAMPLE)))
    assert got["Trenchtimbre"] == UniqueNeed("Trenchtimbre", "", "Weapon", 1)


def test_same_unique_twice_in_one_stage_counts_two_not_across_stages():
    data = {"name": "x", "inventory_slots": [
        slot("Ring1", STAGE1, "Gold Ring", "Ventor's Gamble"),
        slot("Ring2", STAGE1, "Gold Ring", "Ventor's Gamble"),
        slot("Ring1", STAGE2, "Gold Ring", "Ventor's Gamble"),
        slot("Ring2", STAGE2, "Gold Ring", "Ventor's Gamble"),
    ]}
    assert parse_build_file(json.dumps(data)).uniques == [UniqueNeed("Ventor's Gamble", "Gold Ring", "Ring", 2)]


def test_slot_mapping():
    data = {"name": "x", "inventory_slots": [
        slot(inv, STAGE1, "Base", f"U {inv}") for inv in
        ("Helm1", "BodyArmour1", "Gloves1", "Boots1", "Amulet1", "Belt1", "Weapon1", "Offhand1",
         "Weapon2", "Offhand2", "Trinket1", "Flask1", "Mystery1")
    ]}
    slots = {u.name[2:]: u.slot for u in parse_build_file(json.dumps(data)).uniques}
    assert slots == {
        "Helm1": "Helmet", "BodyArmour1": "Body Armour", "Gloves1": "Gloves", "Boots1": "Boots",
        "Amulet1": "Amulet", "Belt1": "Belt", "Weapon1": "Weapon", "Offhand1": "Offhand",
        "Weapon2": "Weapon", "Offhand2": "Offhand", "Trinket1": "Charm", "Flask1": "Flask", "Mystery1": "Other",
    }


def test_bom_and_detection():
    text = "﻿" + json.dumps(SAMPLE)
    assert looks_like_build_file(text)
    assert not looks_like_build_file("eNrtfQlz2zq")
    assert parse_build_file(text).default_name == "Minion Army Spirit Walker"


def test_garbage_raises():
    for bad in ("{", "[]", '{"name": "x"}', '{"inventory_slots": "nope"}'):
        with pytest.raises(PobError):
            parse_build_file(bad)
