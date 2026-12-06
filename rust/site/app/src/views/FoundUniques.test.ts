import { screen, waitFor, within } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import fixture from '../test/fixtures/data.json';
import { start, navTo } from '../test/start';

const A = 'p0000000001';
const B = 'p0000000002';
const wiki = 'https://www.poe2wiki.net/wiki/Headhunter';
const AT = '2026-11-20T12:00:00Z';
const league = {
  ...fixture,
  players: { [A]: 'Zed', [B]: 'Amy' },
  found: [
    { player: A, name: 'Headhunter', wiki_url: wiki, image: 'img/items/headhunter.png', at: AT },
    { player: B, name: 'Mageblood', wiki_url: null, image: null, at: 'not a date' },
    { player: A, name: 'Temporalis', wiki_url: null, image: null, at: AT },
    // The same find twice, from somebody who has since left.
    { player: 'p0000000009', name: 'Voices', wiki_url: null, image: null, at: AT },
  ],
};

const main = () => screen.getByRole('main');
const rows = () => [...main().querySelectorAll<HTMLElement>('tbody tr')];
// What a cell says aloud: a picture's stand-in letter is hidden from screen readers.
const spoken = (el: Element) => {
  const copy = el.cloneNode(true) as Element;
  copy.querySelectorAll('[aria-hidden="true"]').forEach((n) => n.remove());
  return copy.textContent!.trim();
};
const column = (n: number) => rows().map((r) => spoken(r.querySelectorAll('td')[n]!));
const search = () => screen.getByRole('searchbox', { name: 'Search' });
const filter = () => screen.getByRole('combobox', { name: 'Player' });
const options = () => screen.getAllByRole('option', { hidden: true });

test('lists every find in the bot order, with its finder and date', async () => {
  await start('#found-all', league);
  expect(column(0)).toEqual(['Headhunter', 'Mageblood', 'Temporalis', 'Voices']);
  expect(column(1)).toEqual(['Zed', 'Amy', 'Zed', '(left server)']);
  const date = new Date(AT).toLocaleString(undefined, { day: 'numeric', month: 'short', year: 'numeric', hour: '2-digit', minute: '2-digit' });
  expect(column(2)).toEqual([date, '', date, date]);
  const time = rows()[0]!.querySelector('time')!;
  expect(time.getAttribute('datetime')).toBe(new Date(AT).toISOString());
  expect(time.getAttribute('title')).toBe(new Date(AT).toLocaleString());
});

test('a row shows its finder’s picture and the class they were on at the time', async () => {
  const build = (player: string, cls: string, added: string) => ({ player, name: cls, class: cls, ascendancy: '', link: null, added });
  await start('#found-all', {
    ...league,
    avatars: { [A]: 'img/avatars/zed.png' },
    builds: [build(A, 'Monk', '2026-11-25T00:00:00Z'), build(A, 'Witch', '2026-11-01T00:00:00Z'), build(B, 'Warrior', '2026-11-25T00:00:00Z')],
  });
  expect(rows()[0]!.querySelector('.ui-av img')!.getAttribute('src')).toBe('img/avatars/zed.png');
  expect(rows()[1]!.querySelector('.ui-av img')).toBeNull();
  // Zed's find predates the Monk; Amy's has no readable time; the last finder has no builds.
  expect(rows().map((r) => r.className.match(/cc-[a-z]+/)?.[0] ?? '')).toEqual(['cc-witch', 'cc-warrior', 'cc-witch', '']);
});

test('finders link to their page and wiki names to the wiki, safely', async () => {
  await start('#found-all', league);
  expect(within(rows()[1]!).getByRole('link', { name: 'Amy' }).getAttribute('href')).toBe(`#player-${B}`);
  const link = within(rows()[0]!).getByRole('link', { name: 'Headhunter' });
  expect(link.getAttribute('href')).toBe(wiki);
  expect(link.getAttribute('rel')).toBe('noopener noreferrer');
  expect(within(rows()[1]!).queryByRole('link', { name: 'Mageblood' })).toBeNull();
  expect(rows()[0]!.querySelector('img')!.getAttribute('src')).toBe('img/items/headhunter.png');
});

test('the player filter lists whoever found most first, with counts, and narrows the list', async () => {
  const { user } = await start('#found-all', league);
  await user.click(filter());
  expect(options().map((o) => o.textContent!.trim())).toEqual(['All', 'Zed (2)', '(left server) (1)', 'Amy (1)']);
  await user.click(screen.getByRole('option', { name: 'Zed (2)', hidden: true }));
  expect(column(0)).toEqual(['Headhunter', 'Temporalis']);
});

test('the search matches unique and player names, together with the filter', async () => {
  const { user } = await start('#found-all', league);
  await user.type(search(), ' amy ');
  expect(column(0)).toEqual(['Mageblood']);
  await user.clear(search());
  await user.type(search(), 'blood');
  await user.click(filter());
  await user.click(screen.getByRole('option', { name: 'Zed (2)', hidden: true }));
  expect(within(main()).getByText('No matches.')).toBeTruthy();
  expect(location.hash).toBe('#found-all');
});

test('both filters keep their values across views', async () => {
  const { user } = await start('#found-all', league);
  await user.type(search(), 'head');
  await user.click(filter());
  await user.click(screen.getByRole('option', { name: 'Zed (2)', hidden: true }));
  await navTo(user, 'Players');
  await waitFor(() => expect(screen.getByRole('heading', { level: 1 }).textContent).toBe('Players'));
  expect((search() as HTMLInputElement).value).toBe('');
  await navTo(user, 'Found uniques');
  await waitFor(() => expect(column(0)).toEqual(['Headhunter']));
  expect((search() as HTMLInputElement).value).toBe('head');
  expect(filter().textContent).toContain('Zed (2)');
});

test('with nothing found it says how to add one', async () => {
  await start('#found-all', { ...fixture, found: [] });
  expect(
    within(main()).getByText('None yet. Paste in #found-uniques.'),
  ).toBeTruthy();
  expect(rows()).toHaveLength(0);
});
