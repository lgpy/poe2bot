import { fireEvent, render, screen } from '@testing-library/svelte';
import { tick } from 'svelte';
import { expect, test, vi } from 'vitest';
import ConfirmInline from './ConfirmInline.svelte';

const message = 'Remove Atlas? Its uniques leave your wishlist.';
const props = {
  message,
  confirmLabel: 'Remove build',
  label: 'Confirm removing Atlas',
  onkeep: () => {},
  onconfirm: () => {},
};

test('the confirmation is a named group holding the question and both answers', () => {
  render(ConfirmInline, props);
  const group = screen.getByRole('group', { name: 'Confirm removing Atlas' });
  expect(group.textContent).toContain(message);
  expect(screen.getByRole('button', { name: 'Keep it' })).toBeTruthy();
  expect(screen.getByRole('button', { name: 'Remove build' })).toBeTruthy();
});

test('the safe answer takes focus when the confirmation appears', async () => {
  render(ConfirmInline, props);
  await tick();
  expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Keep it' }));
});

test('keeping leaves it alone, and removing asks a person first', async () => {
  const onkeep = vi.fn();
  const onconfirm = vi.fn();
  render(ConfirmInline, { ...props, onkeep, onconfirm });

  const remove = screen.getByRole('button', { name: 'Remove build' });
  expect(remove.getAttribute('data-agent-confirm')).toBe(message);
  expect(remove.getAttribute('aria-disabled')).toBeNull();

  await fireEvent.click(screen.getByRole('button', { name: 'Keep it' }));
  expect(onkeep).toHaveBeenCalledTimes(1);
  expect(onconfirm).not.toHaveBeenCalled();

  await fireEvent.click(remove);
  expect(onconfirm).toHaveBeenCalledTimes(1);
});

test('while it is busy, keeping is the only answer left', async () => {
  const onconfirm = vi.fn();
  render(ConfirmInline, { ...props, busy: true, onconfirm });
  const remove = screen.getByRole('button', { name: 'Remove build' });

  expect(remove.getAttribute('data-disabled')).not.toBeNull();
  expect(screen.getByRole('button', { name: 'Keep it' }).hasAttribute('data-disabled')).toBe(false);

  await fireEvent.click(remove);
  expect(onconfirm).not.toHaveBeenCalled();
});

test('the group and the focused answer are described by the question', () => {
  render(ConfirmInline, props);
  const group = screen.getByRole('group', { name: 'Confirm removing Atlas' });
  const question = group.querySelector('.ms')!;
  expect(question.id).toBeTruthy();
  expect(question.textContent).toBe(message);
  expect(group.getAttribute('aria-describedby')).toBe(question.id);
  expect(screen.getByRole('button', { name: 'Keep it' }).getAttribute('aria-describedby')).toBe(question.id);
});

test('a subject makes each answer its own, after the word on screen', () => {
  const { container } = render(ConfirmInline, { ...props, subject: 'Atlas' });
  expect(screen.getByRole('button', { name: 'Keep it: Atlas' })).toBeTruthy();
  expect(screen.getByRole('button', { name: 'Remove build: Atlas' })).toBeTruthy();
  expect(container.querySelector('.ac')!.textContent).not.toContain('Atlas:');
});
