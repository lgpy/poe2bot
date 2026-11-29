import { screen, waitFor } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import { start } from '../test/start';

const main = () => screen.getByRole('main');
const text = (el: Element) => el.textContent!.replace(/\s+/g, ' ').trim();
const tab = (name: string) => screen.getByRole('tab', { name });
const selected = () => text(screen.getAllByRole('tab', { selected: true })[0]!);

test('each part is a tab, starting on the beginner builds', async () => {
  await start('#guide');
  expect(screen.getAllByRole('tab').map(text)).toEqual(['Beginner builds', 'Gear', 'Tips']);
  expect(selected()).toBe('Beginner builds');
});

test('the gear table names each priority for screen readers', async () => {
  await start('#guide-gear');
  const rows = [...main().querySelectorAll('.gtable tbody tr')];
  expect(rows.map((r) => text(r.querySelector('.slot')!))).toEqual(['Weapons', 'Gloves', 'Rings', 'Boots', 'Any gear']);
  expect([...rows[0]!.querySelectorAll('.chev')].map((c) => c.getAttribute('aria-label'))).toEqual(['Top priority', 'Second priority', 'Third priority']);
  expect(rows[0]!.querySelectorAll('use')[2]!.getAttribute('href')).toBe('#chevrons-3');
});

test('external links open safely', async () => {
  await start('#guide-tips');
  const external = [...main().querySelectorAll('.gtips a')];
  expect(external).toHaveLength(2);
  for (const a of external) expect(a.getAttribute('rel')).toBe('noopener noreferrer');
});

test('an address naming a part opens its tab', async () => {
  await start('#guide-tips');
  expect(selected()).toBe('Tips');
});

test('picking a tab puts it in the address', async () => {
  const { user } = await start('#guide');
  await user.click(tab('Gear'));
  await waitFor(() => expect(selected()).toBe('Gear'));
  expect(location.hash).toBe('#guide-gear');
  expect(document.activeElement).toBe(tab('Gear'));
});
