// What the home page says: how to join the league, and the bot's main commands.
import { ascLabel } from './classes';
import type { LeagueData } from './data';
import { currentBuild } from './players';

// The server's invite. While it's empty, the setup popup says the link is coming soon.
export const DISCORD_INVITE: string = 'https://discord.gg/bGWhgATDTe';

// A placeholder until the private league's invite exists. Put the real link here.
export const LEAGUE_INVITE = 'https://example.com/fat-ark-private-league';

export const JOIN_STEPS = [
  'Open the invite link and accept it.',
  'Make a new character.',
  'Choose the Fat Ark private league for that character.',
];

/** Each id names img/guide/<id>.gif and its still picture, <id>.png (rust/site/guide/). */
export const DEMOS = [
  { id: 'builds', tab: 'Builds', command: '/build add', text: 'Paste a pobb.in, poe.ninja or pastebin link. Then pick the uniques your build needs to work.' },
  { id: 'uniques', tab: 'Uniques', command: '/found', text: 'Copy it in game with Ctrl+C and paste it in #found-uniques. No item text? Use /found.' },
  { id: 'showcase', tab: 'Showcase', command: '/showcase add', text: 'Paste any item in #showcase, with a note if you like. Or use /showcase add. It appears on the website too.' },
  { id: 'farms', tab: 'Farms', command: '/farming', text: 'Pick what you are farming now. Untick it when you stop.' },
];

export interface HomePlayer {
  id: string;
  name: string;
  /** The class of the build they picked as playing, else of their ranked character, else of
   * their newest build, or '' with none. */
  cls: string;
  /** That one's ascendancy (else its class), or "No build yet". */
  label: string;
  /** Place among the players here, from 1; null while they're not on the ladder. */
  rank: number | null;
  /** Their highest ladder character's level, or null. */
  level: number | null;
}

/** Everyone still on the server: those on the ladder first, highest level first, then the rest
 * with what they last added. */
export function homePlayers(data: LeagueData): HomePlayer[] {
  const players = data.everyone
    .filter((p) => data.names.has(p.id))
    .map((p) => {
      // The ladder comes highest level first, so the first match is their best character.
      const place = data.ladder.findIndex((r) => r.id === p.id);
      const best = data.ladder[place];
      const builds = data.builds.filter((b) => b.id === p.id).sort((a, b) => a.name.localeCompare(b.name));
      const latest = currentBuild(builds);
      if (best) {
        // Their pick says what they play; rank and level are still the ladder's.
        const shown = latest?.playing ? latest : best;
        return { place, id: p.id, name: p.name, cls: shown.cls, label: shown.asc || shown.cls, level: best.level };
      }
      const main = latest ?? builds[0];
      return { place: Infinity, id: p.id, name: p.name, cls: latest?.cls ?? '', label: main ? ascLabel(main) : 'No build yet', level: null };
    });
  // The sort is stable, so players off the ladder stay in name order.
  players.sort((a, b) => (a.place === b.place ? 0 : a.place - b.place));
  return players.map(({ place, ...p }, i) => ({ ...p, rank: place === Infinity ? null : i + 1 }));
}
