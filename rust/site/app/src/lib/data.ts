// data.json: its shape (documented at the top of rust/src/site.rs) and how the page reads it.
// Every string in it is player- or wiki-controlled. Svelte escapes text; paths and links only
// reach an attribute through safePath(), safeUrl(), safeBuildUrl() or playerHref().

export interface DataJson {
  generated_at: string;
  slot_order: string[];
  players: Record<string, string>;
  avatars?: Record<string, string>;
  items: {
    name: string;
    base: string;
    item_class: string;
    slot: string;
    image: string | null;
    wiki_url: string | null;
    core: boolean;
    wanters: { player: string; remaining: number; core: boolean }[];
  }[];
  builds: { player: string; name: string; class: string; ascendancy: string; link: string | null; added?: string }[];
  classes: { name: string; icon: string | null }[];
  mechanics: { name: string; icon: string | null }[];
  farms: Record<string, string[]>;
  found: { player: string; name: string; image: string | null; wiki_url: string | null; at: string }[];
  showcase: {
    id: number;
    player: string;
    source: string;
    note: string;
    at: string;
    slot: string;
    image: string | null;
    item: ShowcaseItemJson;
  }[];
  ladder?: {
    changed_at: string | null;
    entries: { player: string; discord: string | null; character: string; class: string; ascendancy: string; level: number }[];
  };
}

export interface ShowcaseItemJson {
  item_class: string;
  rarity: string;
  name: string;
  base: string;
  props: { name: string; value: string; augmented: boolean }[];
  requires: string;
  requires_augmented: boolean;
  sockets: string;
  item_level: number | null;
  implicits: ModJson[];
  mods: ModJson[];
  flavour: string;
  corrupted: boolean;
}

interface ModJson {
  text: string;
  kind: string;
  tier?: number | null;
}

export interface Wanter {
  id: string;
  p: string;
  rem: number;
  core: boolean;
}
export interface Item {
  idx: number;
  item: string;
  base: string;
  cls: string;
  slot: string;
  img: string | null;
  wiki: string | null;
  core: boolean;
  wanters: Wanter[];
}
export interface Build {
  id: string;
  p: string;
  name: string;
  cls: string;
  asc: string;
  link: string | null;
  added: number | null;
  /** Its owner picked it as the one they're playing. */
  playing: boolean;
}
export interface IconEntry {
  name: string;
  icon: string | null;
}
export interface Found {
  id: string;
  name: string;
  img: string | null;
  wiki: string | null;
  at: number | null;
}
export type Rarity = 'normal' | 'magic' | 'rare' | 'unique';
export type ModKind = 'explicit' | 'implicit' | 'rune' | 'enchant' | 'fractured' | 'desecrated';
export interface Mod {
  text: string;
  kind: ModKind;
  tier: number | null;
  /** The text with the game's underlined words in [brackets], when its wording is known. */
  marked: string;
}
export interface Showcased {
  id: string;
  /** 'found' only appears in the bot's picture of a found unique's card. */
  source: 'crafted' | 'dropped' | 'found';
  note: string;
  at: number | null;
  slot: string;
  img: string | null;
  rarity: Rarity;
  name: string;
  base: string;
  cls: string;
  props: { name: string; value: string; aug: boolean }[];
  requires: string;
  reqAug: boolean;
  sockets: string;
  ilvl: number | null;
  implicits: Mod[];
  mods: Mod[];
  flavour: string;
  corrupted: boolean;
}
/** One character on the league ladder. */
export interface Ranked {
  /** The linked player's key, or empty. */
  id: string;
  /** Their Discord username; empty while the account isn't linked. */
  discord: string;
  character: string;
  cls: string;
  asc: string;
  level: number;
}
export interface PlayerRef {
  id: string;
  name: string;
}
export interface LeagueData {
  names: Map<string, string>;
  /** Player key -> their Discord picture, for those who have one. */
  avatars: Map<string, string>;
  slotOrder: string[];
  items: Item[];
  builds: Build[];
  classes: IconEntry[];
  mechanics: IconEntry[];
  farms: Map<string, string[]>;
  found: Found[];
  showcase: Showcased[];
  /** Highest level first, as the bot sends it. */
  ladder: Ranked[];
  ladderChangedAt: number | null;
  generatedAt: number | null;
  /** Players with a wishlist item or a build. */
  players: PlayerRef[];
  /** Everyone the site knows, farmers included. */
  everyone: PlayerRef[];
}

