import { render, screen } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import { expect, test } from 'vitest';
import PageHeader from './PageHeader.svelte';

const raw = (html: string) => createRawSnippet(() => ({ render: () => html }));

test('the title is the page heading by default', () => {
  render(PageHeader, { title: 'Wishlist' });
  expect(screen.getByRole('heading', { level: 1, name: 'Wishlist' }).tagName).toBe('H1');
  expect(screen.queryByRole('heading', { level: 2 })).toBeNull();
});

test('level 2 makes it a section heading instead', () => {
  const { container } = render(PageHeader, { title: 'Recently found', level: 2 });
  expect(screen.getByRole('heading', { level: 2, name: 'Recently found' }).tagName).toBe('H2');
  expect(container.querySelector('h1')).toBeNull();
});

test('the help, the back link and the actions sit beside the title', () => {
  render(PageHeader, {
    title: 'Wishlist',
    help: raw('Found one? Paste it in.'),
    back: raw('<a href="#players">All players</a>'),
    actions: raw('<button type="button">Add build</button>'),
  });
  expect(screen.getByText('Found one? Paste it in.')).toBeTruthy();
  expect(screen.getByRole('link', { name: 'All players' }).getAttribute('href')).toBe('#players');
  expect(screen.getByRole('button', { name: 'Add build' })).toBeTruthy();
});
