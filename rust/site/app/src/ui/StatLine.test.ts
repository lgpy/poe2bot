import { render } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import StatLine from './StatLine.svelte';

test('each count is a list item with its label', () => {
  const { container } = render(StatLine, {
    stats: [{ value: 2, label: 'builds' }, { value: 4, label: 'nice to have' }],
  });
  const items = [...container.querySelectorAll('li')];
  expect(items.map((li) => li.textContent)).toEqual(['2 builds', '4 nice to have']);
  expect(items[0]!.querySelector('b')!.textContent).toBe('2');
});
