import { expect, test } from 'vitest';
import { parseRoute } from './route.svelte';

test.each([
  ['', 'home', null, null, null],
  ['#home', 'home', null, null, null],
  ['#nonsense', 'home', null, null, null],
  ['#guide', 'guide', null, null, null],
  ['#guide-builds', 'guide', null, null, 'builds'],
  ['#guide-gear', 'guide', null, null, 'gear'],
  ['#guide-tips', 'guide', null, null, 'tips'],
  ['#guide-nope', 'home', null, null, null],
  ['#resources', 'resources', null, null, null],
  ['#wanted', 'board', 'wanted', null, null],
  ['#builds', 'board', 'builds', null, null],
  ['#farms', 'board', 'farms', null, null],
  ['#players', 'board', 'players', null, null],
  ['#showcase', 'board', 'showcase', null, null],
  ['#found-all', 'board', 'found-all', null, null],
  ['#leaderboard', 'board', 'leaderboard', null, null],
  ['#player-p3fa9c1d2e4', 'board', 'players', 'p3fa9c1d2e4', null],
  ['#player-', 'board', 'players', '', null],
])('%o', (hash, page, tab, player, guidePart) => {
  expect(parseRoute(hash)).toEqual({ page, tab, player, guidePart });
});
