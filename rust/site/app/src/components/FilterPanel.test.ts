import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { createRawSnippet } from 'svelte';
import { expect, test, vi } from 'vitest';
import FilterPanel from './FilterPanel.svelte';

const controls = createRawSnippet(() => ({
  render: () => '<input aria-label="Search" />',
}));

// jsdom has no matchMedia; this is all the component asks of it.
const media = (matches: boolean) => ({
  matches,
  addEventListener: () => {},
  removeEventListener: () => {},
});

test('a wide screen keeps the filters in the header', () => {
  vi.stubGlobal('matchMedia', () => media(false));
  const { container } = render(FilterPanel, { label: 'Filters', children: controls });
  expect(screen.queryByRole('button', { name: 'Filters' })).toBeNull();
  expect(screen.getByLabelText('Search')).toBeTruthy();
  expect(container.querySelector('.filters-inline')).toBeTruthy();
});

test('a phone starts with one Filters button and opens the controls', async () => {
  vi.stubGlobal('matchMedia', () => media(true));
  const user = userEvent.setup();
  render(FilterPanel, { label: 'Filters', summary: 'No filters', children: controls });

  const trigger = screen.getByRole('button', { name: 'Filters' });
  expect(trigger.getAttribute('aria-expanded')).toBe('false');
  expect(screen.queryByLabelText('Search')).toBeNull();
  expect(screen.getByText('No filters')).toBeTruthy();

  await user.click(trigger);
  expect(trigger.getAttribute('aria-expanded')).toBe('true');
  expect(screen.getByLabelText('Search')).toBeTruthy();
});
