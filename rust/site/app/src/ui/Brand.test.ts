import { render, screen } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import Brand from './Brand.svelte';

test('its name is the name and the tagline', () => {
  render(Brand, { href: '#home', name: 'Fat Ark', tagline: 'League Board' });

  const link = screen.getByRole('link', { name: 'Fat Ark, League Board' });
  expect(link.getAttribute('href')).toBe('#home');
  expect(link.querySelector('small')!.getAttribute('aria-hidden')).toBe('true');
});

test('without a tagline the name is just the name', () => {
  render(Brand, { href: '#home', name: 'Fat Ark' });

  expect(screen.getByRole('link', { name: 'Fat Ark' })).toBeTruthy();
  expect(document.querySelector('small')).toBeNull();
});
