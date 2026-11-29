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

test('the gear layout names each priority for screen readers', async () => {
  await start('#guide-gear');
  expect(text(main().querySelector('.panel h2')!)).toBe('Weapon');
  const first = main().querySelector('.panel ul')!;
  expect([...first.querySelectorAll('.chev')].map((c) => c.getAttribute('aria-label'))).toEqual(['Top priority', 'Second priority', 'Third priority']);
  expect(first.querySelectorAll('use')[2]!.getAttribute('href')).toBe('#chevrons-3');
});

test('picking a slot or a play style changes the advice', async () => {
  const { user } = await start('#guide-gear');
  const heading = () => text(main().querySelector('.panel h2')!);
  const mods = () => [...main().querySelectorAll('.panel b')].map(text);
  await user.click(screen.getByRole('button', { name: 'Helmet, has a top priority mod' }));
  expect(heading()).toBe('Helmet');
  expect(mods()).toEqual(['Additional life', 'Resistances']);
  await user.click(screen.getAllByRole('button', { name: 'Charms' })[0]!);
  expect(mods()).toEqual([]);
  expect([...main().querySelectorAll('.panel li')].map(text)).toEqual(['Grants immunity to freeze', 'Cannot be stunned', 'Your speed is unaffected by slows']);
  expect(main().querySelector('.panel .chev')).toBeNull();
  await user.click(screen.getByRole('button', { name: 'Off hand, has a top priority mod' }));
  expect([...main().querySelectorAll('.panel h3')].map(text)).toEqual(['Quiver', 'Shields']);
  await user.click(screen.getByRole('button', { name: 'Amulet, has a top priority mod' }));
  expect(mods()).toEqual(['+ Level of Skills', 'Additional life', 'Resistances']);
  expect([...main().querySelectorAll('.panel h3')].map(text)).toEqual(['Look for on this slot', 'Always worth having']);
  await user.click(screen.getByRole('button', { name: 'Spellcasting builds' }));
  await user.click(screen.getByRole('button', { name: 'Weapon, has a top priority mod' }));
  expect(heading()).toBe('Weapon');
  expect(mods()[0]).toBe('+ Level of Spell Skills');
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
