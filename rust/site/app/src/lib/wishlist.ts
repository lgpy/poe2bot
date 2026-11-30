// The bot's wishlist API, for the signed-in player's own list.
import { safePath } from './data';

export interface Wish {
  name: string;
  base: string;
  slot: string;
  img: string | null;
  remaining: number;
  core: boolean;
  /** Added by name, and the builds that want it. */
  added: boolean;
  builds: string[];
}

export type Action = 'add' | 'remove' | 'restore' | 'found' | 'unfound' | 'priority';

export interface Answer {
  items: Wish[];
  note: string;
}

export class ApiError extends Error {
  readonly status: number;
  constructor(status: number, message: string) {
    super(message);
    this.status = status;
  }
}

const text = (v: unknown): string => (typeof v === 'string' ? v : '');

function readWish(v: unknown): Wish {
  const w = (v ?? {}) as Record<string, unknown>;
  return {
    name: text(w.name),
    base: text(w.base),
    slot: text(w.slot),
    img: safePath(w.image),
    remaining: Number(w.remaining) || 0,
    core: w.core === true,
    added: w.added === true,
    builds: Array.isArray(w.builds) ? w.builds.map(text) : [],
  };
}

async function ask(url: string, init: RequestInit): Promise<Record<string, unknown>> {
  let response: Response;
  let body: unknown;
  try {
    response = await fetch(url, init);
    body = await response.json();
  } catch {
    throw new ApiError(0, 'Couldn\u{2019}t reach the bot. Please try again.');
  }
  const answer = (body ?? {}) as Record<string, unknown>;
  if (!response.ok) throw new ApiError(response.status, text(answer.error) || 'Something went wrong. Please try again.');
  return answer;
}

function readAnswer(body: Record<string, unknown>): Answer {
  if (!Array.isArray(body.items)) throw new ApiError(0, 'Something went wrong. Please try again.');
  return { items: body.items.map(readWish), note: text(body.note) };
}

export const getWishlist = async (): Promise<Answer> => readAnswer(await ask('api/wishlist', { cache: 'no-store' }));

export const changeWishlist = async (action: Action, unique: string, core = false): Promise<Answer> =>
  readAnswer(
    await ask('api/wishlist', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ action, unique, core }),
    }),
  );

export async function suggest(typed: string): Promise<string[]> {
  const body = await ask(`api/uniques?q=${encodeURIComponent(typed)}`, { cache: 'no-store' });
  return Array.isArray(body.names) ? body.names.map(text) : [];
}
