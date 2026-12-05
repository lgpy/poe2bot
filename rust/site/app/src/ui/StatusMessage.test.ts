import { render, screen } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import StatusMessage from './StatusMessage.svelte';

test('the region is on the page before it has anything to say', () => {
  const { container } = render(StatusMessage, { message: '', label: 'Save status' });
  const status = screen.getByRole('status', { name: 'Save status' });
  expect(status.textContent).toBe('');
  expect(status.getAttribute('aria-live')).toBeNull();
  expect(container.querySelector('.sm')).toBe(status);
});

test('the words land in the region that was already there', async () => {
  const { rerender } = render(StatusMessage, { message: '', label: 'Save status' });
  const status = screen.getByRole('status', { name: 'Save status' });

  await rerender({ message: 'Saved' });
  expect(screen.getByRole('status', { name: 'Save status' })).toBe(status);
  expect(status.textContent).toBe('Saved');
});

test('a failure says so in its tone, quietly', () => {
  const { container } = render(StatusMessage, { message: 'Couldn\u2019t save', tone: 'danger', label: 'Save status' });
  const status = screen.getByRole('status', { name: 'Save status' });
  expect(status.textContent).toBe('Couldn\u2019t save');
  expect(container.querySelector('.sm')!.classList.contains('danger')).toBe(true);
  expect(screen.queryByRole('alert')).toBeNull();
});
