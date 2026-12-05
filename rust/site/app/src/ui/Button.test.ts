import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { createRawSnippet } from 'svelte';
import { expect, test, vi } from 'vitest';
import Button from './Button.svelte';

const text = (words: string) => createRawSnippet(() => ({ render: () => `<span>${words}</span>` }));

test('Space and Enter both press it', async () => {
  const user = userEvent.setup();
  const onclick = vi.fn();
  render(Button, { onclick, children: text('Get set up') });

  const button = screen.getByRole('button', { name: 'Get set up' });
  button.focus();
  await user.keyboard(' ');
  await user.keyboard('{Enter}');

  expect(onclick).toHaveBeenCalledTimes(2);
  expect(button.hasAttribute('aria-disabled')).toBe(false);
});

test('an href renders a link that keeps its handler and its name', async () => {
  const user = userEvent.setup();
  const onclick = vi.fn();
  render(Button, { href: '#players', onclick, 'aria-label': 'All players', variant: 'primary', children: text('Players') });

  const link = screen.getByRole('link', { name: 'All players' });
  expect(link.getAttribute('href')).toBe('#players');
  expect(screen.queryByRole('button', { name: 'All players' })).toBeNull();

  await user.click(link);
  expect(onclick).toHaveBeenCalledOnce();
});

test('a disabled one stays out of reach and looks it', async () => {
  const user = userEvent.setup();
  const onclick = vi.fn();
  render(Button, { disabled: true, onclick, children: text('Remove build') });

  const button = screen.getByRole<HTMLButtonElement>('button', { name: 'Remove build' });
  expect(button.disabled).toBe(true);
  expect(button.hasAttribute('data-disabled')).toBe(true);
  expect(button.hasAttribute('aria-disabled')).toBe(false);

  await user.click(button);
  expect(onclick).not.toHaveBeenCalled();
});

test('a disabled link leaves the tab order, says it is disabled and goes nowhere', async () => {
  const user = userEvent.setup();
  const onclick = vi.fn();
  render(Button, { href: '#players', disabled: true, onclick, children: text('Remove build') });

  const link = screen.getByRole('link', { name: 'Remove build' });
  expect(link.getAttribute('aria-disabled')).toBe('true');
  expect(link.getAttribute('tabindex')).toBe('-1');

  await user.click(link);
  expect(onclick).not.toHaveBeenCalled();
  expect(location.hash).toBe('');
});
