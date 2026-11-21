import base64
import json
import zlib

from poe2bot.classes import CLASSES, from_game_id
from poe2bot.game_build import parse_build_file
from poe2bot.pob import parse_pob


def encode(xml):
    return base64.urlsafe_b64encode(zlib.compress(xml.encode())).decode()


def test_from_game_id():
    assert from_game_id("Huntress2") == ("Huntress", "Spirit Walker")
    assert from_game_id("Witch3") == ("Witch", "Lich")
    assert from_game_id("Monk1") == ("Monk", "Martial Artist")
    assert from_game_id("Huntress") == ("Huntress", "")
    assert from_game_id("Huntress9") == ("Huntress", "")
    assert from_game_id("") == ("", "")
    assert from_game_id("Nonsense7") == ("", "")
    assert from_game_id("Invoker") == ("Monk", "Invoker")  # some exports use the name itself


def test_classes_table_has_all_eight():
    assert set(CLASSES) == {"Ranger", "Huntress", "Warrior", "Mercenary", "Druid", "Witch", "Sorceress", "Monk"}


def test_pob_class_and_ascendancy():
    p = parse_pob(encode('<PathOfBuilding2><Build className="Monk" ascendClassName="Invoker"/></PathOfBuilding2>'))
    assert (p.class_name, p.ascendancy) == ("Monk", "Invoker")
    p = parse_pob(encode('<PathOfBuilding2><Build className="Witch" ascendClassName="None"/></PathOfBuilding2>'))
    assert (p.class_name, p.ascendancy) == ("Witch", "")


def test_game_build_class_and_ascendancy():
    p = parse_build_file(json.dumps({"name": "x", "ascendancy": "Huntress2", "inventory_slots": []}))
    assert (p.class_name, p.ascendancy) == ("Huntress", "Spirit Walker")
    p = parse_build_file(json.dumps({"name": "x", "inventory_slots": []}))
    assert (p.class_name, p.ascendancy) == ("", "")
