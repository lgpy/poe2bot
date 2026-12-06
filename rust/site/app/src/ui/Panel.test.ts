import { render, screen } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import { expect, test } from 'vitest';
import Panel from './Panel.svelte';

const raw = (html: string) => createRawSnippet(() => ({ render: () => html }));

test('a panel is a plain div holding its content', () => {
  const { container } = render(Panel, { children: raw('<p>Everyday content.</p>') });
  const panel = container.querySelector('.panel')!;
  expect(panel.tagName).toBe('DIV');
  expect(panel.querySelector('.pb p')!.textContent).toBe('Everyday content.');
  expect(panel.querySelector('.pt')).toBeNull();
  expect(screen.queryByRole('heading')).toBeNull();
});

test('a title is a heading, a section one by default', () => {
  const { container } = render(Panel, { title: 'Weapon', padding: 'sm', children: raw('<p>Gear.</p>') });
  expect(screen.getByRole('heading', { level: 2, name: 'Weapon' }).tagName).toBe('H2');
  expect(container.querySelector('.pt')!.textContent).toBe('Weapon');
  expect(container.querySelector('.panel')!.classList.contains('p-sm')).toBe(true);
});

test('a panel inside a section titles itself lower', () => {
  const { container } = render(Panel, { title: 'Weapon', level: 3, children: raw('<p>Gear.</p>') });
  expect(screen.getByRole('heading', { level: 3, name: 'Weapon' }).tagName).toBe('H3');
  expect(container.querySelector('h2')).toBeNull();
});

test('a centred title is marked for its fading rule', () => {
  render(Panel, { title: 'Leaderboard', titleAlign: 'center', children: raw('<p>Rows.</p>') });
  const title = screen.getByRole('heading', { level: 2, name: 'Leaderboard' });
  expect(title.classList.contains('ta-center')).toBe(true);
});

test('a centred title is sized by its level, which the tag carries', () => {
  render(Panel, { title: 'Leaderboard', titleAlign: 'center', level: 3, children: raw('<p>Rows.</p>') });
  const title = screen.getByRole('heading', { level: 3, name: 'Leaderboard' });
  expect(title.tagName).toBe('H3');
  expect(title.classList.contains('ta-center')).toBe(true);
  expect(title.classList.contains('pt')).toBe(true);
});

test('a title starts left unless told otherwise', () => {
  const { container } = render(Panel, { title: 'Weapon', children: raw('<p>Gear.</p>') });
  expect(container.querySelector('.pt')!.classList.contains('ta-center')).toBe(false);
});

test('a focal panel says so in its classes', () => {
  const { container } = render(Panel, { variant: 'focal', children: raw('<p>Focal.</p>') });
  expect(container.querySelector('.panel')!.classList.contains('focal')).toBe(true);
});
