import pytest

from poe2bot.db import Database, Need
from poe2bot.pob import UniqueNeed

HH = UniqueNeed("Headhunter", "Heavy Belt", "Belt", 1)
RING2 = UniqueNeed("Ventor's Gamble", "Gold Ring", "Ring", 2)
RING1 = UniqueNeed("Ventor's Gamble", "Gold Ring", "Ring", 1)
A, B = 111, 222


@pytest.fixture
def db(tmp_path):
    return Database(str(tmp_path / "t.db"))


def needs_of(db, owner):
    return {n.name: n.remaining for n in db.remaining_needs() if n.owner_id == owner}


def test_upsert_replaces_same_name(db):
    first = db.upsert_build(A, "Ice Monk", "code1", [HH])
    second = db.upsert_build(A, "ice monk", "code2", [RING1])
    assert len(db.list_builds(A)) == 1
    assert db.build_uniques(second) == [RING1]
    assert db.get_build(first) is None or first == second


def test_remove_cascades(db):
    bid = db.upsert_build(A, "x", "s", [HH])
    assert db.remove_build(bid) is True
    assert db.remaining_needs() == []
    assert db.build_uniques(bid) == []
    assert db.remove_build(bid) is False


def test_need_is_max_across_builds(db):
    db.upsert_build(A, "a", "s", [RING2])
    db.upsert_build(A, "b", "s", [RING1])
    assert needs_of(db, A) == {"Ventor's Gamble": 2}


def test_found_reduces_and_hides(db):
    db.upsert_build(A, "a", "s", [RING2])
    assert db.mark_found(A, "Ventor's Gamble") == 1
    assert needs_of(db, A) == {"Ventor's Gamble": 1}
    db.mark_found(A, "Ventor's Gamble")
    assert needs_of(db, A) == {}


def test_found_is_permanent_for_new_builds(db):
    db.upsert_build(A, "a", "s", [HH])
    db.mark_found(A, "Headhunter")
    db.upsert_build(A, "b", "s", [HH])
    assert needs_of(db, A) == {}


def test_found_partial_for_bigger_need(db):
    db.upsert_build(A, "a", "s", [RING1])
    db.mark_found(A, "Ventor's Gamble")
    db.upsert_build(A, "b", "s", [RING2])
    assert needs_of(db, A) == {"Ventor's Gamble": 1}


def test_unfound_floors_at_zero(db):
    db.upsert_build(A, "a", "s", [HH])
    assert db.unmark_found(A, "Headhunter") == 0
    db.mark_found(A, "Headhunter")
    assert db.unmark_found(A, "Headhunter") == 0
    assert needs_of(db, A) == {"Headhunter": 1}


def test_found_is_per_player(db):
    db.upsert_build(A, "a", "s", [HH])
    db.upsert_build(B, "a", "s", [HH])
    db.mark_found(A, "Headhunter")
    assert needs_of(db, A) == {}
    assert needs_of(db, B) == {"Headhunter": 1}


def test_unique_name_match_is_case_insensitive(db):
    db.upsert_build(A, "a", "s", [HH])
    db.mark_found(A, "headhunter")
    assert needs_of(db, A) == {}
    assert db.found_counts(A) == {"Headhunter": 1}


def test_need_row_fields(db):
    db.upsert_build(A, "a", "s", [HH])
    assert db.remaining_needs() == [Need(A, "Headhunter", "Heavy Belt", "Belt", 1)]


def test_api_source_hook(db):
    db.upsert_build(A, "a", "s", [HH])
    assert db.mark_found(A, "Headhunter", source="api") == 1


def test_settings_roundtrip(db):
    assert db.get_setting("k") is None
    db.set_setting("k", "v1")
    db.set_setting("k", "v2")
    assert db.get_setting("k") == "v2"


def test_persists_across_reopen(tmp_path):
    p = str(tmp_path / "t.db")
    Database(p).upsert_build(A, "a", "s", [HH])
    assert len(Database(p).list_builds(A)) == 1
