import { render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import App from '../App.svelte';
import fixture from '../test/fixtures/data.json';

const [id, name] = Object.entries(fixture.players)[0]!;
const signedIn = { signedIn: true, name, player: id };

const wish = { name: 'Headhunter', base: 'Heavy Belt', slot: 'Belt', image: null, remaining: 1, core: true, added: false, builds: ['Main'] };

/** The app on `hash`, with api/me answering `me` and one unique on the wishlist. */
async function open(hash: string, me: unknown) {
  history.replaceState(null, '', `/${hash}`);
  let current = me;
  let items = [wish];
  const fetch = vi.fn(async (url: string, init?: RequestInit) => {
    if (url === 'auth/logout') current = { signedIn: false };
    if (url === 'api/wishlist') {
      const change = init?.method === 'POST' ? JSON.parse(String(init.body)) : null;
      if (change?.action === 'add') return new Response('{"error":"Pick a unique from the suggestions."}', { status: 409 });
      if (change?.action === 'remove') items = [];
      if (change?.action === 'restore') items = [wish];
      return new Response(JSON.stringify({ items, note: change ? `did ${change.action}` : '' }));
    }
    return new Response(JSON.stringify(url === 'data.json' ? fixture : current));
  });
  vi.stubGlobal('fetch', fetch);
  render(App);
  await waitFor(() => expect(document.body.dataset.state).toBe('ready'));
  return fetch;
}

const signInLinks = () => document.querySelectorAll('a[href="auth/login"]');

test('a host without sign-in shows none of it', async () => {
  const fetch = await open('#home', '<!doctype html>');
  await waitFor(() => expect(fetch).toHaveBeenCalledTimes(2));
  expect(signInLinks()).toHaveLength(0);
  expect(document.querySelector('a[href="#me"]')).toBeNull();
});

test('signed out, there is a button to sign in', async () => {
  await open('#me', { signedIn: false });
  await waitFor(() => expect(signInLinks().length).toBeGreaterThan(0));
  expect(document.querySelector('nav a[href="#me"]')).toBeNull();
});

test('signed in, My page is yours and signing out ends it', async () => {
  const fetch = await open('#me', signedIn);
  const out = await screen.findByRole('button', { name: 'Sign out' });
  expect(document.querySelector('nav a[href="#me"]')).not.toBeNull();
  await screen.findByRole('button', { name: 'Remove Headhunter' });
  out.click();
  await waitFor(() => expect(signInLinks().length).toBeGreaterThan(0));
  expect(fetch).toHaveBeenCalledWith('auth/logout', { method: 'POST' });
});

test('someone outside the server is told why', async () => {
  await open('#signin-not-member', { signedIn: false });
  expect(screen.getByRole('alert').textContent).toContain('Not in the Discord server');
});

test('removing a unique can be undone', async () => {
  const fetch = await open('#me', signedIn);
  (await screen.findByRole('button', { name: 'Remove Headhunter' })).click();
  await screen.findByText('Your wishlist is empty.');
  expect(fetch).toHaveBeenCalledWith('api/wishlist', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ action: 'remove', unique: 'Headhunter', core: false }),
  });
  screen.getByRole('button', { name: 'Undo' }).click();
  await screen.findByRole('button', { name: 'Remove Headhunter' });
});

test('a refused change says why and keeps the list', async () => {
  await open('#me', signedIn);
  const box = await screen.findByRole('combobox', { name: 'Unique to add' });
  await userEvent.type(box, 'Nonsense{Enter}');
  await waitFor(() => expect(screen.getByRole('alert').textContent).toBe('Pick a unique from the suggestions.'));
  expect(screen.getByRole('button', { name: 'Remove Headhunter' })).toBeTruthy();
});
