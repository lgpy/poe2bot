// What the home page says: how to join the league, and the bot's main commands.
import { ascLabel } from './classes';
import type { LeagueData } from './data';
import { mainClass } from './players';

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
  /** The class they have most builds in, or '' with none. */
  cls: string;
  /** Their ascendancy in that class (else the class), or "No build yet". */
  label: string;
}

/** Everyone still on the server, with what they mostly play. */
export function homePlayers(data: LeagueData): HomePlayer[] {
  return data.everyone
    .filter((p) => data.names.has(p.id))
    .map((p) => {
      const builds = data.builds.filter((b) => b.id === p.id).sort((a, b) => a.name.localeCompare(b.name));
      const cls = mainClass(builds);
      const main = builds.find((b) => b.cls === cls && b.asc) ?? builds.find((b) => b.cls === cls) ?? builds[0];
      return { id: p.id, name: p.name, cls, label: main ? ascLabel(main) : 'No build yet' };
    });
}
