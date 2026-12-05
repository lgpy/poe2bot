import { render, screen } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import StepList from './StepList.svelte';

const steps = [
  { key: 'map', text: 'Buy a map' },
  { key: 'door', text: 'Find the entrance' },
  { key: 'boss', text: 'Kill the boss' },
];

const numbers = (rows: Element[]) => rows.map((row) => row.querySelector('.n')!.textContent);
const lines = (rows: Element[]) => rows.map((row) => row.textContent);

test('each step is numbered in order', () => {
  const { container } = render(StepList, { steps });
  const rows = [...container.querySelectorAll('li')];
  expect(numbers(rows)).toEqual(['1', '2', '3']);
  expect(lines(rows)).toEqual(['1Buy a map', '2Find the entrance', '3Kill the boss']);
  expect(screen.getByRole('list').tagName).toBe('OL');
  expect(screen.getByRole('list').getAttribute('role')).toBe('list');
});

test('re-ordered steps keep their DOM nodes', async () => {
  const { container, rerender } = render(StepList, { steps });
  const before = [...container.querySelectorAll('li')];
  await rerender({ steps: [steps[2]!, steps[0]!, steps[1]!] });
  const after = [...container.querySelectorAll('li')];
  expect(after[0]).toBe(before[2]);
  expect(after[1]).toBe(before[0]);
  expect(after[2]).toBe(before[1]);
  expect(numbers(after)).toEqual(['1', '2', '3']);
  expect(after.map((row) => row.lastElementChild!.textContent)).toEqual([
    'Kill the boss',
    'Buy a map',
    'Find the entrance',
  ]);
});
