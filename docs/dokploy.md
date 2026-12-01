# Running the bot on Dokploy

For a server that already runs [Dokploy](https://docs.dokploy.com). For a plain server, see
[vps.md](vps.md). Button names can differ between Dokploy versions.

**Never run two copies with the same bot token.** Both would answer, and their data would drift
apart.

Anyone who manages the server can read your bot token, Cloudflare token and database. Give the
Cloudflare token Pages access only.

## Before you start

- On the server, `uname -m` should show `x86_64` or `aarch64` (ARM). The package is built for
  both, and the server picks the right one.
- The package is built by GitHub Actions from what has been pushed to `main`. Changes that are
  only on your PC aren't in it.

## 1. Create the service

1. In a project, create a **Compose** service of type **Docker Compose**.
2. Choose the **Raw** provider, paste in [compose.dokploy.yaml](../compose.dokploy.yaml) and save.
3. Leave the **Environment** tab empty for now, then deploy.

The bot will stop straight away and keep restarting because it has no token. That is expected:
this first deploy only downloads the package and creates the data volume, without starting an
empty bot on your real server.

4. Press **Stop**.

The bot needs no domain and no open ports (until you set up [My page](#my-page-sign-in)).

## 2. Move your data

1. Stop the bot on your PC and leave it stopped.
2. Copy `poe2bot.db` into a new, empty folder on the server, such as `~/poe2bot-move`. If
   `poe2bot.db-wal` or `poe2bot.db-shm` exist next to it, copy them too.
3. Find the volume's name. It ends in `_poe2bot-data`:

   ```
   docker volume ls --filter name=poe2bot-data
   ```

4. Check that nothing is using it. This should list no running containers (if it lists one,
   stop it with `docker stop`):

   ```
   docker ps --filter volume=VOLUME_NAME
   ```

5. From the folder with your files, copy them in. Replace `VOLUME_NAME`:

   ```
   docker run --rm --user root -v VOLUME_NAME:/data -v "$PWD":/move:ro ghcr.io/wanchan-wanners/poe2bot:latest sh -c 'rm -f /data/poe2bot.db-wal /data/poe2bot.db-shm && cp /move/poe2bot.db* /data/ && chown node:node /data/poe2bot.db*'
   ```

6. Delete the folder from step 2.

## 3. Start the bot

1. In the **Environment** tab, add the values from your PC's `.env`: `DISCORD_TOKEN`,
   `GUILD_ID` and the three `CLOUDFLARE_*` lines. Leave out `DB_PATH`, `SITE_DIR`,
   `WEB_ADDR` and the sign-in settings. Save.
2. Deploy.
3. In the **Logs** tab, check that it connects. Then try a command, paste an item in the
   showcase channel, and check that the website updates.

## Everyday tasks

| Task | How |
|---|---|
| Logs | **Logs** tab |
| Update | Deploy again, after GitHub Actions has finished |
| Change settings | Edit the **Environment** tab, then deploy |
| Stop | **Stop** |
| Back up now | On the server: `docker exec CONTAINER_NAME poe2bot --backup` |

`docker ps` shows the container's name.

**Don't delete the service with the "delete volumes" option ticked.** That erases the database
for good.

Backups are saved in the same volume as the database. Copy one off the server now and then:
`docker cp CONTAINER_NAME:/data/BACKUP_FILE_NAME .` (the backup command prints the file's name).

To go back to your PC: press **Stop**, back up or copy the database out of the volume, then start
the bot on your PC.

## Memory

The service is limited to 768 MB. Publishing the website and making card pictures start extra
programs for a moment. If the bot restarts when it does either, check with
`docker inspect -f '{{.State.OOMKilled}}' CONTAINER_NAME` and raise `mem_limit`.

## My page sign-in

Players keep using the Cloudflare Pages address. A small Pages Function, which the bot uploads
with the site, passes only `/auth/*` and `/api/*` on to the bot at a second address of its own,
such as `poe2.example.org`. Dokploy handles HTTPS for it, so you don't need Caddy.

1. **DNS:** add an **A record** for the bot's address, pointing to the server's IP. If the DNS
   is on Cloudflare, set it to **DNS only**.
2. **Compose file:** replace the one in the **General** tab with the latest
   [compose.dokploy.yaml](../compose.dokploy.yaml) and save. Dokploy doesn't update a pasted
   file by itself.
3. **Domains** tab: add a domain with service `bot`, your address as the host, path `/`,
   container port `8080`, HTTPS on and the **Let's Encrypt** certificate. This is the service's
   own tab, not the panel's "Server Domain" setting.
4. **Discord:** in the [Developer Portal](https://discord.com/developers/applications), under
   **OAuth2**, add the redirect `https://YOUR-PROJECT.pages.dev/auth/callback` and save. Copy
   the **Client Secret** (resetting it shows a new one).
5. **Environment** tab, add:

   ```
   PUBLIC_URL=https://YOUR-PROJECT.pages.dev
   DISCORD_CLIENT_SECRET=
   BACKEND_URL=https://poe2.example.org
   ```

   `PUBLIC_URL` is the Pages address, not the bot's.
6. **Deploy.** The logs should say `The website passes sign-in on to ...`, then
   `Website with sign-in at ...`, then `Site published to Cloudflare`.
7. Open `https://poe2.example.org/api/me`. It should show `{"signedIn":false}` with no
   certificate warning. Then open the Pages address and sign in.

People stay signed in when the bot restarts or updates.

Signed-in requests count towards Cloudflare's free limit of 100,000 Function requests a day,
shared with any Workers on the same account. Other pages and pictures don't. A signed-in tab
checks for new data every 30 seconds while it's visible: 2,880 requests if left in view all
day.

**To turn it off,** remove those three settings and deploy. The next upload leaves the Function
out.
