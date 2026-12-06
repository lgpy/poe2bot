import { render, screen, within } from '@testing-library/svelte';
import { afterEach, expect, test, vi } from 'vitest';
import LaunchStrip from '../components/LaunchStrip.svelte';
import fixture from '../test/fixtures/data.json';
import { serve, start } from '../test/start';
import App from '../App.svelte';
import { DEMOS, LEAGUE_INVITE } from '../lib/home';

const main = () => screen.getByRole('main');
const text = (el: Element) => el.textContent!.replace(/\s+/g, ' ').trim();
const finds = () => [...main().querySelectorAll('.latest li')];

afterEach(() => void vi.useRealTimers());

test('found uniques shows the newest eight, each linking its finder', async () => {
  const found = Array.from({ length: 10 }, (_, i) => ({ ...fixture.found[0]!, name: `Find ${i}` }));
  await start('#home', { ...fixture, found });
  expect(finds().map((li) => li.querySelector('.ui-name')!.textContent)).toEqual(Array.from({ length: 8 }, (_, i) => `Find ${i}`));
  expect(finds()[0]!.querySelector('a.plink')!.getAttribute('href')).toBe(`#player-${found[0]!.player}`);
});

test('the links lead where they say', async () => {
  await start('#home');
  const links = within(main()).getAllByRole('link').map((a) => [text(a), a.getAttribute('href')]);
  expect(links).toEqual(
    expect.arrayContaining([
      ['New player guide', '#guide'],
      ['Full leaderboard', '#leaderboard'],
      ['All found uniques', '#found-all'],
    ]),
  );
});

test('each player links to their page, labelled by their newest build, with no farms', async () => {
  const id = 'p0123456789';
  const build = (name: string, cls: string, ascendancy: string, day: number) => ({ player: id, name, class: cls, ascendancy, link: null, added: `2026-01-0${day}T00:00:00+00:00` });
  await start('#home', {
    ...fixture,
    players: { [id]: 'Zed', p9876543210: 'Newbie' },
    builds: [build('a', 'Monk', '', 1), build('b', 'Witch', 'Blood Mage', 3), build('c', 'Monk', 'Invoker', 2)],
    farms: { Breach: [id] },
  });
  const rows = within(screen.getByRole('complementary', { name: 'Leaderboard' })).getAllByRole('listitem');
  expect(rows.map(text)).toEqual(['\u{2013} Unranked N NewbieNo build yet', '\u{2013} Unranked Z ZedBlood Mage']);
  const zed = rows[1]!.querySelector('a')!;
  expect(zed.getAttribute('href')).toBe(`#player-${id}`);
  expect(rows[1]!.textContent).not.toContain('Breach');
});

test('a player with a Discord picture shows it', async () => {
  const id = Object.keys(fixture.players)[0]!;
  await start('#home', { ...fixture, avatars: { [id]: `img/avatars/${id}-abc.png` } });
  const players = screen.getByRole('complementary', { name: 'Leaderboard' });
  expect(players.querySelector('img')!.getAttribute('src')).toBe(`img/avatars/${id}-abc.png`);
});

test('ranked players come first, by their best character, and unlinked ones are left out', async () => {
  const [a, b, c] = ['p000000000a', 'p000000000b', 'p000000000c'];
  const entry = (player: string, character: string, ascendancy: string, level: number) => ({ player, discord: null, character, class: 'Monk', ascendancy, level });
  await start('#home', {
    ...fixture,
    players: { [a!]: 'Ann', [b!]: 'Bo', [c!]: 'Cy' },
    builds: [],
    farms: {},
    ladder: {
      changed_at: null,
      entries: [entry('', 'Stranger', '', 99), entry(c!, 'Main', 'Invoker', 90), entry(b!, 'Bee', '', 80), entry(c!, 'Alt', '', 12)],
    },
  });
  const rows = within(screen.getByRole('complementary', { name: 'Leaderboard' })).getAllByRole('listitem');
  expect(rows.map(text)).toEqual(['1 Rank 1 C CyInvoker Level 90', '2 Rank 2 B BoMonk Level 80', '\u{2013} Unranked A AnnNo build yet']);
});

