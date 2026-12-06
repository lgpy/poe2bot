import { screen, waitFor, within } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import fixture from '../test/fixtures/data.json';
import { start, navTo } from '../test/start';
import { CLASS_COLORS } from '../ui/colors';

const main = () => screen.getByRole('main');
const meterRows = () => [...main().querySelectorAll<HTMLElement>('.mrow')];
const tableRows = () => [...main().querySelectorAll<HTMLElement>('tbody tr')];
// What each cell says aloud: a picture's stand-in letter is hidden from screen readers.
const spoken = (el: Element) => {
  const copy = el.cloneNode(true) as Element;
  copy.querySelectorAll('[aria-hidden="true"]').forEach((n) => n.remove());
  return copy.textContent!.trim();
};
const cells = () => tableRows().map((r) => [...r.querySelectorAll('td')].map(spoken));
const filter = () => screen.getByRole('combobox', { name: 'Class' });

const A = 'p0000000001';
const B = 'p0000000002';
const league = {
  ...fixture,
  players: { [A]: 'Zed', [B]: 'Amy' },
  builds: [
    { player: A, name: 'Bonk', class: 'Warrior', ascendancy: 'Titan', link: 'https://pobb.in/abc' },
    { player: A, name: 'Hex', class: 'Witch', ascendancy: '', link: 'https://evil.example/x' },
    { player: B, name: 'Zap', class: 'Witch', ascendancy: 'Lich', link: null },
    { player: B, name: 'Mystery', class: 'Necromancer', ascendancy: '', link: null },
  ],
};

async function choose(user: Awaited<ReturnType<typeof start>>['user'], option: string) {
  await user.click(filter());
  await user.click(screen.getByRole('option', { name: option, hidden: true }));
}

test('class popularity: most played first, with ascendancies, counts and colours', async () => {
  await start('#builds', league);
  expect(meterRows().map((r) => r.querySelector('b')!.textContent)).toEqual(['Witch', 'Unknown class', 'Warrior']);
  const [witch, unknown] = meterRows();
  expect(witch!.querySelector('.mname span')!.textContent).toBe('Lich, No ascendancy yet');
  expect(witch!.classList.contains('cc-witch')).toBe(true);
  expect(unknown!.className).not.toContain('cc-');
  const meter = within(main()).getByRole('meter', { name: 'Witch' });
  expect(meter.getAttribute('aria-valuetext')).toBe('2 builds');
  expect(main().querySelector('.nobody')!.textContent).toBe(
    'Nobody yet: Druid, Duelist, Huntress, Mercenary, Monk, Ranger, Shadow, Sorceress',
  );
});

test('each class has its picture, and a letter where there is none', async () => {
  await start('#builds', league);
  const [witch, unknown] = meterRows();
  expect(witch!.querySelector('.sigil img')!.getAttribute('src')).toBe('img/classes/witch.png');
  expect(witch!.querySelector('.sigil')!.textContent!.trim()).toBe('W');
  expect(unknown!.querySelector('.sigil img')).toBeNull();
  expect(unknown!.querySelector('.sigil')!.textContent!.trim()).toBe('?');
});

test('who plays what: by player then build, with ascendancy colours and safe links', async () => {
  await start('#builds', league);
  expect(cells()).toEqual([
    ['Amy', 'Mystery', 'Necromancer \u{b7} No ascendancy yet', 'None'],
    ['Amy', 'Zap', 'Lich', 'None'],
    ['Zed', 'Bonk', 'Titan', 'Open build Bonk'],
    ['Zed', 'Hex', 'Witch \u{b7} No ascendancy yet', 'None'],
  ]);
  expect(tableRows()[1]!.querySelector<HTMLElement>('.ct')!.style.getPropertyValue('--cc')).toBe(CLASS_COLORS.witch);
  expect(within(tableRows()[0]!).getByRole('link', { name: 'Amy' }).getAttribute('href')).toBe(`#player-${B}`);
  const link = within(main()).getByRole('link', { name: /^Open ?build Bonk$/ });
  expect(link.getAttribute('href')).toBe('https://pobb.in/abc');
  expect(link.getAttribute('rel')).toBe('noopener noreferrer');
});

test('the class filter narrows the table, not the popularity bars', async () => {
  const { user } = await start('#builds', league);
  await choose(user, 'Witch');
  expect(cells().map((c) => c[1])).toEqual(['Zap', 'Hex']);
  expect(meterRows()).toHaveLength(3);
  expect(filter().textContent).toContain('Witch');
  await choose(user, 'All');
  expect(tableRows()).toHaveLength(4);
});

test('the filter offers All and every class', async () => {
  const { user } = await start('#builds');
  await user.click(filter());
  expect(screen.getAllByRole('option', { hidden: true }).map((o) => o.textContent!.trim())).toEqual([
    'All',
    ...fixture.classes.map((c) => c.name),
  ]);
});

test('a class nobody plays says so', async () => {
  const { user } = await start('#builds', league);
  await choose(user, 'Monk');
  expect(within(main()).getByText('No Monk builds yet.')).toBeTruthy();
  expect(tableRows()).toHaveLength(0);
});

test('the filter keeps its value across views', async () => {
  const { user } = await start('#builds', league);
  await choose(user, 'Warrior');
  await navTo(user, 'Farms');
  await waitFor(() => expect(screen.getByRole('heading', { level: 1 }).textContent).toBe('Farms'));
  await navTo(user, 'Builds');
  await waitFor(() => expect(screen.getByRole('heading', { level: 1 }).textContent).toBe('Builds'));
  expect(filter().textContent).toContain('Warrior');
  expect(cells().map((c) => c[1])).toEqual(['Bonk']);
});

test('"/" is left alone while the filter has focus', async () => {
  const { user } = await start('#builds', league);
  filter().focus();
  await user.keyboard('/');
  expect(document.activeElement).toBe(filter());
});

test('no builds at all says how to add one', async () => {
  await start('#builds', { ...fixture, builds: [] });
  expect(within(main()).getByText('None yet. Use /build add.')).toBeTruthy();
  expect(main().querySelector('.help')!.textContent).toContain('Add with');
  expect(meterRows()).toHaveLength(0);
});

test('two builds with the same name both show', async () => {
  await start('#builds', { ...league, builds: [league.builds[0], league.builds[0]] });
  expect(tableRows()).toHaveLength(2);
});
