import { render, screen } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import { expect, test } from 'vitest';
import EmptyState from './EmptyState.svelte';

const raw = (html: string) => createRawSnippet(() => ({ render: () => html }));

test('says what is missing', () => {
  const { container } = render(EmptyState, { text: 'None yet. Paste in #found-uniques.' });
  expect(screen.getByText('None yet. Paste in #found-uniques.')).toBeTruthy();
  expect(container.querySelector('.ac, button, a')).toBeNull();
});

test('offers the action that fills it', () => {
  render(EmptyState, { text: 'You have not added a build.', action: raw('<button type="button">Add build</button>') });
  expect(screen.getByRole('button', { name: 'Add build' })).toBeTruthy();
});
