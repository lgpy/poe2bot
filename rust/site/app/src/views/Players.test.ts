import { screen, waitFor, within } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import fixture from '../test/fixtures/data.json';
import { start, navTo } from '../test/start';
import { CLASS_COLORS } from '../ui/colors';

const A = 'p0000000001';
const B = 'p0000000002';
const FARMER = 'p0000000003';
const league = {
  ...fixture,
  players: { [A]: 'Zed', [B]: 'Amy', [FARMER]: 'Fay', nokey: 'No Key' },
  builds: [
    { player: A, name: 'Bonk', class: 'Warrior', ascendancy: 'Titan', link: null, added: '2026-01-01T00:00:00+00:00' },
    { player: A, name: 'Hex', class: 'Witch', ascendancy: 'Lich', link: null, added: '2026-01-02T00:00:00+00:00' },
    { player: A, name: 'Hex too', class: 'Witch', ascendancy: 'Lich', link: null },
  ],
  items: [
    { ...fixture.items[0], wanters: [{ player: A, remaining: 1, core: true }] },
    { ...fixture.items[1], wanters: [{ player: A, remaining: 2, core: false }] },
  ],
  farms: { Abyss: [FARMER] },
};

const main = () => screen.getByRole('main');
const cards = () => [...main().querySelectorAll<HTMLElement>('.pcard')];
const names = () => cards().map((c) => c.querySelector('.nm')!.textContent);
const text = (el: Element) => el.textContent!.replace(/\s+/g, ' ').trim();
// A stat line's items, one after another.
const stats = (el: Element) => [...el.querySelectorAll('.st li')].map(text).join(' ');
const search = () => screen.getByRole('searchbox', { name: 'Search' });

test('everyone is listed by name, farmers with no builds included', async () => {
  await start('#players', league);
  expect(names()).toEqual(['Amy', 'Fay', 'No Key', 'Zed']);
  expect(text(cards()[1]!)).toContain('No builds yet');
  expect(stats(cards()[1]!)).toBe('0 builds 0 build-enabling 0 nice to have 1 farm');
});

test('a card links to the player page, except without a proper key', async () => {
  await start('#players', league);
  expect(cards().map((c) => c.getAttribute('href'))).toEqual([
    `#player-${B}`,
    `#player-${FARMER}`,
    null,
    `#player-${A}`,
  ]);
  expect(cards()[2]!.tagName).toBe('DIV');
});

test('a card shows each class once, the counts, and the newest class colour', async () => {
  await start('#players', league);
  const zed = cards()[3]!;
  expect(zed.querySelector('.who span')!.textContent).toBe('Warrior \u{b7} Titan, Witch \u{b7} Lich');
  expect(stats(zed)).toBe('3 builds 1 build-enabling 1 nice to have 0 farms');
  expect(zed.style.getPropertyValue('--cc')).toBe(CLASS_COLORS.witch);
  expect(cards()[0]!.style.getPropertyValue('--cc')).toBe('var(--edge)');
});

test('the search narrows by name, and says when nothing matches', async () => {
  const { user } = await start('#players', league);
  await user.type(search(), ' am ');
  expect(names()).toEqual(['Amy']);
  await user.clear(search());
  await user.type(search(), 'qqq');
  expect(within(main()).getByText('No matches.')).toBeTruthy();
  expect(location.hash).toBe('#players');
});

test('the search keeps its text across views', async () => {
  const { user } = await start('#players', league);
  await user.type(search(), 'zed');
  await navTo(user, 'Farms');
  await waitFor(() => expect(screen.getByRole('heading', { level: 1 }).textContent).toBe('Farms'));
  await navTo(user, 'Players');
  await waitFor(() => expect(names()).toEqual(['Zed']));
  expect((search() as HTMLInputElement).value).toBe('zed');
});

test('with nobody at all it says how to join', async () => {
  await start('#players', { ...fixture, players: {}, builds: [], items: [], farms: {} });
  expect(within(main()).getByText('None yet. Use /build add.')).toBeTruthy();
});

test('a Discord picture shows, and only our own paths do', async () => {
  const picture = `img/avatars/${A}-0123456789.png`;
  await start('#players', { ...league, avatars: { [A]: picture, [B]: 'https://evil.example/a.png' } });
  const zed = cards()[3]!;
  expect(zed.querySelector('.ui-av img')!.getAttribute('src')).toBe(picture);
  expect(cards()[0]!.querySelector('img')).toBeNull();
});
