import { render, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, vi } from 'vitest';
import App from '../App.svelte';
import fixture from './fixtures/data.json';

export function serve(body: unknown = fixture, status = 200) {
  const fetch = vi.fn(async () => new Response(typeof body === 'string' ? body : JSON.stringify(body), { status }));
  vi.stubGlobal('fetch', fetch);
  return fetch;
}

/** The whole app on `hash`, once its data has arrived. */
export async function start(hash = '', body: unknown = fixture) {
  history.replaceState(null, '', `/${hash}`);
  const fetch = serve(body);
  render(App);
  await waitFor(() => expect(document.body.dataset.state).toBe('ready'));
  return { fetch, user: userEvent.setup() };
}
