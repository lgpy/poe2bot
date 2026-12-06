import { render, screen } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import SectionHeading from './SectionHeading.svelte';

test('a section heading is an h2 with its text and count', () => {
  render(SectionHeading, { text: 'Build-enabling', count: 4 });
  const heading = screen.getByRole('heading', { level: 2, name: /Build-enabling/ });
  expect(heading.tagName).toBe('H2');
  expect(heading.textContent).toBe('Build-enabling \u{b7} 4');
});

test('level 3 groups what sits inside a section', () => {
  const { container } = render(SectionHeading, { text: 'Body Armour', level: 3 });
  expect(screen.getByRole('heading', { level: 3, name: 'Body Armour' }).tagName).toBe('H3');
  expect(container.querySelector('h2')).toBeNull();
});

test('no count shows no count', () => {
  render(SectionHeading, { text: 'Recently found' });
  expect(screen.getByRole('heading', { level: 2 }).textContent).toBe('Recently found');
});

test('a tone colours the text without changing the heading', () => {
  const { container } = render(SectionHeading, { text: 'Nice to have', count: 5, tone: 'nice' });
  expect(container.querySelector('h2')!.classList.contains('nice')).toBe(true);
});
