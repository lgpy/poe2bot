import { render, screen } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import { expect, test } from 'vitest';
import ErrorState from './ErrorState.svelte';

const raw = (html: string) => createRawSnippet(() => ({ render: () => html }));

test('an error that is already there is not announced as a change', () => {
  const { container } = render(ErrorState, { title: 'Could not load the board', detail: 'The data file answered HTTP 500.' });
  expect(screen.queryByRole('alert')).toBeNull();
  expect(container.querySelector('.er')!.getAttribute('role')).toBeNull();
  expect(screen.getByText('Could not load the board')).toBeTruthy();
  expect(screen.getByText('The data file answered HTTP 500.')).toBeTruthy();
});

test('a live error interrupts with its title and detail', () => {
  render(ErrorState, { live: true, title: 'Could not load the board', detail: 'The data file answered HTTP 500.' });
  const alert = screen.getByRole('alert');
  expect(alert.textContent).toContain('Could not load the board');
  expect(alert.textContent).toContain('The data file answered HTTP 500.');
});

test('the retry action sits under the message', () => {
  render(ErrorState, { title: 'Could not load the board', action: raw('<button type="button">Try again</button>') });
  expect(screen.getByRole('button', { name: 'Try again' })).toBeTruthy();
});
