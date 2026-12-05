import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { createRawSnippet } from 'svelte';
import { expect, test } from 'vitest';
import IconButton from './IconButton.svelte';

const icon = createRawSnippet(() => ({
  render: () => '<svg width="18" height="18" viewBox="0 0 24 24" aria-hidden="true"><path d="M4 6h16" /></svg>',
}));

test('its name is its label, and nothing else', () => {
  render(IconButton, { label: 'Menu', children: icon });

  const button = screen.getByRole('button', { name: 'Menu' });
  expect(button.getAttribute('aria-label')).toBe('Menu');
  expect(button.getAttribute('title')).toBeNull();
  expect(button.hasAttribute('data-disabled')).toBe(false);
});

test('the label is its tooltip, shown on keyboard focus', async () => {
  const user = userEvent.setup();
  render(IconButton, { label: 'Search', variant: 'plain', children: icon });

  await user.tab();
  await new Promise((resolve) => setTimeout(resolve, 200));

  const tip = document.querySelector('[data-slot="tooltip-content"]')!;
  expect(tip.textContent!.trim()).toBe('Search');
  expect(tip.hasAttribute('hidden')).toBe(false);
});
