import type { Build, LeagueData } from './data';

export const NO_ASC = 'No ascendancy yet';
export const UNKNOWN_CLASS = 'Unknown class';

/** cc-<class> sets a class's colour in CSS; only plain one-word names get one. */
export const ccClass = (name: string): string => (/^[a-z]+$/i.test(name) ? `cc-${name.toLowerCase()}` : '');

export const classIcon = (data: LeagueData, name: string): string | null =>
  data.classes.find((c) => c.name === name)?.icon ?? null;

/** A build's ascendancy, or its class while it has none. */
export const ascLabel = (b: Build): string => b.asc || `${b.cls || UNKNOWN_CLASS} \u{b7} ${NO_ASC}`;
