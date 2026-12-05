import { render, screen } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import NavFixture from '../test/fixtures/Nav.fixture.svelte';

test('the top bar holds a brand, one site navigation and the end', () => {
  render(NavFixture);

  const header = document.querySelector('header')!;
  const brand = screen.getByRole('link', { name: 'Fat Ark, League Board' });
  const nav = screen.getAllByRole('navigation');

  expect(nav).toHaveLength(1);
  expect(nav[0]!.getAttribute('aria-label')).toBe('Site');
  expect(header.contains(brand)).toBe(true);
  expect(header.querySelector('.end')!.textContent).toBe('Updated 7 days ago');
  expect(header.contains(nav[0]!)).toBe(true);
});
