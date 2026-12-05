import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { createRawSnippet, type ComponentProps } from 'svelte';
import { expect, test, vi } from 'vitest';
import Checkbox from './Checkbox.svelte';

const label = (text: string) => createRawSnippet(() => ({ render: () => `<span>${text}</span>` }));

// A checkbox owns its state or a group does; the old optional props let neither compile.
test('a checkbox takes its state from itself or from the value its group holds', () => {
  const member: ComponentProps<typeof Checkbox> = { value: 'ring', children: label('Ring') };
  // @ts-expect-error a checkbox needs checked and onchange, or the value its group holds
  const bare: ComponentProps<typeof Checkbox> = { children: label('Ring') };
  expect(member.value).toBe('ring');
  expect(bare.children).toBeDefined();
});

test('the text around it names the checkbox', () => {
  render(Checkbox, { checked: false, onchange: () => {}, children: label('Post it') });
  expect(screen.getByRole('checkbox', { name: 'Post it' })).toBeTruthy();
});

test('Space checks it', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  render(Checkbox, { checked: false, onchange, children: label('Post it') });
  screen.getByRole('checkbox', { name: 'Post it' }).focus();
  await user.keyboard(' ');
  expect(onchange).toHaveBeenLastCalledWith(true);
});

test('clicking the label toggles it once', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  render(Checkbox, { checked: false, onchange, children: label('Post it') });
  await user.click(screen.getByText('Post it'));
  expect(onchange).toHaveBeenCalledTimes(1);
  expect(onchange).toHaveBeenLastCalledWith(true);
});

test('a mixed checkbox reads as mixed and a press makes it checked', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  render(Checkbox, { checked: 'indeterminate', onchange, children: label('Post it') });
  const box = screen.getByRole('checkbox', { name: 'Post it' });
  expect(box.getAttribute('aria-checked')).toBe('mixed');
  expect(box.hasAttribute('data-indeterminate')).toBe(true);
  await user.click(box);
  expect(onchange).toHaveBeenLastCalledWith(true);
});

test('the box is drawn from its slot and indicator', () => {
  const { container } = render(Checkbox, { checked: true, onchange: () => {}, children: label('Post it') });
  const box = container.querySelector('[data-slot="checkbox"]');
  expect(box?.tagName).toBe('BUTTON');
  expect(box?.querySelector('[data-slot="checkbox-indicator"]')).toBeTruthy();
});

test('a disabled checkbox is marked, dimmed and ignores presses', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  const { container } = render(Checkbox, { checked: false, onchange, disabled: true, children: label('Post it') });
  const box = screen.getByRole('checkbox', { name: 'Post it' });
  expect((box as HTMLButtonElement).disabled).toBe(true);
  expect(box.hasAttribute('data-disabled')).toBe(true);
  expect(container.querySelector('label')?.className).toContain('off');
  await user.click(screen.getByText('Post it'));
  expect(onchange).not.toHaveBeenCalled();
});

test('a name submits the checked value', () => {
  const { container } = render(Checkbox, { checked: true, onchange: () => {}, name: 'post', children: label('Post it') });
  expect(container.querySelector('[data-slot="checkbox-input"]')?.getAttribute('name')).toBe('post');
});
