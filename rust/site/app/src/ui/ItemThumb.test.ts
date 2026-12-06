import { fireEvent, render } from '@testing-library/svelte';
import { expect, test, vi } from 'vitest';
import { ASK_AGAIN_MS, MOST_ASKS } from '../lib/pictures';
import ItemThumb from './ItemThumb.svelte';

const fallback = (container: HTMLElement) => container.querySelector('[data-slot="avatar-fallback"]');

test('a thumb with no picture yet shows the dashed placeholder', () => {
  const { container } = render(ItemThumb, { src: null });
  expect(container.querySelector('img')).toBeNull();
  expect(fallback(container)!.querySelector('.blank')).not.toBeNull();
});

test('a picture that fails to load leaves the placeholder in place', async () => {
  const { container } = render(ItemThumb, { src: 'img/items/new.png' });
  await fireEvent.error(container.querySelector('img')!);
  expect(fallback(container)!.querySelector('.blank')).not.toBeNull();
});

test('a picture that loads replaces the placeholder', async () => {
  const { container } = render(ItemThumb, { src: 'img/items/new.png' });
  await fireEvent.load(container.querySelector('img')!);
  expect(fallback(container)).toBeNull();
  expect(container.querySelector('img')!.getAttribute('src')).toBe('img/items/new.png');
});

test('the size picks the box and lazy loading is on unless asked off', () => {
  const { container } = render(ItemThumb, { src: 'img/items/new.png', size: 'lg', lazy: false });
  expect(container.querySelector('[data-slot="avatar"]')!.classList.contains('lg')).toBe(true);
  expect(container.querySelector('img')!.hasAttribute('loading')).toBe(false);
});

test('a thumb loads lazily by default and stays out of the reading order', () => {
  const { container } = render(ItemThumb, { src: 'img/items/new.png' });
  expect(container.querySelector('img')!.getAttribute('loading')).toBe('lazy');
  const root = container.querySelector('[data-slot="avatar"]')!;
  expect(root.getAttribute('aria-hidden')).toBe('true');
  expect(root.querySelector('[data-slot="avatar-fallback"]')!.hasAttribute('aria-hidden')).toBe(false);
});

test('a picture that fails to load is tried again, then given up on', async () => {
  vi.useFakeTimers();
  const { container } = render(ItemThumb, { src: 'img/items/new.png' });
  const img = () => container.querySelector('img');
  for (let n = 0; n < MOST_ASKS; n++) {
    const before = img()!;
    await fireEvent.error(before);
    await vi.advanceTimersByTimeAsync(ASK_AGAIN_MS);
    expect(img()).not.toBe(before);
  }
  const last = img()!;
  await fireEvent.error(last);
  await vi.advanceTimersByTimeAsync(ASK_AGAIN_MS * 3);
  expect(img()).toBe(last);
  vi.useRealTimers();
});
