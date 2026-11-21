# PoE2 Wanted-Uniques Bot (Rust version)

This is the Rust version of the PoE2 Wanted-Uniques Discord bot. It does the same job as the
Python bot and has the same commands. Players paste their Path of Building builds, and the bot
keeps one shared list of the uniques everyone still needs.

For the full list of commands and what they do, see the main README:
[`../README.md`](../README.md). Nothing about the commands has changed.

It uses the same `.env` file and the same `poe2bot.db` database as the Python bot, so your
existing data (builds, found items, wishlists, settings) carries over. You can switch from the
Python bot to this one without starting over. Only run one of the two bots at a time.

## Build

You need Rust (install it from <https://rustup.rs>). On Windows you also need the
**Microsoft C++ Build Tools** (the "Desktop development with C++" workload, MSVC), which the
Rust installer will point you to.

From the `rust` folder:

```powershell
cargo build --release
```

The first build takes a few minutes. The result is a single program:

- Windows: `target\release\poe2bot.exe`
- Linux: `target/release/poe2bot`

## What the bot needs next to it

Run the program from a folder that contains:

- `.env` with `DISCORD_TOKEN` and `GUILD_ID` (copy `.env.example` and fill it in, same as the
  Python bot). Optionally `DB_PATH` if the database lives somewhere else.
- `poe2bot.db`, the database. If it's missing, the bot creates a new empty one. If you set
  `DB_PATH` in `.env`, the database is read from there instead. The database is looked for in the
  folder that holds the `.env` the bot found (not the folder you started it from), and the full
  path is printed in the log at startup.
- Optional class icons: PNG files named `<class>.png`, for example `monk.png` and `witch.png`.
  The bot looks in `assets/classes` **next to the program first**, then in
  `poe2bot/assets/classes` (the Python bot's folder) and `assets/classes` inside **the folder you
  started the program from**. Without them, classes just show no icon.

The mechanic icons (Breach, Delirium and so on) are built into the program. You don't need to
copy anything for them.

## Windows example

If you already run the Python bot from `C:\Users\ericm\poe2bot`, you can reuse everything in that
folder. In PowerShell, from `C:\Users\ericm\poe2bot`:

```powershell
rust\target\release\poe2bot.exe
```

Because you started it from that folder, it picks up the existing `.env` and `poe2bot.db` there.

For class icons, put the PNGs in `C:\Users\ericm\poe2bot\poe2bot\assets\classes\` (shared with the
Python bot), or in an `assets\classes` folder next to `poe2bot.exe`. Then restart the bot.

Leave the window open. Closing it, or pressing Ctrl+C, stops the bot.

## Running on a Linux VPS

These steps are for a typical Debian or Ubuntu server.

1. Install the build tools and Rust:

   ```bash
   sudo apt update
   sudo apt install build-essential curl
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

   Restart your shell (or run `source "$HOME/.cargo/env"`), then build:

   ```bash
   cd poe2bot/rust
   cargo build --release
   ```

2. Make a folder for the bot and copy the files in, for example `/home/poe2bot/bot`:

   - `target/release/poe2bot` (the program)
   - `.env`
   - `poe2bot.db` (to keep your data)
   - `assets/classes/` (optional class icons)

   Make the program runnable with `chmod +x poe2bot`.

3. Keep `.env` private. It holds your bot token, which is a password. Don't share it or commit
   it anywhere. A good idea: `chmod 600 .env`.

4. Create `/etc/systemd/system/poe2bot.service` so the bot starts on boot and restarts if it
   crashes:

   ```ini
   [Unit]
   Description=PoE2 Wanted-Uniques Discord bot
   After=network-online.target
   Wants=network-online.target

   [Service]
   User=poe2bot
   WorkingDirectory=/home/poe2bot/bot
   ExecStart=/home/poe2bot/bot/poe2bot
   Restart=always
   RestartSec=5

   [Install]
   WantedBy=multi-user.target
   ```

   Change `User=` and the paths to match your server. `WorkingDirectory` is where the bot finds
   `.env`, `poe2bot.db` and `assets/classes`.

5. Start it and make it start on every boot:

   ```bash
   sudo systemctl daemon-reload
   sudo systemctl enable --now poe2bot
   ```

   Check on it with `systemctl status poe2bot`, and read its log with
   `journalctl -u poe2bot -f`.

## Updating

Pull the new code, run `cargo build --release` again, and replace the program (on a VPS, run
`sudo systemctl restart poe2bot` afterwards).
