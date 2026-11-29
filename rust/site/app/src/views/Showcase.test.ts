import { screen, waitFor, within } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import fixture from '../test/fixtures/data.json';
import { start } from '../test/start';

const A = 'p0000000001';
const B = 'p0000000002';
const AT = '2026-11-20T12:00:00Z';
const bare = {
  item_class: 'Rings', rarity: 'magic', name: 'Plain Ring', base: 'Plain Ring', props: [], requires: '',
  requires_augmented: false, sockets: '', item_level: null, implicits: [], mods: [], flavour: '', corrupted: false,
};
const bow = {
  ...bare,
  item_class: 'Bows',
  rarity: 'rare',
  name: 'Sorrow Nock',
  base: 'Obliterator Bow',
  props: [
    { name: 'Quality', value: '+24%', augmented: true },
    { name: 'Attacks per Second', value: '1.10', augmented: false },
  ],
  requires: 'Level 78',
  sockets: 'S S',
  item_level: 80,
  implicits: [{ text: '20% increased Physical Damage', kind: 'implicit' }],
  mods: [
    { text: '+3 to Projectile Skills', kind: 'fractured', tier: 1 },
    { text: 'Increased Evasion', kind: 'desecrated' },
    { text: 'Rune of Power', kind: 'rune' },
  ],
  flavour: 'Line one\nLine two',
  corrupted: true,
};
const league = {
  ...fixture,
  players: { [A]: 'Zed', [B]: 'Amy' },
  builds: [{ player: A, name: 'x', class: 'Witch', ascendancy: 'Lich', link: null }],
  showcase: [
    { id: 2, player: A, source: 'crafted', note: 'wow', at: AT, slot: 'Weapon', image: 'img/items/headhunter.png', item: bow },
    { id: 1, player: B, source: 'dropped', note: '', at: '', slot: 'Ring', image: null, item: bare },
  ],
};

const main = () => screen.getByRole('main');
const cards = () => [...main().querySelectorAll<HTMLElement>('.tip')];
const names = () => cards().map((c) => c.querySelector('.nm')!.textContent);
const text = (el: Element) => el.textContent!.replace(/\s+/g, ' ').trim();
const search = () => screen.getByRole('searchbox', { name: 'Search' });
const radio = (group: string, name: string) => within(screen.getByRole('radiogroup', { name: group })).getByRole('radio', { name });
const select = async (user: Awaited<ReturnType<typeof start>>['user'], box: string, option: string) => {
  await user.click(screen.getByRole('combobox', { name: box }));
  await user.click(screen.getByRole('option', { name: option, hidden: true }));
};

test('each card leads with the poster, their class and when', async () => {
  await start('#showcase', league);
  expect(names()).toEqual(['Sorrow Nock', 'Plain Ring']);
  const [first, second] = cards();
  const day = new Date(AT).toLocaleDateString(undefined, { day: 'numeric', month: 'short' });
  expect(text(first!.querySelector('.psub')!)).toBe(`Lich \u{b7} crafted ${day}`);
  expect(text(second!.querySelector('.psub')!)).toBe('dropped');
  expect(within(first!).getByRole('link', { name: 'Zed' }).getAttribute('href')).toBe(`#player-${A}`);
  expect(first!.querySelector('.sigil img')!.getAttribute('src')).toBe('img/classes/witch.png');
  expect(second!.querySelector('.sigil')!.textContent!.trim()).toBe('A');
});

