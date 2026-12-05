import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { createRawSnippet } from 'svelte';
import { expect, test, vi } from 'vitest';
import Tabs from './Tabs.svelte';

const panel = createRawSnippet((value: () => string) => ({ render: () => `<p>${value()} panel</p>` }));
const tabs = [
  { value: 'builds', label: 'Builds' },
  { value: 'uniques', label: 'Uniques' },
  { value: 'showcase', label: 'Showcase' },
];

test('the arrow keys step to the next and the previous tab', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  const base = { label: 'Bot commands', tabs, onchange, panel };
  const { rerender } = render(Tabs, { ...base, value: 'uniques' });

  screen.getByRole('tab', { name: 'Uniques' }).focus();
  await user.keyboard('{ArrowRight}');
  expect(onchange).toHaveBeenLastCalledWith('showcase');

  await rerender({ ...base, value: 'uniques' });
  screen.getByRole('tab', { name: 'Uniques' }).focus();
  await user.keyboard('{ArrowLeft}');
  expect(onchange).toHaveBeenLastCalledWith('builds');
});

test('End goes to the last tab and Home to the first', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  const base = { label: 'Bot commands', tabs, onchange, panel };
  const { unmount } = render(Tabs, { ...base, value: 'uniques' });

  screen.getByRole('tab', { name: 'Uniques' }).focus();
  await user.keyboard('{End}');
  expect(onchange).toHaveBeenLastCalledWith('showcase');

  unmount();
  render(Tabs, { ...base, value: 'showcase' });
  screen.getByRole('tab', { name: 'Showcase' }).focus();
  await user.keyboard('{Home}');
  expect(onchange).toHaveBeenLastCalledWith('builds');
});

test('a change is always a tab value, never the word null', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  render(Tabs, { label: 'Bot commands', tabs, value: 'builds', onchange, panel });

  await user.click(screen.getByRole('tab', { name: 'Showcase' }));

  expect(onchange.mock.calls).toHaveLength(1);
  for (const [value] of onchange.mock.calls) {
    expect(typeof value).toBe('string');
    expect(value).not.toBe('null');
  }
});

test('the open tab is marked by its state, and only its panel shows', async () => {
  const { rerender } = render(Tabs, { label: 'Bot commands', tabs, value: 'builds', onchange: () => {}, panel });

  const list = screen.getByRole('tablist', { name: 'Bot commands' });
  expect(list).toBeTruthy();
  expect(screen.getByRole('tab', { name: 'Builds' }).hasAttribute('data-selected')).toBe(true);
  expect(document.body.textContent).toContain('builds panel');
  expect(document.body.textContent).not.toContain('uniques panel');

  await rerender({ label: 'Bot commands', tabs, value: 'uniques', onchange: () => {}, panel });
  expect(screen.getByRole('tab', { name: 'Uniques' }).hasAttribute('data-selected')).toBe(true);
  expect(screen.getByRole('tab', { name: 'Builds' }).hasAttribute('data-selected')).toBe(false);
  expect(document.body.textContent).toContain('uniques panel');
});
