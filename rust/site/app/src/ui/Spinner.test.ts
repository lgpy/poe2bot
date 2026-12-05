import { render, screen } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import Spinner from './Spinner.svelte';

test('a spinner is a progress bar named for what is under way', () => {
  render(Spinner);
  const bar = screen.getByRole('progressbar', { name: 'Loading' });
  expect(bar.getAttribute('aria-valuenow')).toBeNull();
  expect(bar.hasAttribute('data-indeterminate')).toBe(true);
  expect(screen.getByText('Loading')).toBeTruthy();
});

test('its own label names it, and it never announces a percentage', () => {
  render(Spinner, { label: 'Signing in' });
  const bar = screen.getByRole('progressbar', { name: 'Signing in' });
  expect(bar.getAttribute('aria-valuetext')).toBeNull();
  expect(screen.queryByRole('progressbar', { name: 'Loading' })).toBeNull();
});