test('a card shows the item the way the game does', async () => {
  await start('#showcase', league);
  const card = cards()[0]!;
  expect(card.classList.contains('rare')).toBe(true);
  expect(card.querySelector('.bs')!.textContent).toBe('Obliterator Bow');
  expect([...card.querySelectorAll('.p')].map(text)).toEqual([
    'Bow',
    'Quality: +24%',
    'Attacks per Second: 1.10',
    'Requires: Level 78',
    'Item Level: 80 \u{b7} Sockets: S S',
  ]);
  expect([...card.querySelectorAll('b.aug')].map(text)).toEqual(['+24%']);
  expect([...card.querySelectorAll('.m')].map((m) => [m.className.split(' ')[1], m.querySelector('.t')?.textContent ?? ''])).toEqual([
    ['implicit', ''],
    ['fractured', 'T1 FRACTURED'],
    ['desecrated', 'DESECRATED'],
    ['rune', ''],
  ]);
  expect(card.querySelector('.fl')!.textContent).toBe('Line one\nLine two');
  expect(card.querySelector('.cr')!.textContent).toBe('Corrupted');
  expect(card.querySelector('.note')!.textContent).toBe('wow');
  expect(card.querySelectorAll('.sep')).toHaveLength(3);
});

test('a granted skill sits on its own, above the other modifiers', async () => {
  const staff = { ...bow, mods: [...bow.mods, { text: 'Grants Skill: Level 17 Enervating Nova', kind: 'explicit' }] };
  await start('#showcase', { ...league, showcase: [{ ...league.showcase[0]!, item: staff }] });
  const card = cards()[0]!;
  const grant = card.querySelector('.grant')!;
  expect(text(grant)).toBe('Grants Skill: Level 17 Enervating Nova');
  expect(card.querySelectorAll('.m')).toHaveLength(4);
  const firstExplicit = card.querySelector('.m.fractured')!;
  expect(grant.compareDocumentPosition(firstExplicit) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
});

test('an item with little to show has no empty blocks', async () => {
  await start('#showcase', league);
  const card = cards()[1]!;
  expect(card.querySelector('.bs')).toBeNull();
  expect(card.querySelectorAll('.sep, .note, .fl, .cr')).toHaveLength(0);
  expect(card.querySelector('.art .ph')).toBeTruthy();
});

test('the switches narrow by how it was got and by rarity', async () => {
  const { user } = await start('#showcase', league);
  await user.click(radio('How it was got', 'Dropped'));
  expect(names()).toEqual(['Plain Ring']);
  await user.click(radio('How it was got', 'All'));
  await user.click(radio('Rarity', 'Rare'));
  expect(names()).toEqual(['Sorrow Nock']);
  await user.click(radio('Rarity', 'Unique'));
  expect(within(main()).getByText('No matches.')).toBeTruthy();
});

test('the dropdowns offer only the slots and players on show', async () => {
  const { user } = await start('#showcase', league);
  await select(user, 'Slot', 'Ring');
  expect(names()).toEqual(['Plain Ring']);
  await select(user, 'Slot', 'All');
  await select(user, 'Player', 'Zed');
  expect(names()).toEqual(['Sorrow Nock']);
});

test('the search covers mods, notes and player names', async () => {
  const { user } = await start('#showcase', league);
  for (const [query, found] of [['evasion', 'Sorrow Nock'], ['physical', 'Sorrow Nock'], ['wow', 'Sorrow Nock'], ['amy', 'Plain Ring']] as const) {
    await user.clear(search());
    await user.type(search(), query);
    expect(names()).toEqual([found]);
  }
});

test('the filters keep their values across views', async () => {
  const { user } = await start('#showcase', league);
  await user.click(radio('Rarity', 'Magic'));
  await user.type(search(), 'ring');
  const nav = within(screen.getByRole('navigation', { name: 'Site' }));
  await user.click(nav.getByRole('link', { name: 'Farms' }));
  await waitFor(() => expect(screen.getByRole('heading', { level: 1 }).textContent).toBe('Farms'));
  await user.click(nav.getByRole('link', { name: 'Showcase' }));
  await waitFor(() => expect(names()).toEqual(['Plain Ring']));
  expect(radio('Rarity', 'Magic').getAttribute('aria-checked')).toBe('true');
  expect((search() as HTMLInputElement).value).toBe('ring');
});

test('with nothing showcased it says how to add something', async () => {
  await start('#showcase', { ...fixture, showcase: [] });
  expect(within(main()).getByText('None yet. Use /showcase add.')).toBeTruthy();
});
