import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import CopyButton from './CopyButton.svelte';

test('it copies the text and says so once, keeping its name', async () => {
  const user = userEvent.setup();
  render(CopyButton, { text: '/build add', what: '/build add' });

  const button = screen.getByRole('button', { name: 'Copy /build add' });
  await user.click(button);

  expect(await navigator.clipboard.readText()).toBe('/build add');
  expect(screen.getByRole('button', { name: 'Copy /build add' })).toBe(button);

  const regions = [...document.querySelectorAll('[aria-live]')];
  expect(regions).toHaveLength(1);
  expect(regions[0]!.textContent).toBe('Copied /build add');
  expect(button.textContent!.trim().startsWith('Copy')).toBe(true);
});

test('a refused clipboard says it could not copy, keeping its name', async () => {
  const user = userEvent.setup();
  const write = vi.spyOn(navigator.clipboard, 'writeText').mockRejectedValue(new Error('denied'));
  render(CopyButton, { text: '/build add', what: '/build add' });

  const button = screen.getByRole('button', { name: 'Copy /build add' });
  await user.click(button);

  expect(screen.getByRole('button', { name: 'Copy /build add' })).toBe(button);
  expect(button.getAttribute('data-state')).toBe('failed');

  const regions = [...document.querySelectorAll('[aria-live]')];
  expect(regions).toHaveLength(1);
  expect(regions[0]!.textContent).toBe('Couldn\u2019t copy /build add');
  write.mockRestore();
});

test('a label renames the button without splitting the announcement', async () => {
  const user = userEvent.setup();
  render(CopyButton, { text: '/w Fat Ark', what: 'Fat Ark', label: 'Whisper' });

  const button = screen.getByRole('button', { name: 'Whisper Fat Ark' });
  expect(button.textContent!.trim().startsWith('Whisper')).toBe(true);

  await user.click(button);
  const regions = [...document.querySelectorAll('[aria-live]')];
  expect(regions).toHaveLength(1);
  expect(regions[0]!.textContent).toBe('Copied Fat Ark');
});

test('the reset timer is cleared when it goes away', async () => {
  const user = userEvent.setup();
  const set = vi.spyOn(globalThis, 'setTimeout');
  const clear = vi.spyOn(globalThis, 'clearTimeout');
  const { unmount } = render(CopyButton, { text: '/account link', what: '/account link', size: 'md' });

  await user.click(screen.getByRole('button', { name: 'Copy /account link' }));
  const reset = set.mock.calls.findIndex((call) => call[1] === 1600);
  expect(reset).toBeGreaterThan(-1);
  const timer = set.mock.results[reset]!.value;

  unmount();
  expect(clear.mock.calls.map((call) => call[0])).toContain(timer);
  set.mockRestore();
  clear.mockRestore();
});
