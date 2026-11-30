import { render, screen, waitFor, within } from '@testing-library/svelte';
import { expect, test, vi } from 'vitest';
import App from './App.svelte';
import fixture from './test/fixtures/data.json';
import { serve, start } from './test/start';

const nav = () => screen.getByRole('navigation', { name: 'Site' });
const current = () => within(nav()).queryAllByRole('link', { current: 'page' }).map((a) => a.getAttribute('href'));
const title = () => screen.getByRole('heading', { level: 1 }).textContent;
const search = () => screen.getByRole('searchbox', { name: 'Search uniques or players' });

test('fetches data.json without the cache', async () => {
  const { fetch } = await start();
  expect(fetch.mock.calls).toEqual([
    ['data.json', { cache: 'no-store' }],
    ['api/me', { cache: 'no-store' }],
  ]);
});

test.each([
  ['', '#home', 'Quick start', 'Fat Ark League Board'],
  ['#wanted', '#wanted', 'Wishlist', 'League Board \u{b7} Fat Ark'],
  ['#builds', '#builds', 'Builds', 'League Board \u{b7} Fat Ark'],
  ['#farms', '#farms', 'Farms', 'League Board \u{b7} Fat Ark'],
  ['#players', '#players', 'Players', 'League Board \u{b7} Fat Ark'],
  ['#showcase', '#showcase', 'Showcase', 'League Board \u{b7} Fat Ark'],
  ['#found-all', '#found-all', 'Found uniques', 'League Board \u{b7} Fat Ark'],
  ['#guide', '#guide', 'New Player', 'New Player \u{b7} Fat Ark'],
  ['#guide-gear', '#guide', 'New Player', 'New Player \u{b7} Fat Ark'],
  ['#resources', '#resources', 'Resources', 'Resources \u{b7} Fat Ark'],
])('%o lands on its view', async (hash, link, heading, pageTitle) => {
  await start(hash);
  expect(title()).toBe(heading);
  expect(current()).toEqual([link]);
  await waitFor(() => expect(document.title).toBe(pageTitle));
});

test('a player page is named, and counts as Players', async () => {
  const [id, name] = Object.entries(fixture.players)[0]!;
  await start(`#player-${id}`);
  expect(title()).toBe(name);
  expect(current()).toEqual(['#players']);
  await waitFor(() => expect(document.title).toBe(`${name} \u{b7} Fat Ark League Board`));
});

test('an unknown player key says so', async () => {
  await start('#player-p0000000000');
  expect(screen.getByRole('alert').textContent).toContain('Player not found');
});

test('following a link moves focus to the new heading', async () => {
  const { user } = await start();
  await user.click(within(nav()).getByRole('link', { name: 'Farms' }));
  await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('heading', { level: 1, name: 'Farms' })));
  expect(current()).toEqual(['#farms']);
});

test('Recently found lists the finds, newest first, and links each finder', async () => {
  await start('#wanted');
  const aside = screen.getByRole('complementary', { name: 'Recently found' });
  const rows = within(aside).getAllByRole('listitem');
  expect(rows).toHaveLength(fixture.found.length + 1);
  fixture.found.forEach((f, i) => {
    expect(rows[i]!.textContent).toContain(f.name);
    expect(rows[i]!.querySelector('a.plink')!.getAttribute('href')).toBe(`#player-${f.player}`);
  });
  expect(within(aside).getByRole('link', { name: 'All found uniques' }).getAttribute('href')).toBe('#found-all');
});

test('names are text, never markup, and external links are safe', async () => {
  const hostile = '<img src=x onerror=alert(1)>';
  await start('#player-p0123456789', {
    players: { p0123456789: hostile },
    found: [
      { player: 'p0123456789', name: hostile, wiki_url: 'javascript:alert(1)', image: 'https://evil.example/a.png' },
      { player: 'p0123456789', name: 'Ok', wiki_url: 'https://www.poe2wiki.net/wiki/Ok' },
    ],
  });
  expect(title()).toBe(hostile);
  expect(document.querySelector('img[onerror], img[src="x"], a[href^="javascript"], img[src*="evil"]')).toBeNull();
  const external = [...document.querySelectorAll('a[target]')];
  expect(external.length).toBeGreaterThan(1);
  for (const a of external) expect(a.getAttribute('rel')).toBe('noopener noreferrer');
});

