import { render, screen } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import { expect, test } from 'vitest';
import Badge from './Badge.svelte';

const raw = (html: string) => createRawSnippet(() => ({ render: () => html }));

test('a badge is a tag with its words, and no role of its own', () => {
  const { container } = render(Badge, { children: raw('Playing now') });
  const badge = container.querySelector('.bdg')!;
  expect(badge.tagName).toBe('SPAN');
  expect(badge.getAttribute('role')).toBeNull();
  expect(badge.textContent).toBe('Playing now');
  expect(badge.classList.contains('default')).toBe(true);
  expect(screen.queryByRole('status')).toBeNull();
});

test('a tone colours it without changing the words', () => {
  const { container: gold } = render(Badge, { tone: 'gold', children: raw('Playing') });
  expect(gold.querySelector('.bdg')!.classList.contains('gold')).toBe(true);
  expect(gold.textContent).toBe('Playing');

  const { container: danger } = render(Badge, { tone: 'danger', children: raw('Not saved') });
  expect(danger.querySelector('.bdg')!.classList.contains('danger')).toBe(true);
});
