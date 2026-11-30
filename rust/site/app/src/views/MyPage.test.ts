import { render, screen, waitFor } from '@testing-library/svelte';
import { expect, test, vi } from 'vitest';
import App from '../App.svelte';
import fixture from '../test/fixtures/data.json';

const [id, name] = Object.entries(fixture.players)[0]!;
const signedIn = { signedIn: true, name, player: id };

/** The app on `hash`, with api/me answering `me`. */
async function open(hash: string, me: unknown) {
  history.replaceState(null, '', `/${hash}`);
  let current = me;
  const fetch = vi.fn(async (url: string) => {
    if (url === 'auth/logout') current = { signedIn: false };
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
  expect(screen.getByRole('main').textContent).toContain('Build-enabling');
  out.click();
  await waitFor(() => expect(signInLinks().length).toBeGreaterThan(0));
  expect(fetch).toHaveBeenCalledWith('auth/logout', { method: 'POST' });
});

test('someone outside the server is told why', async () => {
  await open('#signin-not-member', { signedIn: false });
  expect(screen.getByRole('alert').textContent).toContain('Not in the Discord server');
});
