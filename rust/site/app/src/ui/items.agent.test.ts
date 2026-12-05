import { render, waitFor } from '@testing-library/svelte';
import { createAgent } from '@ui-sdk/svelte/agent';
import { createRawSnippet } from 'svelte';
import { expect, test, vi } from 'vitest';
import DataTable from './DataTable.svelte';
import FeedEntry from './FeedEntry.svelte';
import ItemCard from './ItemCard.svelte';

const agent = createAgent();
const onPage = () => agent.snapshot().filter((entry) => !entry.offPage && entry.component !== 'more');

const heads = [
  { key: 'unique', label: 'Unique' },
  { key: 'slot', label: 'Slot' },
  { key: 'found', label: 'Found', end: true },
];

const rows = createRawSnippet(() => ({
  render: () =>
    '<tr><td><span class="cell"><a href="#headhunter">Headhunter</a></span></td><td class="muted">Belt</td><td class="end">2</td></tr>',
}));

test('a card, a feed row and a table row offer an agent nothing unnamed', async () => {
  const opened = vi.fn();
  render(ItemCard, { name: 'Headhunter', base: 'Heavy Belt', slot: 'Belt', img: null, onopen: opened });
  render(FeedEntry, { name: 'Veil of the Night', img: null, meta: 'The Director', onopen: () => {} });
  render(DataTable, { heads, caption: 'Uniques found this league', children: rows });

  await waitFor(() => expect(onPage()).toHaveLength(2));

  for (const entry of onPage()) {
    expect(entry.label, `${entry.component} ${entry.ref} has no name`).toBeTruthy();
  }
  expect(onPage().map((entry) => entry.label)).toEqual(['Headhunter', 'Veil of the Night']);

  const result = await agent.act({ steps: [{ ref: 'Headhunter', action: 'press' }] });
  expect(result.ok, result.error?.message).toBe(true);
  expect(opened).toHaveBeenCalledOnce();
});
