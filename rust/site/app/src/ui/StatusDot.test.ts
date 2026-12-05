import { render, screen } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import { expect, test } from 'vitest';
import StatusDot from './StatusDot.svelte';

const raw = (html: string) => createRawSnippet(() => ({ render: () => html }));

test('each tone says its state in words, not only in colour', () => {
  const { container: ok } = render(StatusDot, { children: raw('Updated 7 days ago') });
  expect(ok.querySelector('.sr')!.textContent).toBe('OK ');
  expect(ok.textContent).toBe('OK Updated 7 days ago');

  const { container: idle } = render(StatusDot, { tone: 'idle', children: raw('Not signed in') });
  expect(idle.querySelector('.sr')!.textContent).toBe('Idle ');
  expect(screen.getByText('Not signed in')).toBeTruthy();

  const { container: bad } = render(StatusDot, { tone: 'bad', children: raw('Could not load') });
  expect(bad.querySelector('.sr')!.textContent).toBe('Problem ');
  expect(bad.querySelector('.sd')!.classList.contains('bad')).toBe(true);
});
