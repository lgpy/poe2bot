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


from poe2bot.catalog import CatalogEntry  # noqa: E402


def entry(name, base="Base", cls="Ring", slot="Ring"):
    return CatalogEntry(name, base, cls, slot, f"https://img/{name}.png", f"https://wiki/{name}")


CATALOG = [entry("Headhunter", "Heavy Belt", "Belt", "Belt"), entry("Ventor's Gamble", "Gold Ring"),
           entry("Trenchtimbre", "Spiked Club", "One Hand Mace", "Weapon"), entry("Mjölner", "Hammer", "One Hand Mace", "Weapon"),
           entry("The Taming", "Prismatic Ring")]


def test_catalog_roundtrip_and_search_order(db):
    db.replace_catalog(CATALOG)
    assert db.catalog_get("headhunter") == CATALOG[0]
    assert db.catalog_get("nope") is None
    # prefix matches first, then substring matches, each alphabetical
    assert db.catalog_search("t") == ["The Taming", "Trenchtimbre", "Headhunter", "Ventor's Gamble"]
    assert db.catalog_search("") [:2] == ["Headhunter", "Mjölner"]
    db.replace_catalog(CATALOG[:1])
    assert db.catalog_get("Trenchtimbre") is None


def test_curly_apostrophes_match(db):
    db.replace_catalog(CATALOG)
    assert db.catalog_get("Ventor’s Gamble") == CATALOG[1]
    assert db.catalog_search("ventor’s") == ["Ventor's Gamble"]


def test_old_build_named_wishlist_is_not_taken_over(db):
    db.upsert_build(A, "Wishlist", "https://pobb.in/x", [HH])
    db.wishlist_add(A, CATALOG[1])
    names = sorted(b.name for b in db.list_builds(A))
    assert len(names) == 2
    db.wishlist_remove(A, "Ventor's Gamble")
    assert needs_of(db, A) == {"Headhunter": 1}


def test_catalog_age(db):
    assert db.catalog_age_days() is None
    db.replace_catalog(CATALOG)
    assert 0 <= db.catalog_age_days() < 0.01


def test_wishlist_add_increments_and_shows_in_needs(db):
    assert db.wishlist_add(A, CATALOG[1]) == 1
    assert db.wishlist_add(A, CATALOG[1]) == 2
    assert db.remaining_needs() == [Need(A, "Ventor's Gamble", "Gold Ring", "Ring", 2)]
    assert [b.name for b in db.list_builds(A)] == ["Wishlist"]


def test_wishlist_remove_to_zero_cleans_up(db):
    db.wishlist_add(A, CATALOG[0])
    assert db.wishlist_remove(A, "headhunter") == 0
    assert db.remaining_needs() == []
    assert db.list_builds(A) == []
    assert db.wishlist_remove(A, "Headhunter") == 0


def test_wishlist_survives_upsert_of_other_builds(db):
    db.wishlist_add(A, CATALOG[0])
    db.upsert_build(A, "Main", "s", [RING1])
    assert needs_of(db, A) == {"Headhunter": 1, "Ventor's Gamble": 1}


def test_upsert_fills_missing_base_from_catalog(db):
    db.replace_catalog(CATALOG)
    bid = db.upsert_build(A, "a", "s", [UniqueNeed("Trenchtimbre", "", "Other", 1)])
    assert db.build_uniques(bid) == [UniqueNeed("Trenchtimbre", "Spiked Club", "Weapon", 1)]


def test_catalog_load_backfills_existing_builds(db):
    bid = db.upsert_build(A, "a", "s", [UniqueNeed("Trenchtimbre", "", "Weapon", 1),
                                        UniqueNeed("Headhunter", "Custom Belt", "Belt", 1)])
    db.replace_catalog(CATALOG)
    got = {u.name: u.base for u in db.build_uniques(bid)}
    assert got == {"Trenchtimbre": "Spiked Club", "Headhunter": "Custom Belt"}


def test_upsert_keeps_given_base(db):
    db.replace_catalog(CATALOG)
    bid = db.upsert_build(A, "a", "s", [UniqueNeed("Headhunter", "Custom Belt", "Belt", 1)])
    assert db.build_uniques(bid)[0].base == "Custom Belt"


def test_wanters(db):
    db.upsert_build(A, "a", "s", [RING2])
    db.upsert_build(B, "a", "s", [RING1])
    assert db.wanters("ventor's gamble") == [(A, 2), (B, 1)]
    assert db.wanters("Headhunter") == []


def core_of(db, owner):
    return {n.name: n.core for n in db.remaining_needs() if n.owner_id == owner}


def test_core_defaults_off_and_set_core(db):
    bid = db.upsert_build(A, "a", "s", [HH, RING1])
    assert core_of(db, A) == {"Headhunter": False, "Ventor's Gamble": False}
    db.set_core(bid, ["headhunter"])
    assert core_of(db, A) == {"Headhunter": True, "Ventor's Gamble": False}
    db.set_core(bid, [])
    assert core_of(db, A)["Headhunter"] is False


def test_core_if_any_build_marks_it(db):
    b1 = db.upsert_build(A, "a", "s", [HH])
    db.upsert_build(A, "b", "s", [HH])
    db.set_core(b1, ["Headhunter"])
    assert core_of(db, A) == {"Headhunter": True}


def test_toggle_core(db):
    db.upsert_build(A, "a", "s", [HH])
    db.upsert_build(A, "b", "s", [HH])
    assert db.toggle_core(A, "headhunter") is True
    assert core_of(db, A) == {"Headhunter": True}
    assert db.toggle_core(A, "Headhunter") is False
    assert core_of(db, A) == {"Headhunter": False}
    assert db.toggle_core(A, "Nope") is None


