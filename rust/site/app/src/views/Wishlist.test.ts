import { screen, waitFor, within } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import fixture from '../test/fixtures/data.json';
import { start, navTo } from '../test/start';

const A = 'p0000000001';
const B = 'p0000000002';
const [headhunter, flask, mageblood, charm] = fixture.items;
const want = (player: string, core: boolean, remaining = 1) => ({ player, core, remaining });
// Out of order on purpose: slot first, then the most wanted.
const league = {
  ...fixture,
  players: { [A]: 'Zed', [B]: 'Amy' },
  builds: [],
  items: [
    { ...charm, wanters: [want(B, false)] },
    { ...headhunter, wanters: [want(A, true)] },
    { ...flask, wanters: [want(A, false)] },
    { ...mageblood, wanters: [want(A, true, 2), want(B, false)] },
    { ...flask, name: 'Ring of Testing', slot: 'Ring', item_class: 'Ring', base: 'Gold Ring', wiki_url: null, image: null, core: true, wanters: [want(B, true)] },
  ],
};

type User = Awaited<ReturnType<typeof start>>['user'];

const main = () => screen.getByRole('main');
const text = (el: Element) => el.textContent!.replace(/\s+/g, ' ').trim();
const sections = () => [...main().querySelectorAll('h2')].map(text);
const subheads = () => [...main().querySelectorAll('h3')].map(text);
const cards = () => [...main().querySelectorAll('article .ui-name')].map(text);
const rows = () => [...main().querySelectorAll<HTMLElement>('.ntable tbody tr.item')];
const rowNames = () => rows().map((r) => text(r.querySelector('button')!));
const slotRows = () => [...main().querySelectorAll('.ntable tr.group th')].map(text);
const search = () => screen.getByRole('searchbox', { name: 'Search uniques or players' }) as HTMLInputElement;
const tier = (name: string) => screen.getByRole('radio', { name });
const slot = () => screen.getByRole('combobox', { name: 'Slot' });
const player = () => screen.getByRole('combobox', { name: 'Player' }) as HTMLInputElement;
const option = (name: string) => screen.getByRole('option', { name, hidden: true });
const dialog = () => screen.queryByRole('dialog', { hidden: true });
const openCard = async (user: User, name: string) => {
  await user.click(within(main()).getByRole('button', { name }));
  return await screen.findByRole('dialog', { name, hidden: true });
};

test('build-enabling cards sit above nice-to-have rows, with a section per slot in both', async () => {
  await start('#wanted', league);
  expect(sections()).toEqual(['Build-enabling \u{b7} 3', 'Nice to have \u{b7} 2']);
  expect(subheads()).toEqual(['Ring', 'Belt']);
  expect(cards()).toEqual(['Ring of Testing', 'Mageblood', 'Headhunter']);
  // The slot heading already says it, so the cards leave it out.
  expect(main().querySelector('article .slot')).toBeNull();
  expect(slotRows()).toEqual(['Flask', 'Charm']);
  expect(rowNames()).toEqual([flask!.name, charm!.name]);
  expect([...main().querySelectorAll('.ntable thead th')].map(text)).toEqual(['Unique', 'Wanted by']);
});

test('wanters link to their pages', async () => {
  await start('#wanted', {
    ...league,
    items: league.items.map((item) => item.name === charm!.name
      ? { ...item, wanters: [want(A, false, 2), want(B, false)] }
      : item),
  });
  const card = within(main()).getByRole('button', { name: 'Mageblood' }).closest('article')!;
  expect(text(card.querySelector('.who')!)).toBe('Wanted by Amy Zed \u{d7}2');
  expect(within(card).getByRole('link', { name: 'Amy' }).getAttribute('href')).toBe(`#player-${B}`);
  expect(card.getAttribute('role')).toBeNull();
  const names = rows()[1]!.querySelector<HTMLElement>('.w')!;
  expect(text(names)).toBe('Amy, Zed \u{d7}2');
  expect(within(names).getByRole('link', { name: 'Amy' }).getAttribute('href')).toBe(`#player-${B}`);
});

test('the tier switch shows one tier or both', async () => {
  const { user } = await start('#wanted', league);
  await user.click(tier('Build-enabling'));
  expect(sections()).toEqual(['Build-enabling \u{b7} 3']);
  await user.click(tier('Nice to have'));
  expect(sections()).toEqual(['Nice to have \u{b7} 2']);
  expect(tier('Nice to have').getAttribute('aria-checked')).toBe('true');
  await user.click(tier('All'));
  expect(sections()).toHaveLength(2);
});

test('the slot filter offers the slots in the bot order and narrows both tiers', async () => {
  const { user } = await start('#wanted', league);
  await user.click(slot());
  expect(screen.getAllByRole('option', { hidden: true }).map(text)).toEqual(['All', 'Ring', 'Belt', 'Flask', 'Charm'].sort((a, b) => {
    const order = ['All', ...fixture.slot_order];
    return order.indexOf(a) - order.indexOf(b);
  }));
  await user.click(option('Ring'));
  expect(cards()).toEqual(['Ring of Testing']);
  expect(within(main()).getByText('No matches.')).toBeTruthy();
});

test('the player filter lists everyone with a wish or a build, and can be typed in', async () => {
  const { user } = await start('#wanted', league);
  expect(player().value).toBe('All');
  await user.click(player());
  expect(screen.getAllByRole('option', { hidden: true }).map(text)).toEqual(['All', 'Amy', 'Zed']);
  await user.clear(player());
  await user.type(player(), 'ze');
  // Options that don't match stay in the page, marked hidden.
  const matches = () => screen.getAllByRole('option', { hidden: true }).filter((o) => !o.hidden);
  await waitFor(() => expect(matches().map(text)).toEqual(['Zed']));
  await user.keyboard('{ArrowDown}{Enter}');
  expect(player().value).toBe('Zed');
  expect(cards()).toEqual(['Mageblood', 'Headhunter']);
  expect(rowNames()).toEqual([flask!.name]);
  await user.click(player());
  await user.click(option('All'));
  expect(cards()).toHaveLength(3);
});

