import { describe, expect, test } from 'vitest';
import fixture from '../test/fixtures/data.json';
import { LEFT, load, nameOf, playerHref, safeBuildUrl, safePath, safeUrl, type DataJson } from './data';
import { relTime } from './text';

const typed: DataJson = fixture;

describe('load', () => {
  test('reads a real data.json', () => {
    const data = load(typed);
    expect(data.items).toHaveLength(fixture.items.length);
    expect(data.builds).toHaveLength(fixture.builds.length);
    expect(data.found).toHaveLength(fixture.found.length);
    expect(data.showcase).toHaveLength(fixture.showcase.length);
    expect([...data.farms.keys()]).toEqual(fixture.mechanics.map((m) => m.name));
    expect(data.generatedAt).toBe(Date.parse(fixture.generated_at));
    expect(data.items[0]!.item).toBe(fixture.items[0]!.name);
    expect(data.items.every((i) => i.wanters.every((w) => w.p === nameOf(data, w.id)))).toBe(true);
    expect(data.everyone.length).toBeGreaterThanOrEqual(data.players.length);
  });

  test.each([null, undefined, 'text', 3])('rejects %o', (raw) => {
    expect(() => load(raw)).toThrow('The data file is not valid.');
  });

  test('survives missing and wrong-typed fields', () => {
    const data = load({ items: [null, { wanters: 'no' }], builds: 'no', farms: null, players: 7, found: [{}] });
    expect(data.items).toHaveLength(2);
    expect(data.items[0]).toMatchObject({ item: '', slot: 'Other', img: null, wiki: null, wanters: [] });
    expect(data.builds).toEqual([]);
    expect(data.found).toEqual([]);
    expect(data.generatedAt).toBeNull();
  });

  test('drops hostile links and paths, and ignores inherited keys', () => {
    const data = load({
      players: JSON.parse('{"__proto__": "Mallory"}'),
      mechanics: [{ name: '__proto__', icon: 'https://evil.example/x.png' }, { name: 'constructor' }],
      farms: {},
      items: [{ name: 'x', image: 'img/../x.png', wiki_url: 'javascript:alert(1)' }],
      builds: [{ player: 'toString', link: 'javascript:alert(1)' }],
    });
    expect(data.items[0]).toMatchObject({ img: null, wiki: null });
    expect(data.builds[0]).toMatchObject({ p: LEFT, link: null });
    expect(data.mechanics[0]!.icon).toBeNull();
    expect(data.farms.get('constructor')).toEqual([]);
  });

  test('farmers with no builds are still on the roster', () => {
    const data = load({ mechanics: [{ name: 'Breach' }], farms: { Breach: ['p0123456789'] } });
    expect(data.players).toEqual([]);
    expect(data.everyone).toEqual([{ id: 'p0123456789', name: LEFT }]);
  });
});

describe('safePath', () => {
  test('allows only our own image folders', () => {
    expect(safePath('img/items/mageblood.png')).toBe('img/items/mageblood.png');
  });
  test.each([
    'https://evil.example/a.png',
    '//evil.example/a.png',
    'img/items/../../a.png',
    'img/items/a.svg',
    'img/items/a.png?x',
    '/img/items/a.png',
    'img/items/a.png\n',
    'data:image/png;base64,AA',
    null,
    5,
  ])('rejects %o', (p) => expect(safePath(p)).toBeNull());
});

describe('safeUrl', () => {
  test('allows https wiki links', () => {
    expect(safeUrl('https://www.poe2wiki.net/wiki/Mageblood')).toBe('https://www.poe2wiki.net/wiki/Mageblood');
  });
  test.each([
    'http://www.poe2wiki.net/wiki/A',
    'https://poe2wiki.net.evil.example/',
    'https://evil.example/www.poe2wiki.net',
    'https://user:pw@www.poe2wiki.net/',
    'javascript:alert(1)',
    'not a url',
    '',
    null,
  ])('rejects %o', (u) => expect(safeUrl(u)).toBeNull());
});

describe('safeBuildUrl', () => {
  test.each(['https://pobb.in/abc', 'https://maxroll.gg/poe2/x', 'https://www.mobalytics.gg/poe-2/builds/y'])(
    'allows %s',
    (u) => expect(safeBuildUrl(u)).toBe(u),
  );
  test.each([
    'http://pobb.in/abc',
    'https://pobb.in.evil.example/abc',
    'https://evil.example/pobb.in',
    'https://user@pobb.in/abc',
    'https://pobb.in@evil.example/',
    'https://pobb.in:443/abc',
    'https://pobb.in:8443/abc',
    'https:\\\\pobb.in\\abc',
    'https://pobb.in/a b',
    'https://pobb%2Ein/abc',
    'javascript:alert(1)',
    '',
    undefined,
  ])('rejects %o', (u) => expect(safeBuildUrl(u)).toBeNull());
});

test('playerHref links only real player keys', () => {
  expect(playerHref('p3fa9c1d2e4')).toBe('#player-p3fa9c1d2e4');
  for (const bad of ['', 'p123', 'P3FA9C1D2E4', 'p3fa9c1d2e4"><script>', '123456789012345678']) {
    expect(playerHref(bad)).toBeNull();
  }
});

test.each([
  [10, 'just now'],
  [90, '2 min ago'],
  [3600, '1 hour ago'],
  [7200, '2 hours ago'],
  [86400 * 3, '3 days ago'],
])('relTime after %i seconds is "%s"', (seconds, text) => {
  expect(relTime(0, seconds * 1000)).toBe(text);
});
