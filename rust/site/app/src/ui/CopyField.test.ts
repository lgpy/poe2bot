import { fireEvent, render, screen } from '@testing-library/svelte';
import { expect, test, vi } from 'vitest';
import CopyField from './CopyField.svelte';

test('the field shows what it copies, with a button that says what it is', () => {
  render(CopyField, { text: '!farms', what: 'farms command' });
  expect(screen.getByText('!farms').tagName).toBe('CODE');
  expect(screen.getByRole('button', { name: 'Copy farms command' })).toBeTruthy();
});

test('pressing it copies the text and keeps the name', async () => {
  vi.useFakeTimers();
  const writeText = vi.fn(async () => {});
  Object.defineProperty(navigator, 'clipboard', { value: { writeText }, configurable: true });
  render(CopyField, { text: 'https://pobb.in/abc', what: 'invite link' });

  const button = screen.getByRole('button', { name: 'Copy invite link' });
  await fireEvent.click(button);
  await vi.advanceTimersByTimeAsync(0);
  expect(writeText).toHaveBeenCalledWith('https://pobb.in/abc');
  expect(screen.getByRole('button', { name: 'Copy invite link' })).toBeTruthy();
  await vi.advanceTimersByTimeAsync(2000);
  vi.useRealTimers();
});
