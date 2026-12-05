import { render, screen } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import Avatar from './Avatar.svelte';

test('a named avatar is an image with the person in its name', () => {
  render(Avatar, { name: 'Lar Ping' });
  const image = screen.getByRole('img', { name: 'Lar Ping' });
  expect(image.getAttribute('aria-hidden')).toBeNull();
  expect(image.textContent).toBe('L');
});

test('a decorative avatar is hidden from screen readers', () => {
  const { container } = render(Avatar, { name: 'Lar Ping', decorative: true });
  expect(screen.queryByRole('img')).toBeNull();
  const root = container.querySelector('[data-slot="avatar"]')!;
  expect(root.getAttribute('aria-hidden')).toBe('true');
  expect(root.textContent).toBe('L');
});

test('the letter stands in until a picture loads, and when there is none', () => {
  const { container: picture } = render(Avatar, { name: '  lar ping', src: 'img/avatars/lar.png' });
  expect(picture.querySelector('[data-slot="avatar-fallback"]')!.textContent).toBe('L');
  expect(picture.querySelector('img')!.getAttribute('src')).toBe('img/avatars/lar.png');
  expect(picture.querySelector('img')!.getAttribute('alt')).toBe('');
  expect(picture.querySelector('img')!.getAttribute('loading')).toBe('lazy');

  const { container: bare } = render(Avatar, { name: '' });
  expect(bare.querySelector('img')).toBeNull();
  expect(bare.querySelector('[data-slot="avatar-fallback"]')!.textContent).toBe('?');
});

test('a name with no letters is not named at all', () => {
  const { container } = render(Avatar, { name: '   ' });
  const root = container.querySelector('[data-slot="avatar"]')!;
  expect(screen.queryByRole('img')).toBeNull();
  expect(root.getAttribute('aria-label')).toBeNull();
  expect(root.getAttribute('aria-hidden')).toBeNull();
});

test('the first character of an emoji name stays whole', () => {
  const { container } = render(Avatar, { name: '\u{1F3AE} Gamer' });
  expect(container.querySelector('[data-slot="avatar-fallback"]')!.textContent).toBe('\u{1F3AE}');
  expect(screen.getByRole('img', { name: '\u{1F3AE} Gamer' })).toBeTruthy();
});

test('a flag stands in as one character, not two', () => {
  const { container } = render(Avatar, { name: '\u{1F1EF}\u{1F1F5} Player' });
  expect(container.querySelector('[data-slot="avatar-fallback"]')!.textContent).toBe('\u{1F1EF}\u{1F1F5}');
});

test('an emoji keeps its skin tone', () => {
  const { container } = render(Avatar, { name: '\u{1F44B}\u{1F3FD} Gamer' });
  expect(container.querySelector('[data-slot="avatar-fallback"]')!.textContent).toBe('\u{1F44B}\u{1F3FD}');
});
