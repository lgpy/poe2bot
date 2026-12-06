import { screen, within } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import fixture from '../test/fixtures/data.json';
import { start } from '../test/start';

const A = 'p0000000001';
const league = {
  ...fixture,
  players: { [A]: 'Zed' },
  avatars: { [A]: 'img/avatars/zed.png' },
  ladder: {
    changed_at: '2026-11-20T12:00:00Z',
    entries: [
      { player: A, discord: 'zed_d', character: 'Hik_Poo', class: 'Monk', ascendancy: 'Martial Artist', level: 96 },
      { player: '', discord: null, character: '<img src=x>', class: 'Huntress', ascendancy: '', level: 92 },
    ],
  },
};

const main = () => screen.getByRole('main');
const rows = () => [...main().querySelectorAll<HTMLElement>('tbody tr')];
const cells = (r: HTMLElement) => [...r.querySelectorAll('td')].map((c) => c.textContent!.trim());

test('lists characters in the bot order with rank, Discord name, class and level', async () => {
  await start('#leaderboard', league);
  expect(rows().map(cells)).toEqual([
    ['1', 'Z zed_d', 'Hik_Poo', 'Martial Artist', '96'], // Z: the picture's stand-in, hidden from screen readers
    ['2', 'Not linked', '<img src=x>', 'Huntress', '92'],
  ]);
});

test('a linked player has their picture and a link to their page', async () => {
  await start('#leaderboard', league);
  expect(rows()[0]!.querySelector('.ui-av img')!.getAttribute('src')).toBe('img/avatars/zed.png');
  expect(within(rows()[0]!).getByRole('link', { name: 'zed_d' }).getAttribute('href')).toBe(`#player-${A}`);
  expect(within(rows()[1]!).queryByRole('link')).toBeNull();
});

test('says so while the ladder is empty, also for an older data file', async () => {
  await start('#leaderboard', { ...fixture, ladder: undefined });
  expect(within(main()).getByText('No characters on the ladder yet.')).toBeTruthy();
});
