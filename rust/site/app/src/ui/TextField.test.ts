import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { createRawSnippet } from 'svelte';
import { expect, test, vi } from 'vitest';
import TextField from './TextField.svelte';

test('typing reports the value', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  render(TextField, { label: 'Search', value: '', onchange });
  await user.type(screen.getByRole('textbox', { name: 'Search' }), 'Ring');
  expect(onchange).toHaveBeenLastCalledWith('Ring');
});

test('a search field is a searchbox named by its label', () => {
  render(TextField, { label: 'Search', value: '', onchange: () => {}, type: 'search' });
  expect(screen.getByRole('searchbox', { name: 'Search' })).toBeTruthy();
});

test('a hidden label still names the field', () => {
  render(TextField, { label: 'Search', value: '', onchange: () => {}, hideLabel: true });
  expect(screen.getByText('Search').className).toContain('sr');
  expect(screen.getByRole('textbox', { name: 'Search' })).toBeTruthy();
});

test('the box carries the shared field class and its own', () => {
  const { container } = render(TextField, { label: 'Search', value: '', onchange: () => {} });
  const field = container.querySelector('[data-slot="field"]');
  expect(field?.className).toContain('ui-field');
  expect(field?.className).toContain('tf');
  expect(field?.className).not.toContain('both');
});

test('the input and its key hint sit in an input group, both hint and icon hidden from readers', () => {
  const icon = createRawSnippet(() => ({ render: () => '<svg width="12" height="12"></svg>' }));
  const { container } = render(TextField, { label: 'Search', value: '', onchange: () => {}, kbd: '/', icon });
  expect(container.querySelector('[data-slot="input-group"] [data-slot="input"]')).toBeTruthy();
  expect(container.querySelector('[data-slot="input-group"] kbd')?.getAttribute('aria-hidden')).toBe('true');
  expect(container.querySelector('.ic')?.getAttribute('aria-hidden')).toBe('true');
  expect(container.querySelector('[data-slot="field"]')?.className).toContain('both');
});

test('the key hint reaches assistive tech as the shortcut the input takes', () => {
  render(TextField, { label: 'Search', value: '', onchange: () => {}, kbd: '/' });
  expect(screen.getByRole('textbox', { name: 'Search' }).getAttribute('aria-keyshortcuts')).toBe('/');
});

test('a shortcut key spelled for the ARIA attribute is what readers hear, the hint stays as written', () => {
  render(TextField, { label: 'Search', value: '', onchange: () => {}, kbd: 'Ctrl K', keyshortcut: 'Control+K' });
  expect(screen.getByRole('textbox', { name: 'Search' }).getAttribute('aria-keyshortcuts')).toBe('Control+K');
  expect(document.querySelector('kbd')?.textContent).toBe('Ctrl K');
});

test('name and placeholder reach the input', () => {
  render(TextField, { label: 'Search', value: '', onchange: () => {}, name: 'q', placeholder: 'Player name' });
  const input = screen.getByRole('textbox', { name: 'Search' }) as HTMLInputElement;
  expect(input.name).toBe('q');
  expect(input.placeholder).toBe('Player name');
});

test('a disabled field is out of reach and marked', () => {
  const { container } = render(TextField, { label: 'Search', value: '', onchange: () => {}, disabled: true });
  const input = screen.getByRole('textbox', { name: 'Search' }) as HTMLInputElement;
  expect(input.disabled).toBe(true);
  expect(container.querySelector('[data-slot="field"]')?.hasAttribute('data-disabled')).toBe(true);
});
