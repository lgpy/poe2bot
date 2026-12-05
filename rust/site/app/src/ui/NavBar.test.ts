import { render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import NavFixture from '../test/fixtures/Nav.fixture.svelte';

const landmarks = () => screen.getAllByRole('navigation');
const panelLinks = () => [...document.querySelectorAll('[data-slot="navigation-menu-content"] a')] as HTMLAnchorElement[];
const focused = () => document.activeElement?.textContent?.trim();

test('the site has one navigation landmark', () => {
  render(NavFixture);

  expect(landmarks()).toHaveLength(1);
  expect(landmarks()[0]!.getAttribute('aria-label')).toBe('Site');
});

test('a label renames the landmark', () => {
  render(NavFixture, { label: 'Sections' });

  expect(screen.getByRole('navigation', { name: 'Sections' })).toBeTruthy();
});

test('its links are ordinary links with hrefs', () => {
  render(NavFixture);

  expect(screen.getByRole('link', { name: 'Home' }).getAttribute('href')).toBe('#home');
  expect(screen.getByRole('link', { name: 'Guide' }).getAttribute('href')).toBe('#guide');
  expect(screen.getByRole('button', { name: /League/ }).getAttribute('aria-expanded')).toBe('false');
});

test('a group opens from the keyboard, and Escape gives focus back to its trigger', async () => {
  const user = userEvent.setup();
  render(NavFixture);

  const trigger = screen.getByRole('button', { name: /League/ });
  trigger.focus();
  await user.keyboard('{Enter}');
  await waitFor(() => expect(trigger.getAttribute('aria-expanded')).toBe('true'));
  expect(panelLinks().map((a) => a.getAttribute('href'))).toEqual(['#leaderboard', '#players']);

  await user.keyboard('{Escape}');
  await waitFor(() => expect(trigger.getAttribute('aria-expanded')).toBe('false'));
  expect(document.activeElement).toBe(trigger);
});

test('Left and Right arrows move between the items and stop at the ends', async () => {
  const user = userEvent.setup();
  render(NavFixture);

  screen.getByRole('link', { name: 'Home' }).focus();
  await user.keyboard('{ArrowRight}');
  expect(focused()).toBe('League');
  await user.keyboard('{ArrowRight}');
  expect(focused()).toBe('Guide');
  await user.keyboard('{ArrowRight}');
  expect(focused()).toBe('Guide');

  await user.keyboard('{ArrowLeft}');
  expect(focused()).toBe('League');
  await user.keyboard('{ArrowLeft}');
  expect(focused()).toBe('Home');
  await user.keyboard('{ArrowLeft}');
  expect(focused()).toBe('Home');
});

test('Home and End go to the first and last item', async () => {
  const user = userEvent.setup();
  render(NavFixture);

  screen.getByRole('button', { name: /League/ }).focus();
  await user.keyboard('{End}');
  expect(focused()).toBe('Guide');
  await user.keyboard('{Home}');
  expect(focused()).toBe('Home');
});

test('Tab visits each item in the bar once, in order', async () => {
  const user = userEvent.setup();
  render(NavFixture);

  const bar = landmarks()[0]!;
  const visited: string[] = [];
  for (let press = 0; press < 12; press++) {
    await user.tab();
    if (bar.contains(document.activeElement)) visited.push(focused()!);
    else if (visited.length > 0) break;
  }

  expect(visited).toEqual(['Home', 'League', 'Guide']);
});

test('the current page is marked, and its group is marked with it', async () => {
  const user = userEvent.setup();
  render(NavFixture, { current: 'leaderboard' });
  const trigger = screen.getByRole('button', { name: /League/ });
  trigger.focus();
  await user.keyboard('{Enter}');
  await waitFor(() => expect(panelLinks()).toHaveLength(2));

  const current = document.querySelector('[data-slot="navigation-menu-link"][aria-current="page"]');
  expect(current!.getAttribute('href')).toBe('#leaderboard');
  expect(current!.hasAttribute('data-current')).toBe(true);

  const groups = [...document.querySelectorAll('[data-slot="navigation-menu-item"][data-current]')];
  expect(groups).toHaveLength(1);
  expect(groups[0]!.textContent).toContain('League');
});

test('a page that is not open has no mark on it', () => {
  render(NavFixture, { current: 'home' });

  expect(screen.getByRole('link', { name: 'Home' }).getAttribute('aria-current')).toBe('page');
  expect(screen.getByRole('link', { name: 'Guide' }).hasAttribute('aria-current')).toBe(false);
  expect(document.querySelectorAll('[data-slot="navigation-menu-item"][data-current]')).toHaveLength(0);
});
