import { fireEvent, render } from '@testing-library/svelte';
import { expect, test } from 'vitest';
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
