import { render, screen } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import { expect, test } from 'vitest';
import Callout from './Callout.svelte';

const raw = (html: string) => createRawSnippet(() => ({ render: () => html }));

test('the title is a second level heading by default', () => {
  render(Callout, { title: 'Join our Discord', text: 'Get set up in a couple of minutes.' });
  expect(screen.getByRole('heading', { level: 2, name: 'Join our Discord' }).tagName).toBe('H2');
  expect(screen.getByText('Get set up in a couple of minutes.')).toBeTruthy();
});

test('level 3 makes it a heading inside a section', () => {
  const { container } = render(Callout, { title: 'New to POE?', level: 3 });
  expect(screen.getByRole('heading', { level: 3, name: 'New to POE?' }).tagName).toBe('H3');
  expect(container.querySelector('h2')).toBeNull();
});

test('the action sits beside the text', () => {
  render(Callout, { title: 'Join our Discord', action: raw('<a href="#discord">Join</a>') });
  expect(screen.getByRole('link', { name: 'Join' }).getAttribute('href')).toBe('#discord');
});
