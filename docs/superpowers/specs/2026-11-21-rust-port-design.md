# Rust Port — Design (short)

Date: 2026-11-21

## Intent
Rewrite the whole Python bot in Rust, with identical behavior. The user asked for Rust and
named serenity. The gains are lower RAM, a single binary to copy to a friend's Linux VPS, and
compile-time checks. The Python bot keeps running until the Rust bot passes the same live checks.

## The spec is the Python code
Every behavior, message text, layout and edge case is defined by the current Python modules
in `poe2bot/` and their tests in `tests/` (145 tests). A port is correct when it matches them.
Message strings must match exactly unless a task says otherwise.

## Decisions
- **Libraries:**
  - Discord: serenity 0.12.x with the **poise** framework (0.7.x, built on serenity ^0.12.5)
    for slash commands, autocomplete, choices and groups.
  - SQLite: rusqlite with the `bundled` feature. HTTP: reqwest with rustls.
  - Async runtime: tokio. XML: quick-xml. Compression and encoding: flate2 and base64.
  - JSON: serde_json. Settings: dotenvy for `.env`.
- **Same data:** the database schema and migrations are identical, so the existing
  `poe2bot.db`, `.env` and settings work as they are. Opening a database the Python bot
  created must just work.
- **Location:** a Cargo crate in `rust/` in the same repository. The Python files stay until
  the swap and are deleted afterwards (a later decision).
- **Assets:**
  - The mechanic icons are compiled into the binary (`include_bytes!`).
  - Class icons are read at runtime from `assets/classes/` next to the binary, so the user can
    drop them in later.
- **Testability:** the Discord glue stays thin. Each command calls a plain function that takes
  the database (and inputs) and returns what to reply with. Those functions get the ported
  "glue" tests. The rendering and parsing modules are pure and get unit tests.
- **Same commands:** same names, options, ephemeral-ness, dropdowns, the persistent
  "Keep my builds" button (custom_id `poe2bot:keep-builds`), timers (housekeeping every 6
  hours, catalog check every 24 hours) and startup steps (sync commands to the guild, upload
  icons, refresh the list).

## Approaches
- **serenity + poise (chosen):** poise is from the serenity team and cuts command and
  autocomplete boilerplate a lot.
- **Raw serenity:** this is the library the user linked. It works, but registering commands,
  parsing options and autocomplete would all be written by hand. Rejected for effort and risk;
  poise is serenity underneath.
- **twilight:** a different library ecosystem. Rejected because the user named serenity.

## Non-goals
New features, the webpage, and multi-server support.
