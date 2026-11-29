// The checks that used to grep the old page's script, now made on what the page renders.
import { screen, waitFor } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import siteRs from '../../../src/site.rs?raw';
import { BUILD_HOSTS, safeBuildUrl } from './lib/data';
import fixture from './test/fixtures/data.json';
import { start } from './test/start';

const KEY = 'p0123456789';
const NASTY = '<script>alert(1)</script><img src=x onerror=alert(1)>';
const BAD_LINK = 'javascript:alert(1)';
const BAD_PICTURE = 'https://evil.example/a.png';

const hostile = {
  ...fixture,
  players: JSON.parse(`{"${KEY}": ${JSON.stringify(NASTY)}, "__proto__": "Mallory", "\\"><b>": "x"}`),
  items: [true, false].map((core) => ({
    name: `${NASTY} ${core}`, base: NASTY, item_class: NASTY, slot: NASTY, image: BAD_PICTURE, wiki_url: BAD_LINK, core,
    wanters: [{ player: KEY, remaining: 2, core }, { player: '"><b>', remaining: 1, core }],
  })),
  builds: [{ player: KEY, name: NASTY, class: NASTY, ascendancy: NASTY, link: BAD_LINK }],
  classes: [{ name: NASTY, icon: BAD_PICTURE }, { name: '__proto__', icon: BAD_PICTURE }],
  mechanics: [{ name: NASTY, icon: BAD_PICTURE }, { name: '__proto__', icon: null }],
  farms: JSON.parse(`{${JSON.stringify(NASTY)}: ["${KEY}"], "__proto__": ["${KEY}"]}`),
  found: [{ player: KEY, name: NASTY, image: BAD_PICTURE, wiki_url: BAD_LINK, at: '2026-11-28T12:00:00Z' }],
  showcase: [
    {
      id: 1, player: KEY, source: NASTY, note: NASTY, at: '2026-11-28T12:00:00Z', slot: NASTY, image: BAD_PICTURE,
      item: {
        item_class: NASTY, rarity: NASTY, name: NASTY, base: `${NASTY}.`, props: [{ name: NASTY, value: NASTY, augmented: true }],
        requires: NASTY, requires_augmented: false, sockets: NASTY, item_level: 1,
        implicits: [{ text: NASTY, kind: NASTY }], mods: [{ text: NASTY, kind: NASTY, tier: 1 }], flavour: NASTY, corrupted: true,
      },
    },
  ],
};

const VIEWS = ['#home', '#leaderboard', '#wanted', '#builds', '#farms', '#players', `#player-${KEY}`, '#showcase', '#found-all', '#guide', '#resources'];

/** Opens every view in turn and runs `check` on each. */
async function everyView(body: unknown, check: (view: string) => void) {
  await start('#home', body);
  for (const view of VIEWS) {
    location.hash = view;
    await waitFor(() => expect(location.hash).toBe(view));
    // The title is set once the view has rendered.
    await new Promise((done) => setTimeout(done, 20));
    check(view);
  }
}

test('hostile data never becomes markup, a script link or an outside picture', async () => {
  await everyView(hostile, (view) => {
    expect(document.body.querySelector('script, iframe, b > b, [onerror], [onclick], [onload], img[src="x"]'), view).toBeNull();
    for (const a of document.querySelectorAll('a[href]')) {
      expect(a.getAttribute('href'), view).toMatch(/^(#[a-z0-9-]*|https:\/\/[^\s"<>]+)$/);
    }
    for (const img of document.querySelectorAll('img')) {
      expect(img.getAttribute('src'), view).toMatch(/^(img\/[a-z]+\/[a-z0-9-]+\.png|img\/guide\/[a-z]+\.gif|data:image\/[a-z+.-]+;base64,.+)$/);
    }
  });
  // It did render the names, as text.
  location.hash = '#players';
  await waitFor(() => expect(screen.getByRole('main').textContent).toContain(NASTY));
});

test('on every view, new-tab links are safe, ids are unique and nothing fakes a button', async () => {
  await everyView(fixture, (view) => {
    for (const a of document.querySelectorAll('a[target]')) {
      expect(a.getAttribute('rel'), `${view} ${a.getAttribute('href')}`).toBe('noopener noreferrer');
    }
    const ids = [...document.querySelectorAll('[id]')].map((el) => el.id);
    expect(ids.filter((id, i) => ids.indexOf(id) !== i), view).toEqual([]);
    expect(document.querySelector('[role="button"]'), view).toBeNull();
  });
});

test('the page allows exactly the build hosts the bot exports', () => {
  const list = /const BUILD_LINK_HOSTS[^=]*=\s*&?\[([^\]]*)\]/.exec(siteRs)?.[1] ?? '';
  const bot = [...list.matchAll(/"([^"]+)"/g)].map((m) => m[1]!);
  expect(bot.length).toBeGreaterThan(0);
  expect([...BUILD_HOSTS].sort()).toEqual([...bot].sort());
  for (const host of bot) expect(safeBuildUrl(`https://${host}/x`)).toBe(`https://${host}/x`);
});
