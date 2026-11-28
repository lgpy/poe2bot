import { fireEvent, screen, waitFor, within } from '@testing-library/svelte';
import { afterEach, expect, test, vi } from 'vitest';
import { start } from '../test/start';

const main = () => screen.getByRole('main');
const text = (el: Element) => el.textContent!.replace(/\s+/g, ' ').trim();
const contents = () => within(screen.getByRole('navigation', { name: 'On this page' }));
const highlighted = () => [...main().querySelectorAll('.toc a.on')].map(text);
const heading = (name: string) => screen.getByRole('heading', { level: 2, name });

afterEach(() => void vi.restoreAllMocks());

test('all three parts are on the page, under the ids the addresses use', async () => {
  await start('#guide');
  expect(['g-builds', 'g-gear', 'g-tips'].map((id) => text(document.getElementById(id)!.querySelector('h2')!))).toEqual([
    'Recommended builds for new players',
    'Gear: key modifiers to look for in the campaign',
    'Campaign tips',
  ]);
  expect(contents().getAllByRole('link').map((a) => a.getAttribute('href'))).toEqual(['#guide-builds', '#guide-gear', '#guide-tips']);
  expect(highlighted()).toEqual(['Recommended builds']);
});

test('the gear table names each priority for screen readers', async () => {
  await start('#guide');
  const rows = [...main().querySelectorAll('.gtable tbody tr')];
  expect(rows).toHaveLength(5);
  expect([...rows[0]!.querySelectorAll('.chev')].map((c) => c.getAttribute('aria-label'))).toEqual(['Top priority', 'Second priority']);
  expect(rows[0]!.querySelectorAll('use')[1]!.getAttribute('href')).toBe('#chevrons-2');
});

test('external links open safely', async () => {
  await start('#guide');
  const external = [...main().querySelectorAll('.gtips a')];
  expect(external).toHaveLength(2);
  for (const a of external) expect(a.getAttribute('rel')).toBe('noopener noreferrer');
});

test('an address naming a part scrolls to it and highlights it', async () => {
  const scroll = vi.spyOn(Element.prototype, 'scrollIntoView');
  await start('#guide-tips');
  expect(highlighted()).toEqual(['Campaign tips']);
  await waitFor(() => expect(scroll.mock.contexts.some((el) => (el as Element).id === 'g-tips')).toBe(true));
});

test('following the menu moves focus to that part', async () => {
  const { user } = await start('#guide');
  await user.click(contents().getByRole('link', { name: 'Gear to look for' }));
  await waitFor(() => expect(document.activeElement).toBe(heading('Gear: key modifiers to look for in the campaign')));
  expect(highlighted()).toEqual(['Gear to look for']);
});

test('scrolling highlights the part being read', async () => {
  await start('#guide');
  const tops: Record<string, number> = { 'g-builds': -500, 'g-gear': 100, 'g-tips': 600 };
  vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(function (this: Element) {
    return { top: tops[this.id] ?? 0 } as DOMRect;
  });
  vi.spyOn(document.documentElement, 'scrollHeight', 'get').mockReturnValue(5000);
  await fireEvent.scroll(window);
  expect(highlighted()).toEqual(['Gear to look for']);
});