test('the top bar search matches item, base, class and player names', async () => {
  const { user } = await start('#wanted', league);
  await user.type(search(), 'amy');
  expect(cards()).toEqual(['Ring of Testing', 'Mageblood']);
  expect(rowNames()).toEqual([charm!.name]);
  await user.clear(search());
  await user.type(search(), 'gold ring');
  expect(cards()).toEqual(['Ring of Testing']);
  await user.clear(search());
  await user.type(search(), 'qqq');
  expect(within(main()).getAllByText('No matches.')).toHaveLength(2);
  expect(sections()).toEqual(['Build-enabling \u{b7} 0', 'Nice to have \u{b7} 0']);
});

test('every filter keeps its value across views', async () => {
  const { user } = await start('#wanted', league);
  await user.click(tier('Build-enabling'));
  await user.click(slot());
  await user.click(option('Belt'));
  await user.click(player());
  await user.click(option('Zed'));
  await navTo(user, 'Farms');
  await waitFor(() => expect(screen.getByRole('heading', { level: 1 }).textContent).toBe('Farms'));
  await navTo(user, 'Wishlist');
  await waitFor(() => expect(cards()).toEqual(['Mageblood', 'Headhunter']));
  expect(tier('Build-enabling').getAttribute('aria-checked')).toBe('true');
  expect(slot().textContent).toContain('Belt');
  expect(player().value).toBe('Zed');
});

test('a name that matches no player says so', async () => {
  const { user } = await start('#wanted', league);
  await user.click(player());
  await user.clear(player());
  await user.type(player(), 'qqq');
  await waitFor(() => expect(screen.getByText('No player matches that.')).toBeTruthy());
  expect(cards()).toHaveLength(3);
});

test('with an empty wishlist each tier says so', async () => {
  await start('#wanted', { ...fixture, items: [] });
  expect(within(main()).getByText('None yet.')).toBeTruthy();
  expect(within(main()).getByText('None yet. Use /build add.')).toBeTruthy();
});

test('a card opens its details: who wants it, how many and how much', async () => {
  const { user } = await start('#wanted', league);
  const drawer = await openCard(user, 'Mageblood');
  expect(drawer.getAttribute('aria-modal')).toBe('true');
  expect([...drawer.querySelectorAll('dt, dd')].map(text)).toEqual(['Base', mageblood!.base, 'Class', mageblood!.item_class, 'Slot', 'Belt']);
  expect([...drawer.querySelectorAll('tbody tr')].map((r) => [...r.querySelectorAll('td')].map(text))).toEqual([
    ['Zed', '2', 'Build-enabling'],
    ['Amy', '1', 'Nice to have'],
  ]);
  expect(drawer.querySelector('img')!.getAttribute('alt')).toBe('Mageblood');
  const wiki = within(drawer).getByRole('link', { name: /^Open on poe2wiki\.net/, hidden: true });
  expect(wiki.getAttribute('rel')).toBe('noopener noreferrer');
  await waitFor(() => expect(document.activeElement).toBe(within(drawer).getByRole('button', { name: 'Close', hidden: true })));
});

test('an item with no picture or wiki page still opens', async () => {
  const { user } = await start('#wanted', league);
  const drawer = await openCard(user, 'Ring of Testing');
  expect(drawer.querySelector('.hero .blank')).toBeTruthy();
  expect(within(drawer).queryByRole('link', { name: /^Open on poe2wiki\.net/, hidden: true })).toBeNull();
});

test('Escape and Close shut the drawer, and focus goes back to the card', async () => {
  const { user } = await start('#wanted', league);
  const opener = () => within(main()).getByRole('button', { name: 'Mageblood' });
  await openCard(user, 'Mageblood');
  await user.keyboard('{Escape}');
  await waitFor(() => expect(dialog()).toBeNull());
  expect(document.activeElement).toBe(opener());
  const drawer = await openCard(user, 'Mageblood');
  await user.click(within(drawer).getByRole('button', { name: 'Close', hidden: true }));
  await waitFor(() => expect(dialog()).toBeNull());
  expect(document.activeElement).toBe(opener());
});

test('"/" does nothing while the drawer is open', async () => {
  const { user } = await start('#wanted', league);
  await openCard(user, 'Mageblood');
  await user.keyboard('/');
  expect(document.activeElement).not.toBe(search());
  expect(document.body.classList.contains('search-open')).toBe(false);
});

test('following a player link in the drawer closes it and lands on their heading', async () => {
  const { user } = await start('#wanted', league);
  const drawer = await openCard(user, 'Mageblood');
  await user.click(within(drawer).getByRole('link', { name: 'Amy', hidden: true }));
  await waitFor(() => expect(dialog()).toBeNull());
  await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('heading', { level: 1, name: 'Amy' })));
});

test('a link to the page already showing closes the drawer and focuses its heading', async () => {
  const { user } = await start(`#player-${B}`, league);
  const drawer = await openCard(user, 'Mageblood');
  await user.click(within(drawer).getByRole('link', { name: 'Amy', hidden: true }));
  await waitFor(() => expect(dialog()).toBeNull());
  await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('heading', { level: 1, name: 'Amy' })));
});

test('changing view closes the drawer', async () => {
  const { user } = await start('#wanted', league);
  await openCard(user, 'Mageblood');
  location.hash = '#farms';
  await waitFor(() => expect(dialog()).toBeNull());
  await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('heading', { level: 1, name: 'Farms' })));
});
