import { render, screen, within } from '@testing-library/svelte';
import { afterEach, expect, test, vi } from 'vitest';
import LaunchStrip from '../components/LaunchStrip.svelte';
import fixture from '../test/fixtures/data.json';
import { serve, start } from '../test/start';
import App from '../App.svelte';

const main = () => screen.getByRole('main');
const text = (el: Element) => el.textContent!.replace(/\s+/g, ' ').trim();
const stats = () => [...main().querySelectorAll('.stat')].map((s) => [s.querySelector('b')!.textContent, s.querySelector('span')!.textContent]);
const finds = () => [...main().querySelectorAll('.latest li')];

afterEach(() => void vi.useRealTimers());

test('the league stats are counted here', async () => {
  await start('#home');
  expect(stats()).toEqual([
    [String(fixture.items.filter((i) => i.core).length), 'core'],
    [String(fixture.items.filter((i) => !i.core).length), 'nice'],
    [String(new Set([...fixture.items.flatMap((i) => i.wanters.map((w) => w.player)), ...fixture.builds.map((b) => b.player)]).size), 'players'],
    [String(fixture.builds.length), 'builds'],
    [String(fixture.showcase.length), 'showcased'],
  ]);
});

test('latest finds shows the newest four, each linking its finder', async () => {
  const found = Array.from({ length: 6 }, (_, i) => ({ ...fixture.found[0]!, name: `Find ${i}` }));
  await start('#home', { ...fixture, found });
  expect(finds().map((li) => li.querySelector('.fn')!.textContent)).toEqual(['Find 0', 'Find 1', 'Find 2', 'Find 3']);
  expect(finds()[0]!.querySelector('a.plink')!.getAttribute('href')).toBe(`#player-${found[0]!.player}`);
});

test('the steps and buttons lead where they say, with no Discord button yet', async () => {
  await start('#home');
  const links = within(main()).getAllByRole('link').map((a) => [text(a), a.getAttribute('href')]);
  expect(links).toEqual(
    expect.arrayContaining([
      ['New Player', '#guide'],
      ['Wishlist', '#wanted'],
      ['Beginner', '#guide-builds'],
      ['League', '#builds'],
      ['Gear', '#guide-gear'],
      ['Tips', '#guide-tips'],
      ['Players', '#players'],
    ]),
  );
  expect(screen.queryByText('Discord')).toBeNull();
  expect(screen.queryByText('Join us on Discord')).toBeNull();
});

test('with nothing found it says how to add one', async () => {
  await start('#home', { ...fixture, found: [] });
  expect(finds().map(text)).toEqual(['None yet. Paste in #found-uniques.']);
});

test('while loading it shows no counts', () => {
  history.replaceState(null, '', '/#home');
  vi.stubGlobal('fetch', () => new Promise(() => {}));
  render(App);
  expect(stats()).toEqual([]);
  expect(finds().map(text)).toEqual(['Loading\u{2026}']);
});

test('if the data fails, the page keeps its words and shows no counts or finds', async () => {
  history.replaceState(null, '', '/#home');
  serve('nope', 503);
  render(App);
  await vi.waitFor(() => expect(document.body.dataset.state).toBe('error'));
  expect(within(main()).getByRole('heading', { level: 1 }).textContent).toBe('Fat Ark');
  expect(stats()).toEqual([]);
  expect(finds()).toHaveLength(0);
  expect(within(main()).queryByRole('alert')).toBeNull();
});

test('the countdown strip shows on every view', async () => {
  await start('#farms');
  expect(document.querySelectorAll('.launch')).toHaveLength(1);
});

test('the countdown ticks each second and then says it is live', async () => {
  vi.useFakeTimers();
  vi.setSystemTime(Date.UTC(2026, 11, 11, 20, 0, 0) - (86_400 + 2 * 3600 + 3 * 60 + 2) * 1000);
  render(LaunchStrip);
  const strip = () => text(document.querySelector('.launch')!);
  expect(strip()).toBe('1.0 launches in 1d 2h 3m 02s');
  await vi.advanceTimersByTimeAsync(1000);
  expect(strip()).toBe('1.0 launches in 1d 2h 3m 01s');
  await vi.advanceTimersByTimeAsync((86_400 + 2 * 3600 + 3 * 60 + 1) * 1000);
  expect(strip()).toBe('1.0 is live! Patch notes');
  expect(screen.getByRole('link', { name: 'Patch notes' }).getAttribute('rel')).toBe('noopener noreferrer');
  expect(vi.getTimerCount()).toBe(0);
});
