import { cleanup, fireEvent, render } from '@testing-library/svelte';
import { afterEach, expect, test, vi } from 'vitest';
import { ASK_AGAIN_MS, MOST_ASKS } from '../lib/pictures';
import Thumb from './Thumb.svelte';

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

test('a picture that fails to load is tried again, then given up on', async () => {
  vi.useFakeTimers();
  const { container } = render(Thumb, { src: 'img/items/new.png' });
  for (let n = 0; n < MOST_ASKS; n++) {
    await fireEvent.error(container.querySelector('img')!);
    expect(container.querySelector('img')).toBeNull();
    await vi.advanceTimersByTimeAsync(ASK_AGAIN_MS);
    expect(container.querySelector('img')).not.toBeNull();
  }
  await fireEvent.error(container.querySelector('img')!);
  await vi.advanceTimersByTimeAsync(ASK_AGAIN_MS * 3);
  expect(container.querySelector('img')).toBeNull();
});
