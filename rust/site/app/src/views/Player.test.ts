import { screen, waitFor, within } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import fixture from '../test/fixtures/data.json';
import { start } from '../test/start';

const A = 'p0000000001';
const B = 'p0000000002';
const [headhunter, flask, mageblood, charm] = fixture.items;
const league = {
  ...fixture,
  players: { [A]: 'Zed', [B]: 'Amy' },
  builds: [
    { player: A, name: 'Zap', class: 'Witch', ascendancy: 'Lich', link: 'https://pobb.in/abc' },
    { player: A, name: 'Bonk', class: 'Warrior', ascendancy: '', link: null },
  ],
  // Out of slot order on purpose: Belt comes before Flask and Charm.
  items: [
    { ...charm, wanters: [{ player: A, remaining: 1, core: false }] },
    { ...mageblood, wanters: [{ player: A, remaining: 2, core: true }, { player: B, remaining: 1, core: false }] },
    { ...flask, wanters: [{ player: A, remaining: 1, core: false }] },
    { ...headhunter, wanters: [{ player: A, remaining: 1, core: true }] },
  ],
  farms: { Abyss: [A], Breach: [A] },
};

const main = () => screen.getByRole('main');
const text = (el: Element) => el.textContent!.replace(/\s+/g, ' ').trim();
const headings = () => [...main().querySelectorAll('h2')].map(text);
const itemCards = () => [...main().querySelectorAll<HTMLElement>('article')];
const rows = (kind: string) => [...main().querySelectorAll<HTMLElement>(`.${kind} tbody tr`)];

test('the header names the player, their classes and counts', async () => {
  await start(`#player-${A}`, league);
  const header = main().querySelector('header')!;
  expect(within(header).getByRole('heading', { level: 1 }).textContent).toBe('Zed');
  expect(header.querySelector('.pcls')!.textContent).toBe('Warrior, Witch \u{b7} Lich');
  expect(text(header.querySelector('.counts')!)).toBe('2 builds 2 build-enabling 2 nice to have 2 farms');
  expect(header.querySelector('.sigil img')!.getAttribute('src')).toBe('img/classes/warrior.png');
  expect(within(main()).getByRole('link', { name: '\u{2190} All players' }).getAttribute('href')).toBe('#players');
});

test('the sections carry their counts', async () => {
  await start(`#player-${A}`, league);
  expect(headings()).toEqual([
    'Builds \u{b7} 2',
    'Still needs: build-enabling \u{b7} 2',
    'Still needs: nice to have \u{b7} 2',
    'Farming \u{b7} 2',
  ]);
});

test('builds are listed by name and keep their class colour', async () => {
  await start(`#player-${A}`, league);
  expect(rows('ptable').map((r) => r.querySelector('td')!.textContent)).toEqual(['Bonk', 'Zap']);
  expect(rows('ptable')[1]!.querySelector('.cell')!.classList.contains('cc-witch')).toBe(true);
  expect(rows('ptable')[1]!.querySelector('a')!.getAttribute('href')).toBe('https://pobb.in/abc');
});

test('build-enabling items are cards in slot order, with every wanter linked', async () => {
  await start(`#player-${A}`, league);
  expect(itemCards().map((c) => c.querySelector('.iname')!.textContent)).toEqual(['Headhunter', 'Mageblood']);
  const card = itemCards()[1]!;
  expect(card.querySelector('.ibase')!.textContent).toBe('Utility Belt \u{b7} Belt');
  expect(text(card.querySelector('.who')!)).toBe('Wanted by Amy, Zed \u{d7}2');
  expect(within(card).getByRole('link', { name: 'Amy' }).getAttribute('href')).toBe(`#player-${B}`);
  expect(within(card).getByRole('button', { name: 'Mageblood' }).closest('a')).toBeNull();
  expect(card.getAttribute('role')).toBeNull();
});

test('nice-to-have items are rows in slot order', async () => {
  await start(`#player-${A}`, league);
  expect(rows('ntable').map((r) => [...r.querySelectorAll('td')].map(text))).toEqual([
    [flask!.name, 'Flask', 'Zed'],
    [charm!.name, 'Charm', 'Zed'],
  ]);
  expect(rows('ntable')[0]!.querySelector('button')!.textContent).toBe(flask!.name);
});

test('farms are listed in the bot order with their pictures', async () => {
  await start(`#player-${A}`, league);
  const mechs = [...main().querySelectorAll('.mech')];
  expect(mechs.map(text)).toEqual(['Breach', 'Abyss']);
  expect(mechs[0]!.querySelector('img')!.getAttribute('src')).toBe('img/mech/breach.png');
});

test('a player with nothing yet gets a line under each heading', async () => {
  await start(`#player-${B}`, { ...league, items: [] });
  for (const line of [
    'No builds registered.',
    'No build-enabling uniques needed.',
    'Nothing nice to have on the list.',
    'Not farming anything listed.',
  ]) {
    expect(within(main()).getByText(line)).toBeTruthy();
  }
  expect(main().querySelector('header .sigil')).toBeNull();
});

test('following a wanter moves to their page and its heading', async () => {
  const { user } = await start(`#player-${A}`, league);
  await user.click(within(itemCards()[1]!).getByRole('link', { name: 'Amy' }));
  await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('heading', { level: 1, name: 'Amy' })));
});

test('an unknown key says the player is not found, with a way back', async () => {
  await start('#player-p9999999999', league);
  const alert = within(main()).getByRole('alert');
  expect(text(alert)).toBe('Player not foundNobody on the board has this link any more. See all players.');
  expect(within(alert).getByRole('link', { name: 'See all players' }).getAttribute('href')).toBe('#players');
  await waitFor(() => expect(document.title).toBe('Player not found \u{b7} Fat Ark League Board'));
});

test('a key that is not a proper player key is not found, even if data names it', async () => {
  await start('#player-nokey', { ...league, players: { nokey: 'No Key' } });
  expect(within(main()).getByRole('alert').textContent).toContain('Player not found');
});

test('pressing a row anywhere opens the item; closing it comes back to the row', async () => {
  const { user } = await start(`#player-${A}`, league);
  const row = rows('ntable')[0]!;
  await user.click(row.querySelector('td.s')!);
  const drawer = await screen.findByRole('dialog', { name: flask!.name, hidden: true });
  await user.click(within(drawer).getByRole('button', { name: 'Close', hidden: true }));
  await waitFor(() => expect(document.activeElement).toBe(row.querySelector('button')));
});
