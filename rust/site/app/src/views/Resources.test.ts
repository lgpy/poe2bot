import { screen, within } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import { start } from '../test/start';

const main = () => screen.getByRole('main');
const links = () => [...main().querySelectorAll<HTMLAnchorElement>('.rlinks a')];

test('lists every tool under its heading', async () => {
  await start('#resources');
  expect(within(main()).getAllByRole('heading', { level: 2 }).map((h) => h.textContent)).toEqual([
    'Builds',
    'Loot filter',
    'Build tools',
    'Overlays',
    'Crafting',
    'Create regex',
  ]);
  expect(links()).toHaveLength(12);
  expect(links()[0]!.getAttribute('href')).toBe('https://mobalytics.gg/poe-2/builds');
  expect(links()[0]!.querySelector('small')!.textContent).toBe('mobalytics.gg');
});

test('every link is https and opens safely in a new tab', async () => {
  await start('#resources');
  for (const a of links()) {
    expect(a.getAttribute('href')).toMatch(/^https:\/\//);
    expect(a.getAttribute('target')).toBe('_blank');
    expect(a.getAttribute('rel')).toBe('noopener noreferrer');
  }
});

test('icons are embedded, and the one without gets letters', async () => {
  await start('#resources');
  const images = [...main().querySelectorAll('.rlinks img')];
  expect(images).toHaveLength(11);
  for (const img of images) expect(img.getAttribute('src')).toMatch(/^data:image\//);
  expect(main().querySelectorAll('.rlinks img.light')).toHaveLength(1);
  expect(links()[11]!.querySelector('.mono')!.textContent).toBe('RE');
});
