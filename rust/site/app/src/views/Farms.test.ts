import { screen, waitFor, within } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import fixture from '../test/fixtures/data.json';
import { start } from '../test/start';

const main = () => screen.getByRole('main');
const rows = () => [...main().querySelectorAll<HTMLElement>('.mrow')];
const names = () => rows().map((r) => r.querySelector('b')!.textContent);

test('lists the farmed mechanics, most players first, with a meter each', async () => {
  await start('#farms');
  expect(names()).toEqual(['Abyss', 'Ritual', 'Expedition']);
  const abyss = within(main()).getByRole('meter', { name: 'Abyss' });
  expect(abyss.getAttribute('aria-valuenow')).toBe('2');
  expect(abyss.getAttribute('aria-valuemax')).toBe('2');
  expect(abyss.getAttribute('aria-valuetext')).toBe('2 players');
  const ritual = within(main()).getByRole('meter', { name: 'Ritual' });
  expect(ritual.getAttribute('aria-valuetext')).toBe('1 player');
  expect(rows()[1]!.querySelector('.mcount')!.textContent).toBe('1player');
});

test('mechanics nobody farms share one line, in the bot order', async () => {
  await start('#farms');
  expect(main().querySelector('.nobody')!.textContent).toBe(
    'Nobody yet: Breach, Delirium, Trial of the Sekhemas, Trial of Chaos, Vaal temple',
  );
});

test('each mechanic keeps its colour class and picture', async () => {
  await start('#farms');
  expect(rows().map((r) => r.className.split(' ').find((c) => c.startsWith('m-')))).toEqual([
    'm-abyss',
    'm-ritual',
    'm-expedition',
  ]);
  expect(rows()[0]!.querySelector('img')!.getAttribute('src')).toBe('img/mech/abyss.png');
});

test('farmers are listed by name, each linking to their page, outside the meter', async () => {
  const { user } = await start('#farms');
  const [first] = rows();
  const links = within(first!).getAllByRole('link');
  expect(links.map((a) => [a.textContent, a.getAttribute('href')])).toEqual([
    ['Lar Ping', '#player-p197187317c'],
    ['The Director', '#player-pd181d8b6a7'],
  ]);
  expect(first!.querySelector('.mname span')!.textContent).toBe('Lar Ping, The Director');
  expect(links.some((a) => a.closest('[role="meter"]'))).toBe(false);
  await user.click(links[0]!);
  await waitFor(() => expect(screen.getByRole('heading', { level: 1 }).textContent).toBe('Lar Ping'));
});

test('a farmer without a proper key is plain text', async () => {
  await start('#farms', { ...fixture, players: { nope: 'No Key' }, farms: { Abyss: ['nope', 'nope'] } });
  expect(rows()[0]!.querySelector('.mname span')!.textContent).toBe('No Key');
  expect(rows()[0]!.querySelector('a')).toBeNull();
});

test('with nobody farming, every mechanic is on the Nobody yet line', async () => {
  await start('#farms', { ...fixture, farms: {} });
  expect(rows()).toHaveLength(0);
  expect(main().querySelector('.nobody')!.textContent).toContain('Breach, Delirium, Ritual, Expedition, Abyss');
});

test('no mechanics at all says so', async () => {
  await start('#farms', { ...fixture, mechanics: [] });
  expect(within(main()).getByText('No mechanics listed.')).toBeTruthy();
});
