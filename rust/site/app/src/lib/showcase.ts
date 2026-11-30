// The bot's showcase API, for the signed-in player's own items.
import { ApiError, ask } from './api';
import { load, type Showcased } from './data';

export interface Mine {
  /** The bot's id for the item, which changes are sent with. */
  key: number;
  entry: Showcased;
}

export interface ShowcaseAnswer {
  items: Mine[];
  note: string;
}

export type ShowcaseChange =
  | { action: 'add'; text: string; note: string; source: string; post: boolean }
  | { action: 'note'; id: number; note: string }
  | { action: 'remove'; id: number };

const BROKEN = 'Something went wrong. Please try again.';

/** Read one item the way the rest of the page reads data.json. */
function readItem(raw: unknown): Mine | null {
  const entry = load({ showcase: [raw] } as unknown as Parameters<typeof load>[0]).showcase[0];
  return entry ? { key: Number((raw as { id?: unknown }).id) || 0, entry } : null;
}

function readAnswer(body: Record<string, unknown>): ShowcaseAnswer {
  if (!Array.isArray(body.items)) throw new ApiError(0, BROKEN);
  return {
    items: body.items.map(readItem).filter((m) => m !== null),
    note: typeof body.note === 'string' ? body.note : '',
  };
}

const send = (url: string, body: unknown) =>
  ask(url, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) });

export const getShowcase = async (): Promise<ShowcaseAnswer> => readAnswer(await ask('api/showcase', { cache: 'no-store' }));

export const changeShowcase = async (change: ShowcaseChange): Promise<ShowcaseAnswer> =>
  readAnswer(await send('api/showcase', change));

export async function previewItem(text: string): Promise<Showcased> {
  const item = readItem((await send('api/showcase/preview', { text })).item);
  if (!item) throw new ApiError(0, BROKEN);
  return item.entry;
}
