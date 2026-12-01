import { expect, test } from 'vitest';
import type { LeagueData, Ranked } from './data';
import { whisperTarget, whisperText } from './whisper';

const ranked = (id: string, character: string, level: number): Ranked => ({
  id, discord: '', character, cls: '', asc: '', level,
});
const data = {
  ladder: [ranked('', 'Stranger', 99), ranked('a', 'LowAlt', 40), ranked('a', 'MainGuy', 92), ranked('b', 'Other', 80)],
} as LeagueData;

test('the whisper goes to the poster\u{2019}s highest-level character', () => {
  expect(whisperTarget(data, 'a')).toBe('MainGuy');
  expect(whisperTarget(data, 'b')).toBe('Other');
});

test('no whisper for players without a character on the ladder', () => {
  expect(whisperTarget(data, 'c')).toBe('');
  expect(whisperTarget(data, '')).toBe('');
});

test('the whisper is just the name, ready to type after', () => {
  expect(whisperText('MainGuy')).toBe('@MainGuy ');
});
