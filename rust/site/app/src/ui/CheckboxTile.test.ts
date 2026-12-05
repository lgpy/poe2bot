import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { createRawSnippet } from 'svelte';
import { expect, test, vi } from 'vitest';
import CheckboxTile from './CheckboxTile.svelte';
import source from './CheckboxTile.svelte?raw';

const text = (label: string) => createRawSnippet(() => ({ render: () => `<span>${label}</span>` }));
const icon = () => createRawSnippet(() => ({ render: () => '<svg width="24" height="24"></svg>' }));

// jsdom paints nothing, so the hover edge is read from the styles.
test('a tile that is out of reach keeps the bronze edge on hover', () => {
  const at = source.indexOf('.tile:hover');
  expect(at, 'no hover rule for the tile').toBeGreaterThan(-1);
  expect(source.slice(at, source.indexOf('{', at))).toContain(':not(.off)');
});

test('the tile text names its box and the icon stays out of the name', () => {
  const { container } = render(CheckboxTile, { checked: false, onchange: () => {}, icon: icon(), children: text('Ritual') });
  expect(screen.getByRole('checkbox', { name: 'Ritual' })).toBeTruthy();
  expect(container.querySelector('.ic')?.getAttribute('aria-hidden')).toBe('true');
  expect(container.querySelector('.ic svg')).toBeTruthy();
});

test('the whole tile is the label, so its text toggles the box', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  render(CheckboxTile, { checked: false, onchange, children: text('Ritual') });
  await user.click(screen.getByText('Ritual'));
  expect(onchange).toHaveBeenCalledTimes(1);
  expect(onchange).toHaveBeenLastCalledWith(true);
});

test('Space checks it and pressing a checked tile unchecks it', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  render(CheckboxTile, { checked: true, onchange, children: text('Ritual') });
  const box = screen.getByRole('checkbox', { name: 'Ritual' });
  expect(box.getAttribute('aria-checked')).toBe('true');
  box.focus();
  await user.keyboard(' ');
  expect(onchange).toHaveBeenLastCalledWith(false);
});

test('a checked tile carries the marking class for its gold edge', () => {
  const { container } = render(CheckboxTile, { checked: true, onchange: () => {}, children: text('Ritual') });
  expect(container.querySelector('label')?.className).toContain('on');
});

test('a disabled tile is marked, dimmed and ignores presses', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  const { container } = render(CheckboxTile, { checked: false, onchange, disabled: true, children: text('Ritual') });
  const box = screen.getByRole('checkbox', { name: 'Ritual' });
  expect((box as HTMLButtonElement).disabled).toBe(true);
  expect(box.hasAttribute('data-disabled')).toBe(true);
  expect(container.querySelector('label')?.className).toContain('off');
  await user.click(screen.getByText('Ritual'));
  expect(onchange).not.toHaveBeenCalled();
});

test('a name and value submit it', () => {
  const { container } = render(CheckboxTile, { checked: true, onchange: () => {}, name: 'farms', value: 'Ritual', children: text('Ritual') });
  const submitted = container.querySelector('[data-slot="checkbox-input"]');
  expect(submitted?.getAttribute('name')).toBe('farms');
  expect(submitted?.getAttribute('value')).toBe('Ritual');
});
