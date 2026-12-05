import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { createRawSnippet } from 'svelte';
import { expect, test } from 'vitest';
import ItemCard from './ItemCard.svelte';

const chip = createRawSnippet(() => ({ render: () => '<a class="ui-chip" href="#player-1">The Director</a>' }));

test('the card itself is not a tab stop; its name is', async () => {
  const { container } = render(ItemCard, { name: 'Headhunter', base: 'Heavy Belt', img: null, onopen: () => {} });
  expect(container.querySelector('article')!.hasAttribute('tabindex')).toBe(false);
  await userEvent.tab();
  expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Headhunter' }));
});

test('Enter on the name opens the item', async () => {
  let opened = 0;
  render(ItemCard, { name: 'Headhunter', img: null, onopen: () => opened++ });
  screen.getByRole('button', { name: 'Headhunter' }).focus();
  await userEvent.keyboard('{Enter}');
  expect(opened).toBe(1);
});

test('a card with no onopen is not a button', () => {
  render(ItemCard, { name: 'The Unbreakable Will of the Ancestors', img: null });
  expect(screen.queryByRole('button')).toBeNull();
});

test('a chip is its own link: clicking it does not open the item', async () => {
  let clicks = 0;
  let opened = 0;
  render(ItemCard, { name: 'Headhunter', img: null, onopen: () => opened++, children: chip });
  const link = screen.getByRole('link', { name: 'The Director' });
  link.addEventListener('click', (event) => {
    event.preventDefault();
    clicks += 1;
  });
  await userEvent.click(link);
  expect(clicks).toBe(1);
  expect(opened).toBe(0);
});

test('the name comes before the chips in the tab order', async () => {
  render(ItemCard, { name: 'Headhunter', img: null, onopen: () => {}, children: chip });
  await userEvent.tab();
  expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Headhunter' }));
  await userEvent.tab();
  expect(document.activeElement).toBe(screen.getByRole('link', { name: 'The Director' }));
});

test('the default tooltip layout prints name, base, slot and picture in the card', () => {
  const { container } = render(ItemCard, { name: 'Headhunter', base: 'Heavy Belt', slot: 'Belt', img: null, onopen: () => {} });
  const card = container.querySelector('article')!;
  expect(card.classList.contains('tooltip')).toBe(true);
  const hd = card.querySelector('.hd')!;
  expect(hd.textContent).toContain('Headhunter');
  expect(hd.textContent).toContain('Heavy Belt');
  expect(card.querySelector('.slot')!.textContent).toBe('Belt');
  expect(card.querySelector('.art [data-slot="avatar"]')!.classList.contains('lg')).toBe(true);
  expect(card.querySelector('.ic-sep')).not.toBeNull();
  expect(screen.queryAllByRole('separator')).toHaveLength(0);
});

test('showSlot takes the slot line out, and a row card has none', () => {
  const { container } = render(ItemCard, { name: 'Headhunter', slot: 'Belt', img: null, showSlot: false });
  expect(container.querySelector('.slot')).toBeNull();

  const row = render(ItemCard, { name: 'Headhunter', slot: 'Belt', img: null, layout: 'row' });
  expect(row.container.querySelector('article')!.classList.contains('row')).toBe(true);
  expect(row.container.querySelector('.slot')).toBeNull();
});