def test_wishlist_core_flag(db):
    db.wishlist_add(A, CATALOG[0], core=True)
    assert core_of(db, A) == {"Headhunter": True}
    db.wishlist_add(A, CATALOG[0])  # adding again without core doesn't clear it
    assert core_of(db, A) == {"Headhunter": True}


def test_migrates_old_database(tmp_path):
    import sqlite3
    p = str(tmp_path / "old.db")
    c = sqlite3.connect(p)
    c.executescript(
        "CREATE TABLE builds (id INTEGER PRIMARY KEY AUTOINCREMENT, owner_id INTEGER NOT NULL, name TEXT NOT NULL,"
        " source TEXT NOT NULL, added_at TEXT NOT NULL);"
        "CREATE TABLE wanted (build_id INTEGER NOT NULL, name TEXT NOT NULL, base TEXT NOT NULL,"
        " slot TEXT NOT NULL, count INTEGER NOT NULL);"
        "INSERT INTO builds VALUES (1, 111, 'old', 's', '2026-01-01T00:00:00+00:00');"
        "INSERT INTO wanted VALUES (1, 'Headhunter', 'Heavy Belt', 'Belt', 1);"
    )
    c.commit()
    c.close()
    db = Database(p)
    assert db.remaining_needs() == [Need(A, "Headhunter", "Heavy Belt", "Belt", 1, False)]


from datetime import datetime, timedelta, timezone  # noqa: E402


def _age(db, build_id, days, column="last_active"):
    t = (datetime.now(timezone.utc) - timedelta(days=days)).isoformat(timespec="seconds")
    db._conn.execute(f"UPDATE builds SET {column} = ? WHERE id = ?", (t, build_id))
    db._conn.commit()


def test_stale_and_expired_builds(db):
    fresh = db.upsert_build(A, "fresh", "s", [HH])
    old = db.upsert_build(A, "old", "s", [HH])
    _age(db, old, 22)
    assert [b.id for b in db.stale_builds(21)] == [old]
    db.mark_warned([old])
    assert db.stale_builds(21) == []  # not warned twice
    assert db.expired_builds(3) == []
    _age(db, old, 4, "warned_at")
    assert [b.id for b in db.expired_builds(3)] == [old]
    assert fresh not in [b.id for b in db.expired_builds(3)]


def test_touch_owner_resets_clock_and_warning(db):
    old = db.upsert_build(A, "old", "s", [HH])
    _age(db, old, 30)
    db.mark_warned([old])
    db.touch_owner(A)
    assert db.stale_builds(21) == [] and db.expired_builds(0) == []


def test_set_core_only_touches_offered_names(db):
    bid = db.upsert_build(A, "a", "s", [HH, RING1])
    db.set_core(bid, ["Ventor's Gamble"])
    db.set_core(bid, [], offered=["Headhunter"])  # picker that only showed Headhunter
    assert core_of(db, A) == {"Headhunter": False, "Ventor's Gamble": True}


def test_toggle_core_accepts_curly_apostrophe(db):
    db.upsert_build(A, "a", "s", [RING1])
    assert db.toggle_core(A, "Ventor’s Gamble") is True


def test_migration_starts_old_builds_fresh(tmp_path):
    import sqlite3
    p = str(tmp_path / "old2.db")
    c = sqlite3.connect(p)
    c.executescript(
        "CREATE TABLE builds (id INTEGER PRIMARY KEY AUTOINCREMENT, owner_id INTEGER NOT NULL, name TEXT NOT NULL,"
        " source TEXT NOT NULL, added_at TEXT NOT NULL);"
        "INSERT INTO builds VALUES (1, 111, 'old', 's', '2026-01-01T00:00:00+00:00');"
    )
    c.commit()
    c.close()
    assert Database(p).stale_builds(21) == []


def test_roster_has_class_and_skips_wishlist(db):
    db.upsert_build(A, "Ice Strike", "s", [HH], class_name="Monk", ascendancy="Invoker")
    db.upsert_build(B, "Old", "s", [HH])
    db.wishlist_add(A, CATALOG[0])
    assert sorted(db.roster()) == [(A, "Ice Strike", "Monk", "Invoker"), (B, "Old", "", "")]


def test_farms_set_and_list(db):
    assert db.farms_of(A) == []
    db.set_farms(A, ["Breach", "Ritual"])
    db.set_farms(B, ["Breach"])
    assert db.farms_of(A) == ["Breach", "Ritual"]
    db.set_farms(A, ["Delirium"])  # replaces, doesn't add
    assert sorted(db.all_farms()) == [(A, "Delirium"), (B, "Breach")]
    db.set_farms(A, [])
    assert db.farms_of(A) == []


def test_retired_mechanics_dropped_on_open(tmp_path):
    p = str(tmp_path / "r.db")
    d = Database(p)
    d.set_farms(A, ["Breach", "Pinnacle bosses"])
    assert Database(p).farms_of(A) == ["Breach"]


def test_owners_include_farmers_and_removal_clears_farms(db):
    db.set_farms(A, ["Breach"])
    assert A in db.owners()
    db.remove_owner_builds(A)
    assert db.farms_of(A) == []


def test_owners(db):
    db.upsert_build(A, "a", "s", [HH])
    db.upsert_build(B, "b", "s", [HH])
    assert db.owners() == {A, B}


def test_persists_across_reopen(tmp_path):
    p = str(tmp_path / "t.db")
    Database(p).upsert_build(A, "a", "s", [HH])
    assert len(Database(p).list_builds(A)) == 1
