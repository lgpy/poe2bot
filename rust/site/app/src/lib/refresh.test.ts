import { expect, test, vi } from 'vitest';
import fixture from '../test/fixtures/data.json';
import { AppState } from './app-state.svelte';

const at = (generated_at: string) => ({ ...fixture, generated_at });
const old = at('2026-01-01T00:00:00Z');
const newer = at('2026-01-02T00:00:00Z');

/** An app already showing `old`, with each address answering as `answers` says. */
async function showing(answers: Record<string, () => Response>) {
  const asked: string[] = [];
  vi.stubGlobal('fetch', async (url: string) => {
    asked.push(url);
    return answers[url.split('?')[0]!]!();
  });
  const app = new AppState();
  const served = answers['data.json'];
  answers['data.json'] = () => new Response(JSON.stringify(old));
  await app.fetchData();
  if (served) answers['data.json'] = served;
  asked.length = 0;
  return { app, asked };
}

const json = (body: unknown) => () => new Response(JSON.stringify(body));
const stamp = (data: { generated_at: string }) => Date.parse(data.generated_at);

test('newer data replaces what is showing, and older data never does', async () => {
  const answers = { 'data.json': json(newer) };
  const { app } = await showing(answers);
  await app.refresh();
  expect(app.data?.generatedAt).toBe(stamp(newer));
  answers['data.json'] = json(old);
  await app.refresh();
  expect(app.data?.generatedAt).toBe(stamp(newer));
});

test('a failed check keeps the page as it was', async () => {
  const { app } = await showing({ 'data.json': () => new Response('nope', { status: 500 }) });
  const before = app.data;
  await app.refresh();
  expect(app.data).toBe(before);
  expect(app.status).toBe('ready');
});

test('members ask the bot, and fall back to the published file', async () => {
  const answers = {
    'api/data': () => new Response(null, { status: 204 }),
    'data.json': json(newer),
  };
  const { app, asked } = await showing(answers);
  app.me = { signedIn: true, name: 'A', player: 'p' };
  await app.refresh();
  expect(asked).toEqual([`api/data?since=${stamp(old)}`]);
  expect(app.data?.generatedAt).toBe(stamp(old));
  answers['api/data'] = () => new Response('{}', { status: 502 });
  await app.refresh();
  expect(app.data?.generatedAt).toBe(stamp(newer));
});

test('the open item stays the same one when the list moves', async () => {
  const moved = { ...newer, items: [...fixture.items].reverse() };
  const { app } = await showing({ 'data.json': json(moved) });
  app.openDetails(0);
  const name = app.data!.items[0]!.item;
  await app.refresh();
  expect(app.data!.items[app.openItem!]!.item).toBe(name);
});
