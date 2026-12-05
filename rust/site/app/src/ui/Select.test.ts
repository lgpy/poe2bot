import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import Select from './Select.svelte';

const items = [
  { value: 'ring', label: 'Ring' },
  { value: 'belt', label: 'Belt' },
  { value: 'flask', label: 'Flask' },
];

test('the trigger is named by its label and shows the chosen option', () => {
  render(Select, { label: 'Slot', items, value: 'belt', onchange: () => {} });
  expect(screen.getByRole('combobox', { name: 'Slot' }).textContent).toContain('Belt');
});

test('nothing chosen is null, and the trigger shows no value', () => {
  const { container } = render(Select, { label: 'Slot', items, value: null, onchange: () => {} });
  expect(container.querySelector('[data-slot="select-value"]')?.textContent).toBe('');
});

test('an enabled select is neither marked nor announced as disabled', () => {
  render(Select, { label: 'Slot', items, value: 'ring', onchange: () => {} });
  const trigger = screen.getByRole('combobox', { name: 'Slot' });
  expect(trigger.hasAttribute('data-disabled')).toBe(false);
  expect(trigger.hasAttribute('aria-disabled')).toBe(false);
  expect(screen.getByRole('combobox', { name: 'Slot' }).closest('[data-slot="field"]')?.hasAttribute('data-disabled')).toBe(false);
});

test('arrows and Enter open the list, Escape closes it without choosing', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  render(Select, { label: 'Slot', items, value: 'ring', onchange });
  const trigger = screen.getByRole('combobox', { name: 'Slot' });
  trigger.focus();

  await user.keyboard('{ArrowDown}');
  expect(trigger.getAttribute('aria-expanded')).toBe('true');
  expect(screen.getAllByRole('option', { hidden: true })).toHaveLength(3);

  await user.keyboard('{Escape}');
  expect(trigger.getAttribute('aria-expanded')).toBe('false');
  expect(onchange).not.toHaveBeenCalled();

  await user.keyboard('{Enter}');
  expect(trigger.getAttribute('aria-expanded')).toBe('true');
});

// jsdom never moves focus into the popup, so Enter can't choose an option here; a click does.
test('choosing an option reports its value', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  render(Select, { label: 'Slot', items, value: 'ring', onchange });
  await user.click(screen.getByRole('combobox', { name: 'Slot' }));
  await user.click(screen.getByRole('option', { name: 'Belt', hidden: true }));
  expect(onchange).toHaveBeenLastCalledWith('belt');
});

test('the trigger is the box, styled by its slot', () => {
  const { container } = render(Select, { label: 'Slot', items, value: 'ring', onchange: () => {} });
  const field = container.querySelector('.sel[data-slot="field"]');
  expect(field?.querySelector('[data-slot="select-trigger"]')?.tagName).toBe('BUTTON');
});

test('a disabled select is marked and out of reach', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  const { container } = render(Select, { label: 'Slot', items, value: 'ring', onchange, disabled: true });
  const trigger = screen.getByRole('combobox', { name: 'Slot' });
  expect((trigger as HTMLButtonElement).disabled).toBe(true);
  expect(trigger.hasAttribute('data-disabled')).toBe(true);
  expect(container.querySelector('[data-slot="field"]')?.hasAttribute('data-disabled')).toBe(true);
  await user.click(trigger);
  expect(onchange).not.toHaveBeenCalled();
});

test('a name submits the chosen value', () => {
  const { container } = render(Select, { label: 'Slot', items, value: 'ring', onchange: () => {}, name: 'slot' });
  const submitted = container.querySelector('[data-slot="select-form-input"]');
  expect(submitted?.getAttribute('name')).toBe('slot');
});
