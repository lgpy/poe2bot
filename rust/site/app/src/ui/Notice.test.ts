import { render, screen } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import { expect, test } from 'vitest';
import Notice from './Notice.svelte';

const raw = (html: string) => createRawSnippet(() => ({ render: () => html }));

test('a notice on first paint has no role, like an error already on the page', () => {
  const { container } = render(Notice, { title: 'Campaign gearing only.', children: raw('Gear for the story.') });
  expect(screen.queryByRole('note')).toBeNull();
  expect(screen.queryByRole('alert')).toBeNull();
  expect(screen.queryByRole('status')).toBeNull();
  expect(container.querySelector('.nt')!.getAttribute('role')).toBeNull();
  expect(screen.getByText('Gear for the story.')).toBeTruthy();
});

test('a live danger notice interrupts', () => {
  const { container } = render(Notice, { tone: 'danger', live: true, title: 'This cannot be undone.', children: raw('Removing a build clears its uniques.') });
  const alert = screen.getByRole('alert');
  expect(alert.textContent).toContain('Removing a build clears its uniques.');
  expect(container.querySelector('.nt')!.classList.contains('danger')).toBe(true);
});

test('a live info notice waits its turn', () => {
  render(Notice, { live: true, title: 'Heads up.', children: raw('Paste it in.') });
  expect(screen.getByRole('status')).toBeTruthy();
  expect(screen.queryByRole('alert')).toBeNull();
});

test('a danger notice that is not live says nothing new', () => {
  render(Notice, { tone: 'danger', title: 'Not live.', children: raw('Just a note.') });
  expect(screen.queryByRole('note')).toBeNull();
  expect(screen.queryByRole('alert')).toBeNull();
});

test('block content is allowed inside', () => {
  const { container } = render(Notice, { children: raw('<div><p>One paragraph.</p><ul><li>One item.</li></ul></div>') });
  const body = container.querySelector('.nt > .bd')!;
  expect(body.tagName).toBe('DIV');
  expect(body.querySelector('p')!.textContent).toBe('One paragraph.');
  expect(body.querySelectorAll('li')).toHaveLength(1);
});
