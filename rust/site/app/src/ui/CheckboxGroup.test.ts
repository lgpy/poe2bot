import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import CheckboxGroup from './CheckboxGroup.svelte';

const items = [
  { value: 'map', label: 'Map' },
  { value: 'boss', label: 'Boss' },
  { value: 'elder', label: 'Elder' },
];

interface Props {
  legend: string;
  items: { value: string; label: string }[];
  value: string[];
  onchange: (value: string[]) => void;
  disabled?: boolean;
  name?: string;
}

const show = (props: Partial<Props> = {}, value: string[] = ['map', 'boss']) =>
  render(CheckboxGroup, { legend: 'Must-have uniques', items, value, onchange: () => {}, ...props });

test('the legend names the group and its boxes read the checked values', () => {
  show();
  expect(screen.getByRole('group', { name: 'Must-have uniques' })).toBeTruthy();
  expect(screen.getByRole('checkbox', { name: 'Map' }).getAttribute('aria-checked')).toBe('true');
  expect(screen.getByRole('checkbox', { name: 'Boss' }).getAttribute('aria-checked')).toBe('true');
  expect(screen.getByRole('checkbox', { name: 'Elder' }).getAttribute('aria-checked')).toBe('false');
});

test('Space toggles the focused box and reports every checked value', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  show({ onchange }, ['map']);
  screen.getByRole('checkbox', { name: 'Boss' }).focus();
  await user.keyboard(' ');
  expect(onchange).toHaveBeenLastCalledWith(['map', 'boss']);
});

test('unchecking reports the values that remain', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  show({ onchange }, ['map', 'boss']);
  await user.click(screen.getByRole('checkbox', { name: 'Map' }));
  expect(onchange).toHaveBeenLastCalledWith(['boss']);
});

test('a member given only its value reports through the group', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  show({ onchange }, []);
  const box = screen.getByRole('checkbox', { name: 'Elder' });
  expect(box.getAttribute('aria-checked')).toBe('false');
  box.focus();
  await user.keyboard(' ');
  expect(onchange).toHaveBeenCalledTimes(1);
  expect(onchange).toHaveBeenLastCalledWith(['elder']);
});

test('Tab moves from one box to the next', async () => {
  const user = userEvent.setup();
  show({}, []);
  await user.tab();
  expect(document.activeElement).toBe(screen.getByRole('checkbox', { name: 'Map' }));
  await user.tab();
  expect(document.activeElement).toBe(screen.getByRole('checkbox', { name: 'Boss' }));
});

test('clicking the text beside a box toggles it once', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  show({ onchange }, []);
  await user.click(screen.getByText('Elder'));
  expect(onchange).toHaveBeenCalledTimes(1);
  expect(onchange).toHaveBeenLastCalledWith(['elder']);
});

test('a disabled group is marked and ignores presses', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  show({ onchange, disabled: true }, ['map']);
  const group = screen.getByRole('group', { name: 'Must-have uniques' });
  expect(group.hasAttribute('data-disabled')).toBe(true);
  for (const box of screen.getAllByRole('checkbox')) {
    expect(box.hasAttribute('data-disabled')).toBe(true);
    expect((box as HTMLButtonElement).disabled).toBe(true);
  }
  await user.click(screen.getByRole('checkbox', { name: 'Boss' }));
  await user.click(screen.getByText('Boss'));
  expect(onchange).not.toHaveBeenCalled();
});

test('a name submits every value under it', () => {
  const { container } = show({ name: 'uniques' });
  const names = [...container.querySelectorAll('[data-slot="checkbox-input"]')].map((input) => input.getAttribute('name'));
  expect(names).toEqual(['uniques', 'uniques', 'uniques']);
});
