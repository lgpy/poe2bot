import { render, screen } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import PlayerCard from './PlayerCard.svelte';

const card = { name: 'Lar Ping', subtitle: 'Mercenary \u{b7} Gemling Legionnaire', href: '#player-p1' };

test('the name is a heading under a link, at the level asked for', () => {
  render(PlayerCard, card);
  const heading = screen.getByRole('heading', { level: 3, name: 'Lar Ping' });
  expect(heading.tagName).toBe('H3');
  expect(screen.queryByRole('heading', { level: 2 })).toBeNull();
  expect(screen.getByRole('link', { name: /Lar Ping/ }).getAttribute('href')).toBe('#player-p1');

  render(PlayerCard, { ...card, headingLevel: 2 });
  expect(screen.getByRole('heading', { level: 2, name: 'Lar Ping' }).tagName).toBe('H2');
});

test('a card without an href is not a link', () => {
  const { container } = render(PlayerCard, { name: 'Bartholomew' });
  expect(screen.queryByRole('link')).toBeNull();
  expect(container.querySelector('.pcard')!.tagName).toBe('DIV');
});

test('the counts sit under the name', () => {
  render(PlayerCard, { ...card, stats: [{ value: 2, label: 'builds' }, { value: 0, label: 'farms' }] });
  const list = document.querySelector('.st')!;
  expect([...list.querySelectorAll('li')].map((li) => li.textContent)).toEqual(['2 builds', '0 farms']);
});

test('the picture is decorative, since the name beside it says who it is', () => {
  const { container } = render(PlayerCard, card);
  expect(screen.queryByRole('img')).toBeNull();
  const avatar = container.querySelector('[data-slot="avatar"]')!;
  expect(avatar.getAttribute('aria-hidden')).toBe('true');
  expect(avatar.getAttribute('aria-label')).toBeNull();
});

test('a card with no class colour falls back to the edge, not the divider tone', () => {
  const { container } = render(PlayerCard, { name: 'Bartholomew' });
  expect(container.querySelector('.pcard')!.getAttribute('style')).toContain('--cc: var(--edge)');
});
