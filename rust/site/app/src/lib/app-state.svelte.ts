import { getContext, setContext } from 'svelte';
import { load, type LeagueData } from './data';
import { readMe, type Me } from './me';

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