test('the league invite and a command can be copied', async () => {
  const { user } = await start('#home');
  await user.click(screen.getByRole('button', { name: 'Copy invite link' }));
  expect(await navigator.clipboard.readText()).toBe(LEAGUE_INVITE);
  await user.click(screen.getByRole('button', { name: 'Copy /build add' }));
  expect(await navigator.clipboard.readText()).toBe('/build add');
});

test('the setup popup explains linking an account and adding a build', async () => {
  const { user } = await start('#home');
  expect(screen.queryByRole('dialog', { hidden: true })).toBeNull();
  await user.click(screen.getByRole('button', { name: 'Get set up' }));
  const dialog = await screen.findByRole('dialog', { hidden: true });
  expect(dialog.querySelector('[data-slot="dialog-title"]')!.textContent).toBe('Get set up');
  const popup = within(dialog);
  expect(popup.getByText('Join the Discord', { selector: 'a' }).getAttribute('href')).toBe('https://discord.gg/bGWhgATDTe');
  await user.click(popup.getByLabelText('Copy /account link'));
  expect(await navigator.clipboard.readText()).toBe('/account link');
  await user.click(popup.getByLabelText('Copy /build add'));
  expect(await navigator.clipboard.readText()).toBe('/build add');
  await user.click(popup.getByText('Close'));
  await vi.waitFor(() => expect(screen.queryByRole('dialog', { hidden: true })).toBeNull());
});

test('each command tab shows its own animation, which can be paused', async () => {
  const { user } = await start('#home');
  const picture = () => within(screen.getByRole('tabpanel')).getByRole('img').getAttribute('src');
  expect(picture()).toBe('img/guide/builds.gif');
  for (const demo of DEMOS) {
    await user.click(screen.getByRole('tab', { name: demo.tab }));
    expect(picture()).toBe(`img/guide/${demo.id}.gif`);
    expect(screen.getByRole('tabpanel').textContent).toContain(demo.command);
  }
  await user.click(screen.getByRole('button', { name: 'Pause' }));
  expect(picture()).toBe('img/guide/farms.png');
  expect(screen.getByRole('button', { name: 'Play' })).toBeTruthy();
});

test('with less motion asked for, the demos start as still pictures', async () => {
  vi.stubGlobal('matchMedia', () => ({ matches: true }));
  await start('#home');
  expect(within(screen.getByRole('tabpanel')).getByRole('img').getAttribute('src')).toBe('img/guide/builds.png');
});

test('with nothing found it says how to add one', async () => {
  await start('#home', { ...fixture, found: [] });
  expect(finds().map(text)).toEqual(['None yet. Paste in #found-uniques.']);
});

test('while loading it says so', () => {
  history.replaceState(null, '', '/#home');
  vi.stubGlobal('fetch', () => new Promise(() => {}));
  render(App);
  expect(finds().map(text)).toEqual(['Loading\u{2026}']);
});

test('if the data fails, the page keeps its words and shows no finds', async () => {
  history.replaceState(null, '', '/#home');
  serve('nope', 503);
  render(App);
  await vi.waitFor(() => expect(document.body.dataset.state).toBe('error'));
  expect(within(main()).getByRole('heading', { level: 1 }).textContent).toBe('Quick start');
  expect(finds()).toHaveLength(0);
  expect(within(main()).queryByRole('alert')).toBeNull();
});

test('the countdown strip shows on every view', async () => {
  await start('#farms');
  expect(document.querySelectorAll('.strip')).toHaveLength(1);
});

test('the countdown ticks each second and then says it is live', async () => {
  vi.useFakeTimers();
  vi.setSystemTime(Date.UTC(2026, 11, 11, 20, 0, 0) - (86_400 + 2 * 3600 + 3 * 60 + 2) * 1000);
  render(LaunchStrip);
  const strip = () => text(document.querySelector('.strip')!);
  expect(strip()).toBe('1.0 launches in 1d 2h 3m 02s');
  await vi.advanceTimersByTimeAsync(1000);
  expect(strip()).toBe('1.0 launches in 1d 2h 3m 01s');
  await vi.advanceTimersByTimeAsync((86_400 + 2 * 3600 + 3 * 60 + 1) * 1000);
  expect(strip()).toBe('1.0 is live! Patch notes');
  expect(screen.getByRole('link', { name: 'Patch notes' }).getAttribute('rel')).toBe('noopener noreferrer');
  expect(vi.getTimerCount()).toBe(0);
}, 30_000); // steps through a day of one-second ticks
