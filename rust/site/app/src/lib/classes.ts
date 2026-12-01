import type { Build, LeagueData } from './data';

export const NO_ASC = 'No ascendancy yet';
export const UNKNOWN_CLASS = 'Unknown class';

/** cc-<class> sets a class's colour in CSS; only plain one-word names get one. */
export const ccClass = (name: string): string => (/^[a-z]+$/i.test(name) ? `cc-${name.toLowerCase()}` : '');

export const classIcon = (data: LeagueData, name: string): string | null =>
  data.classes.find((c) => c.name === name)?.icon ?? null;

/** The class a player was on at a time: their newest build added by then, else their oldest.
 * Without a time it's the build they're playing now, else their newest. Empty if they have no
 * build with a class. */
export function classAt(data: LeagueData, id: string, at: number | null): string {
  const mine = data.builds.filter((b) => b.id === id && b.cls).sort((a, b) => (a.added ?? 0) - (b.added ?? 0));
  const picked = at === null ? mine.find((b) => b.playing) : undefined;
  if (picked) return picked.cls;
  const before = mine.filter((b) => at === null || (b.added ?? 0) <= at);
  return (before.at(-1) ?? mine[0])?.cls ?? '';
}

/** A build's ascendancy, or its class while it has none. */
export const ascLabel = (b: Build): string => b.asc || `${b.cls || UNKNOWN_CLASS} \u{b7} ${NO_ASC}`;
