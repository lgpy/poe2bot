import { render, screen, within } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import { expect, test } from 'vitest';
import FeedEntry from './FeedEntry.svelte';
import FeedList from './FeedList.svelte';

test('a feed is a list, its entries are list items', () => {
  const rows = createRawSnippet(() => ({ render: () => '<li class="fe">one</li>' }));
  const { container } = render(FeedList, { children: rows });
  const list = screen.getByRole('list');
  expect(list.tagName).toBe('UL');
  expect(list.getAttribute('role')).toBe('list');
  expect(list).toBe(container.querySelector('ul'));
  const items = within(list).getAllByRole('listitem');
  expect(items).toHaveLength(1);
  expect(items[0]!.className).toContain('fe');
});

test('an entry is one list item, meant for the feed list', () => {
  const { container } = render(FeedEntry, {
    name: 'Veil of the Night',
    img: null,
    meta: 'The Director \u{b7} 7 days ago',
    onopen: () => {},
  });
  const item = container.querySelector('li')!;
  expect(item.tagName).toBe('LI');
  expect(container.querySelectorAll('li')).toHaveLength(1);
  expect(container.querySelector('ul, ol')).toBeNull();
  expect(within(item).getByRole('button', { name: 'Veil of the Night' })).toBeTruthy();
  expect(item.textContent).toContain('The Director');
});

test('an entry with nowhere to go carries no button', () => {
  const { container } = render(FeedEntry, { name: 'Blood of the Warrior', img: null, meta: 'Bartholomew' });
  expect(container.querySelector('button')).toBeNull();
});

test('an entry can link out, with a rich meta line', () => {
  const meta = createRawSnippet(() => ({ render: () => '<span><a href="#player-p1">Lar Ping</a></span>' }));
  const { container } = render(FeedEntry, { name: 'Headhunter', img: null, meta, href: 'https://www.poe2wiki.net/wiki/Headhunter' });
  const link = within(container).getByRole('link', { name: 'Headhunter' });
  expect(link.getAttribute('target')).toBe('_blank');
  expect(link.getAttribute('rel')).toBe('noopener noreferrer');
  expect(within(container).getByRole('link', { name: 'Lar Ping' }).getAttribute('href')).toBe('#player-p1');
});
