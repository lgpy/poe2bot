import { getContext, setContext } from 'svelte';
import { load, type LeagueData } from './data';
import { readMe, type Me } from './me';

/** How often an open, visible page checks for newer data. */
export const REFRESH_MS = 30_000;
/** After a change on My page, when to look: the bot writes it out a few seconds later. */
export const AFTER_CHANGE_MS = [5_000, 12_000];

export class AppState {
  status = $state<'loading' | 'ready' | 'error'>('loading');
  data = $state.raw<LeagueData | null>(null);
  error = $state('');
  /** Ticks once a minute, so relative times stay fresh. */
  now = $state(Date.now());
  /** The top bar search, which is the Wishlist's search. */
  search = $state('');
  /** The Builds view's class filter. Filters live here so they survive a change of view. */
  buildsClass = $state('');
  playersQuery = $state('');
  showcaseQuery = $state('');
  showcaseSource = $state('');
  showcaseRarity = $state('');
  showcaseSlot = $state('');
  showcasePlayer = $state('');
  foundQuery = $state('');
  foundPlayer = $state('');
  wishlistTier = $state('all');
  wishlistSlot = $state('');
  wishlistPlayer = $state('');
  /** The idx of the item in the details drawer, or null while it's closed. */
  openItem = $state<number | null>(null);
  /** Whether closing the drawer sends focus back to what opened it. */
  returnFocus = $state(true);
  menuOpen = $state(false);
  searchOpen = $state(false);

  /** Who is signed in. Null where there's no sign-in, as on the Cloudflare copy. */
  me = $state.raw<Me | null>(null);

  async fetchMe(): Promise<void> {
    try {
      const r = await fetch('api/me', { cache: 'no-store' });
      this.me = r.ok ? readMe(await r.json()) : null;
    } catch {
      this.me = null;
    }
  }

  async signOut(): Promise<void> {
    try {
      await fetch('auth/logout', { method: 'POST' });
    } catch {
      // Asking again below shows whether it worked.
    }
    await this.fetchMe();
  }

  openDetails(idx: number): void {
    this.returnFocus = true;
    this.openItem = idx;
  }

  closeDetails(returnFocus: boolean): void {
    if (this.openItem === null) return;
    this.returnFocus = returnFocus;
    this.openItem = null;
  }

  #refreshing = false;
  #soon: ReturnType<typeof setTimeout>[] = [];

  /** Quietly swap in newer data, keeping what's showing if there is none or it can't be had. */
  async refresh(): Promise<void> {
    if (this.#refreshing || this.status === 'loading') return;
    this.#refreshing = true;
    try {
      const fresh = await this.#newer();
      if (fresh) this.#show(fresh);
    } catch {
      // Try again at the next check.
    } finally {
      this.#refreshing = false;
    }
  }

  async #newer(): Promise<LeagueData | null> {
    const have = this.data?.generatedAt ?? null;
    let r: Response | null = null;
    // Members get the bot's own copy, which is ahead of the published one.
    if (this.me?.signedIn) {
      r = await fetch(have === null ? 'api/data' : `api/data?since=${have}`, { cache: 'no-store' }).catch(() => null);
      if (r?.status === 204) return null;
      // The sign-in has ended, so let the page say so.
      if (r?.status === 401) await this.fetchMe();
    }
    // 'no-cache' asks whether the published file changed, without downloading it again.
    if (!r?.ok) r = await fetch('data.json', { cache: 'no-cache' });
    if (!r.ok) return null;
    const fresh = load(await r.json());
    if (fresh.generatedAt === null) return null;
    // The published copy can be behind what the bot has already sent.
    return have === null || fresh.generatedAt > have ? fresh : null;
  }

  #show(fresh: LeagueData): void {
    // The drawer knows its item by place, which may have moved.
    if (this.openItem !== null) {
      const name = this.data?.items[this.openItem]?.item;
      const at = fresh.items.findIndex((i) => i.item === name);
      if (at < 0) this.closeDetails(false);
      else this.openItem = at;
    }
    this.data = fresh;
    this.now = Date.now();
    this.status = 'ready';
  }

  /** Something was changed here, so look for it as soon as the bot has written it out. */
  changed(): void {
    this.stopLooking();
    this.#soon = AFTER_CHANGE_MS.map((ms) => setTimeout(() => void this.refresh(), ms));
  }

  stopLooking(): void {
    this.#soon.forEach(clearTimeout);
    this.#soon = [];
  }

  async fetchData(): Promise<void> {
    try {
      const r = await fetch('data.json', { cache: 'no-store' });
      if (!r.ok) throw new Error(`The data file answered HTTP ${r.status}.`);
      this.data = load(await r.json());
      this.now = Date.now();
      this.status = 'ready';
    } catch (err) {
      this.error =
        err instanceof SyntaxError
          ? 'The data file is not valid.'
          : (err instanceof Error && err.message) || 'Network error.';
      this.status = 'error';
    }
  }
}

const KEY = Symbol('app');
export const provideApp = (app: AppState): AppState => setContext(KEY, app);
export const useApp = (): AppState => getContext<AppState>(KEY);
