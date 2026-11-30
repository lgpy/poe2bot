# The Linux package of the bot, for a VPS. See docs/vps.md.

# The website, which gets embedded in the bot.
FROM node:24-bookworm-slim AS web
WORKDIR /build/rust/site/app
COPY rust/site/app/package.json rust/site/app/package-lock.json ./
RUN npm ci
COPY rust/site/app/ ./
RUN npm run build

FROM rust:1.100-bookworm AS source
WORKDIR /build/rust
COPY docs/player-guide.md /build/docs/
COPY rust/ ./
COPY --from=web /build/rust/site/dist ./site/dist
# build.rs refuses a website that looks older than its source.
RUN touch site/dist/*

# The Rust tests on Linux:  docker build --target test -t poe2bot-test . && docker run --rm poe2bot-test
FROM source AS test
RUN apt-get update \
    && apt-get install -y --no-install-recommends chromium fonts-dejavu-core fonts-liberation \
    && rm -rf /var/lib/apt/lists/*
COPY Dockerfile /build/Dockerfile
ENV CHROME_NO_SANDBOX=1
CMD ["cargo", "test", "--lib", "--locked"]

FROM source AS build
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/build/rust/target \
    cargo build --release --locked && cp target/release/poe2bot /poe2bot

# What runs on the server. Node is for publishing the website, Chromium for card pictures.
FROM node:24-bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates chromium fonts-dejavu-core fonts-liberation \
    && rm -rf /var/lib/apt/lists/*
COPY --from=build /poe2bot /opt/poe2bot/poe2bot
COPY assets/classes/ /opt/poe2bot/assets/classes/
RUN mkdir /data && chown node:node /data
# Chromium's own sandbox can't start inside a standard container. It only ever opens the bot's
# own card page, and the bot doesn't run as root.
ENV PATH="/opt/poe2bot:${PATH}" \
    CHROME_NO_SANDBOX=1 \
    DB_PATH=/data/poe2bot.db \
    SITE_DIR=/data/site
# Everything the bot writes (database, website, wrangler scratch folder) goes here.
WORKDIR /data
USER node
# Fetched now, into the cache the bot's own npx command uses, so the first publish doesn't
# download it. Keep in step with WRANGLER in publish.rs.
RUN npx -y wrangler@4.166.0 --version
CMD ["poe2bot"]
