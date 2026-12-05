import { render, screen } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import { expect, test } from 'vitest';
import ItemTooltip from './ItemTooltip.svelte';

const block = (html: string) => createRawSnippet(() => ({ render: () => html }));

const sections = [
  { key: 'implicit', block: block('<p class="implicit">+30 to maximum Life</p>') },
  { key: 'mods', block: block('<p><b>10%</b> increased Attack Speed</p>') },
  { key: 'flavour', block: block('<p class="flavour">A gift, freely given.</p>') },
];

test('one line between each pair of blocks, decorative so it is not announced', () => {
  const { container } = render(ItemTooltip, { name: 'Hate Idol', base: 'Solar Amulet', sections });
  expect(screen.queryAllByRole('separator')).toHaveLength(0);
  expect(container.querySelectorAll('[data-slot="separator"]')).toHaveLength(sections.length - 1);
});

test('each block prints its own lines', () => {
  render(ItemTooltip, { name: 'Hate Idol', base: 'Solar Amulet', rarity: 'rare', sections });
  const tooltip = screen.getByRole('article');
  expect(tooltip.textContent).toContain('Hate Idol');
  expect(tooltip.textContent).toContain('Solar Amulet');
  expect(screen.getByText('+30 to maximum Life').className).toBe('implicit');
  expect(screen.getByText('10%', { exact: false })).toBeTruthy();
  expect(tooltip.classList.contains('rare')).toBe(true);
});

test('one block needs no line', () => {
  const { container } = render(ItemTooltip, { name: 'Hate Idol', sections: [sections[0]!] });
  expect(container.querySelectorAll('[data-slot="separator"]')).toHaveLength(0);
});

test('a header snippet goes above the item header, and nothing sits there without one', () => {
  const header = block('<span>The Director</span>');
  const { container } = render(ItemTooltip, { name: 'Hate Idol', sections: [sections[0]!], header });
  const tooltip = container.querySelector('article')!;
  const head = tooltip.querySelector('.tt-head')!;
  expect(head.textContent).toBe('The Director');
  expect(tooltip.firstElementChild).toBe(head);
  expect(tooltip.textContent!.indexOf('The Director')).toBeLessThan(tooltip.textContent!.indexOf('Hate Idol'));
});

test('a tooltip without a header has no strip of its own', () => {
  const { container } = render(ItemTooltip, { name: 'Hate Idol', sections: [sections[0]!] });
  expect(container.querySelector('.tt-head')).toBeNull();
});
