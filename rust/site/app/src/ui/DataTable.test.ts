import { render, screen, within } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import { expect, test } from 'vitest';
import DataTable from './DataTable.svelte';

const body = (html: string) => createRawSnippet(() => ({ render: () => html }));

const heads = [
  { key: 'unique', label: 'Unique' },
  { key: 'slot', label: 'Slot' },
  { key: 'found', label: 'Found', end: true },
];

const rows = body(
  '<tr><td><span class="cell"><a href="#veil">Veil of the Night</a></span></td><td class="muted">Body Armour</td><td class="end">3</td></tr>',
);

test('each heading is a column header, with the numbers right-aligned', () => {
  const { container } = render(DataTable, { heads, children: rows });
  const cells = [...container.querySelectorAll('thead th')];
  expect(cells.map((th) => th.textContent)).toEqual(['Unique', 'Slot', 'Found']);
  expect(cells.map((th) => th.getAttribute('scope'))).toEqual(['col', 'col', 'col']);
  expect(cells.map((th) => th.classList.contains('end'))).toEqual([false, false, true]);
});

test('headings with the same words but different keys both render', () => {
  const twice = [
    { key: 'wanted', label: 'Player' },
    { key: 'found', label: 'Player' },
  ];
  expect(() => render(DataTable, { heads: twice, children: rows })).not.toThrow();
  expect(screen.getAllByRole('columnheader')).toHaveLength(2);
});

test('a group heading spans the row and says it groups columns', () => {
  const grouped = body(
    '<tr class="group"><th scope="colgroup" colspan="3">Flasks</th></tr>' +
      '<tr><td>Lavianga&#39;s Spirits</td><td class="muted">Flask</td><td class="end">0</td></tr>',
  );
  const { container } = render(DataTable, { heads, children: grouped });
  const group = container.querySelector('tr.group th')!;
  expect(group.getAttribute('scope')).toBe('colgroup');
  expect(group.getAttribute('colspan')).toBe(String(container.querySelectorAll('thead th').length));
});

test('a caption names the table without showing', () => {
  const { container } = render(DataTable, { heads, caption: 'Uniques found this league', children: rows });
  const caption = container.querySelector('caption')!;
  expect(caption.textContent).toBe('Uniques found this league');
  expect(screen.getByRole('table', { name: 'Uniques found this league' })).toBeTruthy();
  expect(container.querySelector('caption')).toBe(caption);
});

test('a row has one link, inside a cell, and the row itself takes no focus', () => {
  const { container } = render(DataTable, { heads, children: rows });
  const row = container.querySelector('tbody tr')!;
  expect(row.hasAttribute('tabindex')).toBe(false);
  const links = within(row as HTMLElement).getAllByRole('link');
  expect(links).toHaveLength(1);
  expect((links[0]!.closest('.cell'))!.parentElement!.tagName).toBe('TD');
});

test('a stacked table says so for the phone layout, and a plain one does not', () => {
  const stacked = render(DataTable, { heads, stack: true, children: rows });
  expect(stacked.container.querySelector('.tb')!.hasAttribute('data-stack')).toBe(true);
  expect(stacked.container.querySelectorAll('thead th')).toHaveLength(3);
  stacked.unmount();
  const plain = render(DataTable, { heads, children: rows });
  expect(plain.container.querySelector('.tb')!.hasAttribute('data-stack')).toBe(false);
});
