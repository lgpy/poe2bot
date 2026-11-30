import { isPlayerKey, nameOf, type LeagueData } from './data';

// An empty hash is Home; #guide-<part> opens the guide at that part; #player-<key> is a player page.
const PAGES = ['home', 'guide', 'resources'] as const;
const TABS = ['leaderboard', 'wanted', 'builds', 'farms', 'players', 'showcase', 'found-all', 'me', 'signin-failed', 'signin-not-member'] as const;
export const GUIDE_PARTS = ['builds', 'gear', 'tips'] as const;

export type Page = (typeof PAGES)[number] | 'board';
export type Tab = (typeof TABS)[number];
export type GuidePart = (typeof GUIDE_PARTS)[number];
export interface Route {
  page: Page;
  /** The current board view; a player page counts as Players. */
  tab: Tab | null;
  player: string | null;
  guidePart: GuidePart | null;
}

const isOneOf = <T extends string>(options: readonly T[], v: string): v is T =>
  (options as readonly string[]).includes(v);

export function parseRoute(hash: string): Route {
  const h = hash.replace(/^#/, '');
  const player = h.startsWith('player-') ? h.slice('player-'.length) : null;
  const part = h.startsWith('guide-') ? h.slice('guide-'.length) : '';
  const guidePart = isOneOf(GUIDE_PARTS, part) ? part : null;
  const tab = player !== null ? 'players' : isOneOf(TABS, h) ? h : null;
  const page: Page = tab ? 'board' : guidePart ? 'guide' : isOneOf(PAGES, h) ? h : 'home';
  return { page, tab, player, guidePart };
}

export const playerKnown = (data: LeagueData, id: string): boolean =>
  isPlayerKey(id) && data.everyone.some((p) => p.id === id);

/** Null while a player page is still waiting for the data that names it. */
export function titleFor(route: Route, data: LeagueData | null): string | null {
  if (route.player !== null) {
    if (!data) return null;
    const who = playerKnown(data, route.player) ? nameOf(data, route.player) : 'Player not found';
    return `${who} \u{b7} Fat Ark League Board`;
  }
  if (route.tab === 'me' || route.tab?.startsWith('signin-')) return 'My page \u{b7} Fat Ark';
  if (route.page === 'guide') return 'New Player \u{b7} Fat Ark';
  if (route.page === 'resources') return 'Resources \u{b7} Fat Ark';
  if (route.page === 'board') return 'League Board \u{b7} Fat Ark';
  return 'Fat Ark League Board';
}

export class Router {
  current = $state.raw<Route>(parseRoute(location.hash));
  #onChange: (route: Route, moved: boolean) => void;

  /** `moved` is true for a navigation the player made, so focus should follow it. */
  constructor(onChange: (route: Route, moved: boolean) => void) {
    this.#onChange = onChange;
  }

  listen(): () => void {
    const changed = () => this.#sync(true);
    addEventListener('hashchange', changed);
    return () => removeEventListener('hashchange', changed);
  }

  /** Changes the view without moving focus: pushState fires no hashchange. */
  replaceView(hash: string): void {
    if (location.hash === hash) return;
    history.pushState(null, '', hash);
    this.#sync(false);
    window.scrollTo(0, 0);
  }

  #sync(moved: boolean): void {
    this.current = parseRoute(location.hash);
    this.#onChange(this.current, moved);
  }
}
