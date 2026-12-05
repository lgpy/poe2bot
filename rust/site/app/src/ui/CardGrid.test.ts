import { render } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import { expect, test } from 'vitest';
import CardGrid from './CardGrid.svelte';

const cards = createRawSnippet(() => ({
  render: () => '<article class="c1">one</article>',
}));

test('the grid holds every child it is given', () => {
  const { container } = render(CardGrid, { children: cards });
  const grid = container.querySelector('.cg')!;
  expect([...grid.children].map((child) => child.className)).toEqual(['c1']);
});

test('the smallest column is 230px unless the caller asks for another', () => {
  const { container } = render(CardGrid, { children: cards });
  expect((container.querySelector('.cg') as HTMLElement).style.getPropertyValue('--cg-min')).toBe('230px');

  const narrow = render(CardGrid, { min: 180, children: cards });
  expect((narrow.container.querySelector('.cg') as HTMLElement).style.getPropertyValue('--cg-min')).toBe('180px');
});
