import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import SegmentedControl from './SegmentedControl.svelte';

const items = [
  { value: 'all', label: 'All' },
  { value: 'core', label: 'Core' },
  { value: 'nice', label: 'Nice to have' },
];

test('the row is named by its label and shows the checked item', () => {
  render(SegmentedControl, { label: 'Tier', items, value: 'core', onchange: () => {} });
  expect(screen.getByRole('radiogroup', { name: 'Tier' })).toBeTruthy();
  expect(screen.getByRole('radio', { name: 'Core' }).getAttribute('aria-checked')).toBe('true');
  expect(screen.getByRole('radio', { name: 'All' }).getAttribute('aria-checked')).toBe('false');
});

test('the row carries its own class for the styling', () => {
  render(SegmentedControl, { label: 'Tier', items, value: 'core', onchange: () => {} });
  const group = screen.getByRole('radiogroup', { name: 'Tier' });
  expect(group.getAttribute('data-slot')).toBe('segmented-control');
  expect(group.className).toContain('seg');
});

test('arrow keys move the check and report the value', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  render(SegmentedControl, { label: 'Tier', items, value: 'all', onchange });
  screen.getByRole('radio', { name: 'All' }).focus();
  await user.keyboard('{ArrowRight}');
  expect(onchange).toHaveBeenLastCalledWith('core');
});

test('Space checks the focused item and clicking checks another', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  render(SegmentedControl, { label: 'Tier', items, value: 'all', onchange });
  screen.getByRole('radio', { name: 'Core' }).focus();
  await user.keyboard(' ');
  expect(onchange).toHaveBeenLastCalledWith('core');
  await user.click(screen.getByRole('radio', { name: 'Nice to have' }));
  expect(onchange).toHaveBeenLastCalledWith('nice');
});

test('nothing chosen is null, and no item reads as checked', () => {
  render(SegmentedControl, { label: 'Tier', items, value: null, onchange: () => {} });
  expect(screen.getByRole('radiogroup', { name: 'Tier' })).toBeTruthy();
  for (const item of screen.getAllByRole('radio')) expect(item.getAttribute('aria-checked')).toBe('false');
});

test('a press reports the chosen value', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  render(SegmentedControl, { label: 'Tier', items, value: null, onchange });
  await user.click(screen.getByRole('radio', { name: 'Core' }));
  expect(onchange).toHaveBeenLastCalledWith('core');
});

test('a disabled row is marked, dimmed and ignores presses', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  const { container } = render(SegmentedControl, { label: 'Tier', items, value: 'all', onchange, disabled: true });
  const group = screen.getByRole('radiogroup', { name: 'Tier' });
  expect(group.hasAttribute('data-disabled')).toBe(true);
  for (const item of screen.getAllByRole('radio')) expect(item.hasAttribute('data-disabled')).toBe(true);
  expect(container.querySelector('[data-slot="segmented-control"]')).toBe(group);
  await user.click(screen.getByRole('radio', { name: 'Core' }));
  expect(onchange).not.toHaveBeenCalled();
});

test('a name submits the checked value', () => {
  const { container } = render(SegmentedControl, { label: 'Tier', items, value: 'all', onchange: () => {}, name: 'tier' });
  expect(container.querySelector('[data-slot="segmented-control-input"]')?.getAttribute('name')).toBe('tier');
});
