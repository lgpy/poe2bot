import { render, screen } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import ItemName from './ItemName.svelte';

test('a name with onclick is a button named by the item', () => {
  let opened = 0;
  render(ItemName, { name: 'Headhunter', onclick: () => opened++ });
  const button = screen.getByRole('button', { name: 'Headhunter' });
  expect(button.tagName).toBe('BUTTON');
  button.click();
  expect(opened).toBe(1);
});

test('a name with href is a link to the item', () => {
  render(ItemName, { name: 'Headhunter', href: '#item-headhunter' });
  expect(screen.getByRole('link', { name: 'Headhunter' }).getAttribute('href')).toBe('#item-headhunter');
  expect(screen.queryByRole('button')).toBeNull();
});

test('a name with neither is plain text', () => {
  render(ItemName, { name: 'Heavy Belt', rarity: 'normal', size: 'sm' });
  const name = screen.getByText('Heavy Belt');
  expect(name.tagName).toBe('SPAN');
  expect(name.classList.contains('normal')).toBe(true);
  expect(name.classList.contains('sm')).toBe(true);
});

test('href and onclick cannot both be given', () => {
  // @ts-expect-error - href wins, so the props refuse the pair instead of dropping onclick.
  render(ItemName, { name: 'Headhunter', href: '#item', onclick: () => {} });
  expect(screen.getByRole('link', { name: 'Headhunter' })).toBeTruthy();
});
