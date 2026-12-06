import { render, screen } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import PlayerRow from './PlayerRow.svelte';

const rank = { name: 'Lar Ping', subtitle: 'Gemling Legionnaire', rank: 1, level: 92, href: '#player-p1' };

test('a row with an href is one link, named by the player', () => {
  render(PlayerRow, rank);
  const links = screen.getAllByRole('link');
  expect(links).toHaveLength(1);
  expect(links[0]!.getAttribute('href')).toBe('#player-p1');
  expect(links[0]!.textContent).toContain('Lar Ping');
  expect(links[0]!.textContent).toContain('Gemling Legionnaire');
});

test('the rank is read as a word, and hidden as a bare number', () => {
  const { container } = render(PlayerRow, rank);
  expect(container.querySelector('.rk')!.getAttribute('aria-hidden')).toBe('true');
  expect(container.querySelector('.rk')!.textContent).toBe('1');
  expect(container.querySelector('.sr')!.textContent).toBe('Rank 1 ');
  expect(container.textContent).toContain('Level 92');
});

test('the hidden rank leaves a space before the name', () => {
  render(PlayerRow, { name: 'Bartholomew', rank: 3, href: '#player-p9' });
  expect(screen.getByRole('link', { name: 'Rank 3 Bartholomew' })).toBeTruthy();
});

test('no rank says unranked', () => {
  const { container } = render(PlayerRow, { name: 'Bartholomew' });
  expect(container.querySelector('.sr')!.textContent).toBe('Unranked ');
});

test('no level shows no level', () => {
  const { container } = render(PlayerRow, { name: 'Bartholomew', rank: 2 });
  expect(container.textContent).not.toContain('Level');
  const level = render(PlayerRow, { ...rank, level: null });
  expect(level.container.textContent).not.toContain('Level');
});

test('a row without an href is not a link', () => {
  render(PlayerRow, { name: 'Bartholomew' });
  expect(screen.queryByRole('link')).toBeNull();
});

test('the top three are marked, and their picture is ringed in gold', () => {
  const { container } = render(PlayerRow, rank);
  const row = container.querySelector('.prow')!;
  expect(row.classList.contains('top')).toBe(true);
  expect(container.querySelector('[data-slot="avatar"]')!.getAttribute('style')).toContain('--ring: var(--gold)');

  const fourth = render(PlayerRow, { ...rank, rank: 4 });
  expect(fourth.container.querySelector('.prow')!.classList.contains('top')).toBe(false);
  expect(fourth.container.querySelector('[data-slot="avatar"]')!.getAttribute('style')).toContain('--ring: var(--line-2)');
});

test('a row can be told not to mark the top three', () => {
  const { container } = render(PlayerRow, { ...rank, highlightTop: false });
  expect(container.querySelector('.prow')!.classList.contains('top')).toBe(false);
});

test('a list row is compact and keeps the class tint off, but its colour shows', () => {
  const { container } = render(PlayerRow, { ...rank, variant: 'list', color: '#a87a4c' });
  const row = container.querySelector('.prow')!;
  expect(row.classList.contains('list')).toBe(true);
  expect(row.getAttribute('style')).toContain('--cc: #a87a4c');
});

test('a row with no class colour still reads: the edge carries the subtitle', () => {
  const { container } = render(PlayerRow, { name: 'Bartholomew', subtitle: 'No character yet' });
  expect(container.querySelector('.prow')!.getAttribute('style')).toContain('--cc: var(--edge)');
});
