import { render, screen } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import LinkTile from './LinkTile.svelte';

test('the tile is one link, and the stand-in letter is not in its name', () => {
  render(LinkTile, { href: 'https://mobalytics.gg', title: 'Mobalytics builds', domain: 'mobalytics.gg' });
  const link = screen.getByRole('link', { name: /^Mobalytics builds/ });
  expect(link.getAttribute('href')).toBe('https://mobalytics.gg');
  expect(link.getAttribute('target')).toBe('_blank');
  expect(link.getAttribute('rel')).toBe('noopener noreferrer');
  expect(link.querySelector('.ic')!.getAttribute('aria-hidden')).toBe('true');
});

test('an icon replaces the letter and stays decorative', () => {
  const { container } = render(LinkTile, {
    href: 'https://poe.ninja',
    title: 'poe.ninja builds',
    domain: 'poe.ninja',
    icon: 'img/sites/poe-ninja.png',
  });
  expect(container.querySelector('.ic img')!.getAttribute('alt')).toBe('');
  expect(container.querySelector('.ic')!.getAttribute('aria-hidden')).toBe('true');
  expect(screen.getByRole('link', { name: /^poe\.ninja builds/ })).toBeTruthy();
});
