// The bot's builds API, for the signed-in player's own builds.
import { ApiError, ask } from './api';
import { safeBuildUrl, type Build } from './data';

export interface BuildUnique {
  name: string;
  core: boolean;
}

export interface MyBuild {
  key: number;
  entry: Build;
  uniques: BuildUnique[];
}

export type BuildChange =
  | { action: 'add'; link: string; name: string }
  | { action: 'remove' | 'playing'; id: number }
  | { action: 'core'; id: number; names: string[] };

export interface BuildsAnswer {
  items: MyBuild[];
  note: string;
  /** The build an add just saved. */
  added: number | null;
}

type Loose = Record<string, unknown>;
const obj = (v: unknown): Loose => (v !== null && typeof v === 'object' ? (v as Loose) : {});
const text = (v: unknown): string => (typeof v === 'string' ? v : '');

function readBuild(v: unknown): MyBuild {
  const b = obj(v);
  const added = Date.parse(text(b.added));
  return {
    key: Number(b.id) || 0,
    entry: {
      id: '',
      p: '',
      name: text(b.name),
      cls: text(b.class),
      asc: text(b.ascendancy),
      link: safeBuildUrl(b.link),
      added: Number.isFinite(added) ? added : null,
      playing: b.playing === true,
    },
    uniques: (Array.isArray(b.uniques) ? b.uniques : []).map(obj).map((u) => ({ name: text(u.name), core: u.core === true })),
  };
}

function readAnswer(body: Loose): BuildsAnswer {
  if (!Array.isArray(body.items)) throw new ApiError(0, 'Something went wrong. Please try again.');
  return { items: body.items.map(readBuild), note: text(body.note), added: typeof body.added === 'number' ? body.added : null };
}

export const getBuilds = async (): Promise<BuildsAnswer> => readAnswer(await ask('api/builds', { cache: 'no-store' }));

export const changeBuilds = async (change: BuildChange): Promise<BuildsAnswer> =>
  readAnswer(
    await ask('api/builds', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(change),
    }),
  );
