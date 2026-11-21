"""SQLite storage: builds, the uniques each build wants, and what players have found."""
from __future__ import annotations

import sqlite3
from dataclasses import dataclass
from datetime import datetime, timezone
from typing import Literal

from poe2bot.pob import SLOT_ORDER, UniqueNeed

_SCHEMA = """
CREATE TABLE IF NOT EXISTS builds (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    owner_id INTEGER NOT NULL,
    name TEXT NOT NULL,
    source TEXT NOT NULL,
    added_at TEXT NOT NULL
);
CREATE UNIQUE INDEX IF NOT EXISTS builds_owner_name ON builds(owner_id, lower(name));
CREATE TABLE IF NOT EXISTS wanted (
    build_id INTEGER NOT NULL REFERENCES builds(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    base TEXT NOT NULL,
    slot TEXT NOT NULL,
    count INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS wanted_build ON wanted(build_id);
CREATE TABLE IF NOT EXISTS found (
    owner_id INTEGER NOT NULL,
    key TEXT NOT NULL,
    name TEXT NOT NULL,
    count INTEGER NOT NULL,
    source TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    PRIMARY KEY (owner_id, key)
);
CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
"""


@dataclass(frozen=True)
class BuildRow:
    id: int
    owner_id: int
    name: str
    source: str
    added_at: str


@dataclass(frozen=True)
class Need:
    owner_id: int
    name: str
    base: str
    slot: str
    remaining: int


def _now() -> str:
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


class Database:
    def __init__(self, path: str) -> None:
        self._conn = sqlite3.connect(path)
        self._conn.execute("PRAGMA foreign_keys = ON")
        self._conn.executescript(_SCHEMA)
        self._conn.commit()

    # --- builds -----------------------------------------------------------
    def upsert_build(self, owner_id: int, name: str, source: str, uniques: list[UniqueNeed]) -> int:
        with self._conn:
            self._conn.execute(
                "DELETE FROM builds WHERE owner_id = ? AND lower(name) = lower(?)", (owner_id, name)
            )
            cur = self._conn.execute(
                "INSERT INTO builds (owner_id, name, source, added_at) VALUES (?, ?, ?, ?)",
                (owner_id, name, source, _now()),
            )
            build_id = cur.lastrowid
            self._conn.executemany(
                "INSERT INTO wanted (build_id, name, base, slot, count) VALUES (?, ?, ?, ?, ?)",
                [(build_id, u.name, u.base, u.slot, u.count) for u in uniques],
            )
        return build_id

    def build_exists(self, owner_id: int, name: str) -> bool:
        row = self._conn.execute(
            "SELECT 1 FROM builds WHERE owner_id = ? AND lower(name) = lower(?)", (owner_id, name)
        ).fetchone()
        return row is not None

    def remove_build(self, build_id: int) -> bool:
        with self._conn:
            cur = self._conn.execute("DELETE FROM builds WHERE id = ?", (build_id,))
        return cur.rowcount > 0

    def get_build(self, build_id: int) -> BuildRow | None:
        row = self._conn.execute(
            "SELECT id, owner_id, name, source, added_at FROM builds WHERE id = ?", (build_id,)
        ).fetchone()
        return BuildRow(*row) if row else None

    def list_builds(self, owner_id: int | None = None) -> list[BuildRow]:
        sql = "SELECT id, owner_id, name, source, added_at FROM builds"
        args: tuple = ()
        if owner_id is not None:
            sql += " WHERE owner_id = ?"
            args = (owner_id,)
        sql += " ORDER BY lower(name)"
        return [BuildRow(*r) for r in self._conn.execute(sql, args)]

    def build_uniques(self, build_id: int) -> list[UniqueNeed]:
        rows = self._conn.execute(
            "SELECT name, base, slot, count FROM wanted WHERE build_id = ?", (build_id,)
        ).fetchall()
        needs = [UniqueNeed(*r) for r in rows]
        needs.sort(key=lambda u: (_slot_index(u.slot), u.name.lower()))
        return needs

    # --- found ------------------------------------------------------------
    def _canonical_name(self, owner_id: int, unique_name: str) -> str:
        row = self._conn.execute(
            "SELECT w.name FROM wanted w JOIN builds b ON b.id = w.build_id "
            "WHERE b.owner_id = ? AND lower(w.name) = lower(?) LIMIT 1",
            (owner_id, unique_name),
        ).fetchone()
        return row[0] if row else unique_name.strip()

    def mark_found(
        self,
        owner_id: int,
        unique_name: str,
        source: Literal["manual", "api"] = "manual",
        amount: int = 1,
    ) -> int:
        """The single entry point for "player has this unique" (manual command or phase-2 API sync)."""
        name = self._canonical_name(owner_id, unique_name)
        key = name.lower()
        with self._conn:
            self._conn.execute(
                "INSERT INTO found (owner_id, key, name, count, source, updated_at) VALUES (?, ?, ?, ?, ?, ?) "
                "ON CONFLICT(owner_id, key) DO UPDATE SET count = count + excluded.count, "
                "source = excluded.source, updated_at = excluded.updated_at",
                (owner_id, key, name, amount, source, _now()),
            )
        return self._found_count(owner_id, key)

    def unmark_found(self, owner_id: int, unique_name: str) -> int:
        key = unique_name.strip().lower()
        with self._conn:
            self._conn.execute(
                "UPDATE found SET count = MAX(count - 1, 0), updated_at = ? WHERE owner_id = ? AND key = ?",
                (_now(), owner_id, key),
            )
            self._conn.execute("DELETE FROM found WHERE owner_id = ? AND key = ? AND count = 0", (owner_id, key))
        return self._found_count(owner_id, key)

    def _found_count(self, owner_id: int, key: str) -> int:
        row = self._conn.execute(
            "SELECT count FROM found WHERE owner_id = ? AND key = ?", (owner_id, key)
        ).fetchone()
        return row[0] if row else 0

    def found_counts(self, owner_id: int) -> dict[str, int]:
        rows = self._conn.execute(
            "SELECT name, count FROM found WHERE owner_id = ? AND count > 0", (owner_id,)
        ).fetchall()
        return {name: count for name, count in rows}

    def remaining_needs(self) -> list[Need]:
        rows = self._conn.execute(
            """
            SELECT n.owner_id, n.name, n.base, n.slot, n.need - COALESCE(f.count, 0) AS remaining
            FROM (
                SELECT b.owner_id, lower(w.name) AS key, MIN(w.name) AS name, MIN(w.base) AS base,
                       MIN(w.slot) AS slot, MAX(w.count) AS need
                FROM wanted w JOIN builds b ON b.id = w.build_id
                GROUP BY b.owner_id, lower(w.name)
            ) n
            LEFT JOIN found f ON f.owner_id = n.owner_id AND f.key = n.key
            WHERE n.need - COALESCE(f.count, 0) > 0
            ORDER BY n.owner_id, n.key
            """
        ).fetchall()
        return [Need(*r) for r in rows]

    # --- settings ---------------------------------------------------------
    def get_setting(self, key: str) -> str | None:
        row = self._conn.execute("SELECT value FROM settings WHERE key = ?", (key,)).fetchone()
        return row[0] if row else None

    def set_setting(self, key: str, value: str) -> None:
        with self._conn:
            self._conn.execute(
                "INSERT INTO settings (key, value) VALUES (?, ?) "
                "ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                (key, value),
            )


def _slot_index(slot: str) -> int:
    return SLOT_ORDER.index(slot) if slot in SLOT_ORDER else len(SLOT_ORDER)