test('an HTTP error names the status', async () => {
  history.replaceState(null, '', '/#farms');
  serve('nope', 503);
  render(App);
  const alert = await screen.findByRole('alert');
  expect(alert.textContent).toContain('The data file answered HTTP 503.');
  expect(screen.getAllByText("Couldn't load")).toHaveLength(2);
});

test('a broken data file says it is not valid', async () => {
  history.replaceState(null, '', '/#farms');
  serve('{not json');
  render(App);
  expect((await screen.findByRole('alert')).textContent).toContain('The data file is not valid.');
});

test('shows a loading state until the data arrives', () => {
  history.replaceState(null, '', '/#builds');
  vi.stubGlobal('fetch', () => new Promise(() => {}));
  render(App);
  expect(screen.getByRole('status').textContent).toContain('Loading builds');
});

test('typing in the search goes to the Wishlist and keeps focus there', async () => {
  const { user } = await start('#farms');
  await user.type(search(), 'mage');
  expect(location.hash).toBe('#wanted');
  expect(title()).toBe('Wishlist');
  expect(document.activeElement).toBe(search());
  expect((search() as HTMLInputElement).value).toBe('mage');
});

test('Enter in the empty search goes to the Wishlist too', async () => {
  const { user } = await start('#farms');
  await user.type(search(), '{Enter}');
  expect(location.hash).toBe('#wanted');
});

test('"/" focuses the search, but types normally once in it', async () => {
  const { user } = await start();
  await user.keyboard('/');
  expect(document.activeElement).toBe(search());
  expect((search() as HTMLInputElement).value).toBe('');
  await user.keyboard('/');
  expect((search() as HTMLInputElement).value).toBe('/');
});

test('the phone search button opens the search and focuses it', async () => {
  const { user } = await start();
  const button = screen.getByRole('button', { name: 'Search' });
  await user.click(button);
  expect(button.getAttribute('aria-expanded')).toBe('true');
  expect(document.body.classList.contains('search-open')).toBe(true);
  await waitFor(() => expect(document.activeElement).toBe(search()));
});

test('the menu button opens the nav; Escape and following a link close it', async () => {
  const { user } = await start();
  const button = screen.getByRole('button', { name: 'Menu' });
  await user.click(button);
  expect(button.getAttribute('aria-expanded')).toBe('true');
  await user.keyboard('{Escape}');
  expect(button.getAttribute('aria-expanded')).toBe('false');
  await user.click(button);
  await user.click(within(nav()).getByRole('link', { name: 'Home' }));
  expect(button.getAttribute('aria-expanded')).toBe('false');
});

test('a dropdown opens on click; Escape, a click outside and following a link close it', async () => {
  const { user } = await start();
  const league = within(nav()).getByRole('button', { name: 'League' });
  const expanded = () => league.getAttribute('aria-expanded');
  expect(expanded()).toBe('false');
  await user.click(league);
  expect(expanded()).toBe('true');
  await user.keyboard('{Escape}');
  expect(expanded()).toBe('false');
  expect(document.activeElement).toBe(league);
  await user.click(league);
  await user.click(screen.getByRole('heading', { level: 1 }));
  expect(expanded()).toBe('false');
  await user.click(league);
  await user.click(within(nav()).getByRole('link', { name: 'Farms' }));
  expect(expanded()).toBe('false');
  await waitFor(() => expect(league.classList.contains('active')).toBe(true));
});

test('only one dropdown is open at a time', async () => {
  const { user } = await start();
  const league = within(nav()).getByRole('button', { name: 'League' });
  const loot = within(nav()).getByRole('button', { name: 'Loot' });
  await user.click(league);
  await user.click(loot);
  expect(league.getAttribute('aria-expanded')).toBe('false');
  expect(loot.getAttribute('aria-expanded')).toBe('true');
});

test('the Updated label has a tooltip with the full time', async () => {
  const { user } = await start();
  const [label] = screen.getAllByRole('button', { name: /^Updated .+/ });
  const tooltip = document.getElementById(label!.getAttribute('aria-describedby')!)!;
  expect(tooltip.getAttribute('role')).toBe('tooltip');
  expect(tooltip.textContent!.trim()).toBe(new Date(fixture.generated_at).toLocaleString());
  await user.click(label!);
  expect(tooltip.hasAttribute('data-open')).toBe(true);
  await user.keyboard('{Escape}');
  expect(tooltip.hasAttribute('data-open')).toBe(false);
});
