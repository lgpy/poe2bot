# Running the bot with Docker

The same steps work for a test on your PC and on a VPS (Ubuntu LTS, x86-64 or ARM64).

**Never run two copies with the same bot token.** Both would answer, and their data would drift
apart.

## Test on your PC

Use a **second** Discord application (with the Message Content and Server Members intents on),
invited to a private test server. Put the test copy in its own folder so it can't touch your
live `.env` or database.

1. In the repo folder, build the image: `docker build -t poe2bot .`
2. Make a folder outside the repo, for example `poe2bot-test`. Copy `compose.yaml` into it and
   add an empty `data` folder.
3. Create `.env` there with the test bot's `DISCORD_TOKEN` and the test server's `GUILD_ID`.
   Leave the `CLOUDFLARE_*` lines out at first. To test publishing later, use a **different**
   Pages project from the live one.
4. In that folder: `docker compose up -d --no-build`, then `docker compose logs -f bot`.

To try it with small-server limits:
`docker update --memory 2g --memory-swap 2g --cpus 1 <container name from docker compose ps>`

## First setup on a VPS

1. Install Docker Engine and the Compose plugin by following
   <https://docs.docker.com/engine/install/ubuntu/>.
2. Make a folder, for example `~/poe2bot`, containing `compose.yaml`, `.env` (start from
   `.env.example`) and an empty `data` folder.
3. The bot runs as user 1000, which must own `data`: `sudo chown -R 1000:1000 data`.
   Protect your secrets: `chmod 600 .env`.
4. Add the image to `.env`: `POE2BOT_IMAGE=ghcr.io/wanchan-wanners/poe2bot:latest`.
   GitHub Actions publishes it after each push to `main`. If the package is private, first run
   `docker login ghcr.io` with a GitHub token that has only `read:packages`.
5. `docker compose pull`, then move your data over (below) before starting.

The bot only makes outgoing connections, so the only port to leave open is SSH.

## Moving your live data

1. Stop the bot on your PC and leave it stopped.
2. Copy `poe2bot.db` into the server's `data` folder. If `poe2bot.db-wal` or `poe2bot.db-shm`
   exist next to it, copy them too.
3. Copy your `.env` values to the server's `.env`.
4. Run `sudo chown -R 1000:1000 data`, then `docker compose up -d`.
5. Check `docker compose logs -f bot`, try a command, and check the website updates.

To go back to your PC: run `docker compose down` on the server, copy the database back, then
start the bot on your PC.

## Everyday commands

| Task | Command |
|---|---|
| Logs | `docker compose logs -f bot` |
| Restart | `docker compose restart bot` |
| Stop | `docker compose down` |
| Apply `.env` changes | `docker compose up -d` |
| Update | `docker compose pull && docker compose up -d` |
| Back up now | `docker compose exec -T bot poe2bot --backup` |

## Rolling back

Every published image also has a tag naming its commit, such as `sha-89ea6e5`. Set that tag in
`POE2BOT_IMAGE`, then run `docker compose pull && docker compose up -d`.

Back up before updating: an older version may not understand a database a newer one has changed.

## Daily backups

Run `crontab -e` and add these lines (change the folder if yours differs). They back up at 04:00
and delete backups older than 14 days.

```
0 4 * * * cd $HOME/poe2bot && docker compose exec -T bot poe2bot --backup >> backup.log 2>&1
30 4 * * * find $HOME/poe2bot/data -name 'poe2bot-backup-*.db' -mtime +14 -delete
```

These stay on the same server, so copy one elsewhere now and then.

To restore: `docker compose down`, delete `data/poe2bot.db-wal` and `data/poe2bot.db-shm` if
present, copy the backup over `data/poe2bot.db`, run `sudo chown -R 1000:1000 data`, then
`docker compose up -d`.

## Launch-day wipe

```
docker compose down
docker compose run --rm bot poe2bot --wipe-player-data
docker compose up -d
```
