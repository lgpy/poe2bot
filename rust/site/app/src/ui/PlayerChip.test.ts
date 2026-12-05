import { render, screen } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import PlayerChip from './PlayerChip.svelte';

test('a chip with an href is a link to the player', () => {
  const { container } = render(PlayerChip, { name: 'Lar Ping', color: '#a87a4c', href: '#player-p1' });
  const link = screen.getByRole('link', { name: 'Lar Ping' });
  expect(link.getAttribute('href')).toBe('#player-p1');
  expect(link.tagName).toBe('A');
  expect(container.querySelector('.pc')!.getAttribute('style')).toContain('--cc: #a87a4c');
});

test('a chip without one is plain text, not a link', () => {
  const { container } = render(PlayerChip, { name: '(left server)' });
  expect(screen.queryByRole('link')).toBeNull();
  expect(container.querySelector('.pc')!.tagName).toBe('SPAN');
  expect(container.textContent).toBe('(left server)');
});
