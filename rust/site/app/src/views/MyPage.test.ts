import { render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import App from '../App.svelte';
import { ASK_AGAIN_MS, MOST_ASKS } from '../lib/pictures';
import fixture from '../test/fixtures/data.json';

const [id, name] = Object.entries(fixture.players)[0]!;
const signedIn = { signedIn: true, name, player: id };

const wish = { name: 'Headhunter', base: 'Heavy Belt', slot: 'Belt', image: null, remaining: 1, core: true, added: false, builds: ['Main'] };

const belt = {
  id: 0, player: id, source: 'dropped', note: '', at: '2026-11-28T12:00:00Z', slot: 'Belt', image: null,
  item: { item_class: 'Belts', rarity: 'unique', name: 'Headhunter', base: 'Heavy Belt', implicits: [], mods: [] },
};

/** The app on `hash`, with api/me answering `me` and one unique on the wishlist. */
async function open(hash: string, me: unknown) {
  history.replaceState(null, '', `/${hash}`);
  let current = me;
  let items = [wish];
  let showcased: unknown[] = [];
  let farms: string[] = [];
  const fetch = vi.fn(async (url: string, init?: RequestInit) => {
    if (url === 'api/showcase/preview') {
      return String(init?.body).includes('Rarity')
        ? new Response(JSON.stringify({ item: belt }))
        : new Response('{"error":"That doesn\u2019t look like an item."}', { status: 409 });
    }
    if (url === 'api/showcase') {
      const change = init?.method === 'POST' ? JSON.parse(String(init.body)) : null;
      if (change?.action === 'add') showcased = [{ ...belt, id: 5, note: change.note }];
      if (change?.action === 'remove') showcased = [];
      return new Response(JSON.stringify({ items: showcased, note: change ? `did ${change.action}` : '' }));
    }
    if (url.startsWith('api/data')) return new Response(null, { status: 204 });
    if (url === 'api/farms') {
      const change = init?.method === 'POST' ? JSON.parse(String(init.body)) : null;
      if (change) farms = change.farming ? [...farms, change.mechanic] : farms.filter((m) => m !== change.mechanic);
      return new Response(JSON.stringify({ farms, note: change ? `did ${change.mechanic}` : '' }));
    }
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
  await waitFor(() => expect(screen.getByRole('alert').textContent!.trim()).toBe('Pick a unique from the suggestions.'));
  expect(screen.getByRole('button', { name: 'Remove Headhunter' })).toBeTruthy();
});

test('an item is previewed, added, and removed only after confirming', async () => {
  const fetch = await open('#me', signedIn);
  const user = userEvent.setup();
  await user.click(await screen.findByRole('radio', { name: /^Showcase/ }));
  const add = await screen.findByRole('button', { name: 'Add to showcase' });
  const box = screen.getByRole('textbox', { name: 'Item text' });
  await user.type(box, 'hello');
  await waitFor(() => expect(screen.getByRole('alert').textContent).toContain('look like an item'), { timeout: 2000 });
  expect(add).toHaveProperty('disabled', true);
  await user.clear(box);
  await user.type(box, 'Rarity: Unique');
  await screen.findByRole('group', { name: 'Preview' }, { timeout: 2000 });
  await user.click(add);
  await screen.findByText('did add');
  expect(fetch).toHaveBeenCalledWith('api/showcase', expect.objectContaining({
    body: JSON.stringify({ action: 'add', text: 'Rarity: Unique', note: '', source: 'dropped', post: true }),
  }));
  await user.click(screen.getByRole('button', { name: 'Remove Headhunter' }));
  expect(screen.queryByText('did remove')).toBeNull();
  await user.click(screen.getByRole('button', { name: 'Remove item' }));
  await screen.findByText('did remove');
  expect(screen.getByRole('main').textContent).toContain('None yet.');
});

test('a missing picture is asked for again until it arrives', async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  try {
    const fetch = await open('#me', signedIn);
    await screen.findByRole('button', { name: 'Remove Headhunter' });
    const asks = () => fetch.mock.calls.filter(([url]) => url === 'api/wishlist').length;
    expect(asks()).toBe(1);
    await vi.advanceTimersByTimeAsync(ASK_AGAIN_MS * (MOST_ASKS + 3));
    // This one never gets a picture, so the page gives up.
    expect(asks()).toBe(1 + MOST_ASKS);
  } finally {
    vi.useRealTimers();
  }
});

const myBuild = (buildId: number, name: string, playing: boolean, added: string) => ({
  id: buildId, name, class: 'Monk', ascendancy: 'Invoker', link: null, added, playing,
  uniques: [{ name: 'Headhunter', core: false }],
});

test('builds can be added, picked as playing, and removed only after confirming', async () => {
  const base = await open('#me', signedIn);
  let builds = [myBuild(1, 'Old', false, '2026-01-01T00:00:00Z'), myBuild(2, 'New', false, '2026-02-01T00:00:00Z')];
  const sent: unknown[] = [];
  const other = base.getMockImplementation()!;
  base.mockImplementation(async (url: string, init?: RequestInit) => {
    if (url !== 'api/builds') return other(url, init);
    const change = init?.method === 'POST' ? JSON.parse(String(init.body)) : null;
    if (change) sent.push(change);
    if (change?.action === 'add') builds = [...builds, myBuild(3, 'Fresh', false, '2026-03-01T00:00:00Z')];
    if (change?.action === 'playing') builds = builds.map((b) => ({ ...b, playing: b.id === change.id }));
    if (change?.action === 'remove') builds = builds.filter((b) => b.id !== change.id);
    return new Response(JSON.stringify({ items: builds, note: change ? `did ${change.action}` : '', added: change?.action === 'add' ? 3 : null }));
  });
  const user = userEvent.setup();
  await user.click(await screen.findByRole('radio', { name: /^Builds/ }));
  await screen.findByText('Newest, so it counts for now');

  await user.type(screen.getByRole('textbox', { name: 'Build link or code' }), 'https://pobb.in/abc{Enter}');
  await user.click(await screen.findByRole('checkbox', { name: 'Headhunter' }));
  await user.click(screen.getByRole('button', { name: 'Save: Fresh' }));
  await screen.findByText('did core');

  await user.click(screen.getByRole('button', { name: 'Set as playing: Old' }));
  await screen.findByText('Playing now');
  expect(screen.queryByText('Newest, so it counts for now')).toBeNull();

  await user.click(screen.getByRole('button', { name: 'Remove New' }));
  expect(sent).toHaveLength(3);
  await user.click(screen.getByRole('button', { name: 'Remove build: New' }));
  await screen.findByText('did remove');
  expect(sent).toEqual([
    { action: 'add', link: 'https://pobb.in/abc', name: '' },
    { action: 'core', id: 3, names: ['Headhunter'] },
    { action: 'playing', id: 1 },
    { action: 'remove', id: 2 },
  ]);
});

test('farms are ticked and unticked one at a time', async () => {
  const fetch = await open('#me', signedIn);
  const user = userEvent.setup();
  const { name: farm } = fixture.mechanics[0]!;
  const box = await screen.findByRole('checkbox', { name: farm });
  expect(screen.getAllByRole('checkbox')).toHaveLength(fixture.mechanics.length);
  for (const farming of [true, false]) {
    await user.click(box);
    await waitFor(() => expect(fetch).toHaveBeenCalledWith('api/farms', expect.objectContaining({ body: JSON.stringify({ mechanic: farm, farming }) })));
    await waitFor(() => expect(box).toHaveProperty('disabled', false));
    expect(box).toHaveProperty('checked', farming);
  }
});
