import { render, screen } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import { expect, test } from 'vitest';
import TextLink from './TextLink.svelte';

const text = (words: string) => createRawSnippet(() => ({ render: () => `<span>${words}</span>` }));

test('an external one opens a new tab and warns about it', () => {
  render(TextLink, { href: 'https://www.poe2wiki.net', kind: 'external', children: text('poe2wiki.net') });

  const link = screen.getByRole('link', { name: /opens in a new tab/ });
  expect(link.getAttribute('target')).toBe('_blank');
  expect(link.getAttribute('rel')).toBe('noopener noreferrer');
  expect(link.textContent).toContain('(opens in a new tab)');
});

test('a back link shows an arrow that its name leaves out', () => {
  render(TextLink, { href: '#players', kind: 'back', children: text('All players') });

  const link = screen.getByRole('link', { name: 'All players' });
  expect(link.classList.contains('back')).toBe(true);
  expect(link.textContent).toContain('\u2190');
});
