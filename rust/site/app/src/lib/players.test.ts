import { expect, test } from 'vitest';
import { classAt } from './classes';
import type { Build, LeagueData } from './data';
import { currentBuild } from './players';

const build = (cls: string, added: number, playing = false): Build => ({
  id: 'a', p: 'A', name: cls, cls, asc: '', link: null, added, playing,
});

test('the picked build wins over the newest, which wins without a pick', () => {
  expect(currentBuild([build('Monk', 1), build('Witch', 2)])?.cls).toBe('Witch');
  expect(currentBuild([build('Monk', 1, true), build('Witch', 2)])?.cls).toBe('Monk');
});

test('the pick sets the class now, not in the past', () => {
  const data = { builds: [build('Monk', 1, true), build('Witch', 2)] } as LeagueData;
  expect(classAt(data, 'a', null)).toBe('Monk');
  expect(classAt(data, 'a', 3)).toBe('Witch');
});