export const LEFT = '(left server)';

type Loose = Record<string, unknown>;
const obj = (v: unknown): Loose => (v !== null && typeof v === 'object' ? (v as Loose) : {});
const str = (v: unknown): string => (typeof v === 'string' ? v : v == null ? '' : String(v));
const int = (v: unknown): number => (Number.isFinite(Number(v)) ? Math.max(0, Math.floor(Number(v))) : 0);
const list = (v: unknown): unknown[] => (Array.isArray(v) ? v : []);
const time = (v: unknown): number | null => {
  const t = Date.parse(str(v));
  return Number.isFinite(t) ? t : null;
};

/** Only our own image folders: img/<folder>/<slug>.png */
export const safePath = (p: unknown): string | null =>
  typeof p === 'string' && /^img\/[a-z]+\/[a-z0-9-]+\.png$/.test(p) ? p : null;

const WIKI_HOST = 'www.poe2wiki.net';
/** Only https links to the PoE2 wiki. */
export function safeUrl(u: unknown): string | null {
  if (typeof u !== 'string' || !u) return null;
  try {
    const x = new URL(u);
    return x.protocol === 'https:' && x.hostname === WIKI_HOST && !x.username && !x.password ? x.href : null;
  } catch {
    return null;
  }
}

// The same allowlist the bot exports with, checked again in case data.json was tampered with.
export const BUILD_HOSTS: ReadonlySet<string> = new Set([
  'pobb.in',
  'poe.ninja',
  'www.poe.ninja',
  'pastebin.com',
  'maxroll.gg',
  'www.maxroll.gg',
  'mobalytics.gg',
  'www.mobalytics.gg',
]);
/** Build pages: https on exactly these hosts, no user info, no port. */
export function safeBuildUrl(u: unknown): string | null {
  if (typeof u !== 'string' || !u || /[\\\s]/.test(u)) return null;
  // The authority exactly as written (no user info, no port) must itself be an allowed host.
  const m = /^https:\/\/([^/?#@:]+)(?:[/?#]|$)/i.exec(u);
  if (!m || !BUILD_HOSTS.has(m[1]!.toLowerCase())) return null;
  try {
    const x = new URL(u);
    const ok = x.protocol === 'https:' && BUILD_HOSTS.has(x.hostname) && !x.username && !x.password && x.port === '';
    return ok ? x.href : null;
  } catch {
    return null;
  }
}

/** Player keys look like p3fa9c1d2e4; anything else gets no link. */
const KEY_RE = /^p[0-9a-f]{10}$/;
export const isPlayerKey = (id: string): boolean => KEY_RE.test(id);
export const playerHref = (id: string): string | null => (isPlayerKey(id) ? `#player-${id}` : null);

export const nameOf = (data: LeagueData, id: string): string => data.names.get(id) ?? LEFT;

const RARITIES = new Set<string>(['normal', 'magic', 'rare', 'unique']);
const KINDS = new Set<string>(['explicit', 'implicit', 'rune', 'enchant', 'fractured', 'desecrated']);
const mods = (v: unknown): Mod[] =>
  list(v)
    .map(obj)
    .map((m) => ({
      text: str(m.text),
      kind: (KINDS.has(str(m.kind)) ? str(m.kind) : 'explicit') as ModKind,
      tier: m.tier != null ? int(m.tier) : null,
      marked: str(m.marked),
    }))
    .filter((m) => m.text);

export function load(raw: unknown): LeagueData {
  if (raw === null || typeof raw !== 'object') throw new Error('The data file is not valid.');
  const d = raw as Loose;
  const names = new Map(Object.entries(obj(d.players)).map(([k, v]) => [k, str(v) || LEFT]));
  const name = (id: string) => names.get(id) ?? LEFT;

  const avatars = new Map(
    Object.entries(obj(d.avatars)).flatMap(([k, v]): [string, string][] => {
      const path = safePath(v);
      return path ? [[k, path]] : [];
    }),
  );

  const items: Item[] = list(d.items).map((entry, idx) => {
    const i = obj(entry);
    return {
      idx,
      item: str(i.name),
      base: str(i.base),
      cls: str(i.item_class),
      slot: str(i.slot) || 'Other',
      img: safePath(i.image),
      wiki: safeUrl(i.wiki_url),
      core: !!i.core,
      wanters: list(i.wanters)
        .map(obj)
        .map((w) => {
          const id = str(w.player);
          return { id, p: name(id), rem: int(w.remaining), core: !!w.core };
        }),
    };
  });

  const builds: Build[] = list(d.builds)
    .map(obj)
    .map((b) => {
      const id = str(b.player);
      return { id, p: name(id), name: str(b.name), cls: str(b.class), asc: str(b.ascendancy), link: safeBuildUrl(b.link), added: time(b.added), playing: b.playing === true };
    });

  const icons = (v: unknown): IconEntry[] =>
    list(v)
      .map(obj)
      .map((c) => ({ name: str(c.name), icon: safePath(c.icon) }))
      .filter((c) => c.name);
  const mechanics = icons(d.mechanics);
  const rawFarms = obj(d.farms);
  const farms = new Map(
    mechanics.map((m) => [m.name, Object.hasOwn(rawFarms, m.name) ? list(rawFarms[m.name]).map(str) : []]),
  );

  const found: Found[] = list(d.found)
    .map(obj)
    .map((f) => ({
      id: str(f.player),
      name: str(f.name),
      img: safePath(f.image),
      wiki: safeUrl(f.wiki_url),
      at: time(f.at),
    }))
    .filter((f) => f.name);

  const SOURCES = ['crafted', 'dropped', 'found'] as const;

  const showcase: Showcased[] = list(d.showcase)
    .map(obj)
    .map((s) => {
      const it = obj(s.item);
      return {
        id: str(s.player),
        source: SOURCES.find((v) => v === str(s.source)) ?? ('crafted' as const),
        note: str(s.note),
        at: time(s.at),
        slot: str(s.slot) || 'Other',
        img: safePath(s.image),
        rarity: (RARITIES.has(str(it.rarity)) ? str(it.rarity) : 'normal') as Rarity,
        name: str(it.name),
        base: str(it.base),
        cls: str(it.item_class),
        props: list(it.props)
          .map(obj)
          .map((p) => ({ name: str(p.name), value: str(p.value), aug: !!p.augmented }))
          .filter((p) => p.name),
        requires: str(it.requires),
        reqAug: !!it.requires_augmented,
        sockets: str(it.sockets),
        ilvl: it.item_level != null ? int(it.item_level) : null,
        implicits: mods(it.implicits),
        mods: mods(it.mods),
        flavour: str(it.flavour),
        corrupted: !!it.corrupted,
      };
    })
    .filter((s) => s.name);

  const rawLadder = obj(d.ladder);
  const ladder: Ranked[] = list(rawLadder.entries)
    .map(obj)
    .map((r) => ({
      id: str(r.player),
      discord: str(r.discord),
      character: str(r.character),
      cls: str(r.class),
      asc: str(r.ascendancy),
      level: int(r.level),
    }))
    .filter((r) => r.character);

  const ids = new Set([...items.flatMap((i) => i.wanters.map((w) => w.id)), ...builds.map((b) => b.id)]);
  const roster = (set: Iterable<string>): PlayerRef[] =>
    [...set]
      .map((id) => ({ id, name: name(id) }))
      .sort((a, b) => a.name.localeCompare(b.name) || a.id.localeCompare(b.id));
  const everyone = new Set([...names.keys(), ...ids, ...[...farms.values()].flat()]);

  return {
    names,
    avatars,
    slotOrder: list(d.slot_order).map(str),
    items,
    builds,
    classes: icons(d.classes),
    mechanics,
    farms,
    found,
    showcase,
    ladder,
    ladderChangedAt: time(rawLadder.changed_at),
    generatedAt: time(d.generated_at),
    players: roster(ids),
    everyone: roster([...everyone].filter(Boolean)),
  };
}
