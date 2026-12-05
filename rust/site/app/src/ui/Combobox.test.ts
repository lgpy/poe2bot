import { render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import Combobox from './Combobox.svelte';

const items = [
  { value: 'amy', label: 'Amy' },
  { value: 'zed', label: 'Zed' },
];
const shown = () => screen.getAllByRole('option', { hidden: true }).filter((option) => !option.hidden);

test('the chosen label fills the input and the placeholder invites a search', () => {
  render(Combobox, { label: 'Player', items, value: 'amy', onchange: () => {} });
  const input = screen.getByRole('combobox', { name: 'Player' }) as HTMLInputElement;
  expect(input.value).toBe('Amy');
  expect(input.placeholder).toBe('Search Player…');
  expect(input.placeholder).not.toBe(items[0]!.label);
});

test('nothing chosen is null, so the input is empty', () => {
  render(Combobox, { label: 'Player', items, value: null, onchange: () => {} });
  expect((screen.getByRole('combobox', { name: 'Player' }) as HTMLInputElement).value).toBe('');
});

test('an enabled combobox is neither marked nor announced as disabled', () => {
  render(Combobox, { label: 'Player', items, value: 'amy', onchange: () => {} });
  const input = screen.getByRole('combobox', { name: 'Player' });
  expect(input.hasAttribute('data-disabled')).toBe(false);
  expect(input.hasAttribute('aria-disabled')).toBe(false);
  expect(screen.getByRole('button', { name: 'Show Player options' }).hasAttribute('data-disabled')).toBe(false);
});

test('an option is plain text, so its label reaches the list', async () => {
  const user = userEvent.setup();
  render(Combobox, { label: 'Player', items, value: 'amy', onchange: () => {} });
  await user.click(screen.getByRole('combobox', { name: 'Player' }));
  await waitFor(() => expect(shown().map((option) => option.textContent)).toEqual(['Amy', 'Zed']));
});

test('typing filters the list and Enter chooses the match', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  render(Combobox, { label: 'Player', items, value: null, onchange });
  const input = screen.getByRole('combobox', { name: 'Player' });
  await user.click(input);
  await user.type(input, 'ze');
  await waitFor(() => expect(shown().map((option) => option.textContent)).toEqual(['Zed']));
  await user.keyboard('{Enter}');
  expect(onchange).toHaveBeenLastCalledWith('zed');
});

test('text that matches nothing says so', async () => {
  const user = userEvent.setup();
  render(Combobox, { label: 'Player', items, value: null, empty: 'No player matches that.', onchange: () => {} });
  const input = screen.getByRole('combobox', { name: 'Player' });
  await user.click(input);
  await user.type(input, 'qqq');
  await waitFor(() => expect(screen.getByText('No player matches that.')).toBeTruthy());
  expect(shown()).toHaveLength(0);
});

test('Escape puts the chosen label back', async () => {
  const user = userEvent.setup();
  render(Combobox, { label: 'Player', items, value: 'zed', onchange: () => {} });
  const input = screen.getByRole('combobox', { name: 'Player' }) as HTMLInputElement;
  await user.clear(input);
  await user.keyboard('{Escape}');
  await waitFor(() => expect(input.value).toBe('Zed'));
});

test('the trigger is named for its options without lowercasing the label', () => {
  render(Combobox, { label: 'Unique Owner', items, value: 'amy', onchange: () => {} });
  expect(screen.getByRole('button', { name: 'Show Unique Owner options' })).toBeTruthy();
});

test('a disabled combobox is marked and out of reach', () => {
  const { container } = render(Combobox, { label: 'Player', items, value: 'amy', onchange: () => {}, disabled: true });
  const input = screen.getByRole('combobox', { name: 'Player' }) as HTMLInputElement;
  expect(input.disabled).toBe(true);
  expect(input.hasAttribute('data-disabled')).toBe(true);
  expect(container.querySelector('[data-slot="field"]')).toBeNull();
  expect(container.querySelector('.cbx')?.querySelector('[data-slot="combobox-label"]')?.hasAttribute('data-disabled')).toBe(true);
});

test('a name submits the chosen value', () => {
  const { container } = render(Combobox, { label: 'Player', items, value: 'amy', onchange: () => {}, name: 'player' });
  expect(container.querySelector('[data-slot="combobox-form-input"]')?.getAttribute('name')).toBe('player');
});
