import { nameOf, type Build, type IconEntry, type Item, type LeagueData } from './data';

export interface PlayerInfo {
  id: string;
  name: string;
  builds: Build[];
  /** Still needed, split by how much this player wants it. */
  core: Item[];
  nice: Item[];
  farms: IconEntry[];
  /** "Class" or "Class . Ascendancy", once each. */
  classes: string[];
  /** The class of the build they're playing (else their newest), or '' with none. */
  mainClass: string;
}

/** The build with a class they picked as playing, else their newest. Undated ones count as oldest. */
export function currentBuild(builds: readonly Build[]): Build | undefined {
  const known = builds.filter((b) => b.cls);
  return known.find((b) => b.playing) ?? known.sort((a, b) => (b.added ?? 0) - (a.added ?? 0))[0];
}

export const mainClass = (builds: readonly Build[]): string => currentBuild(builds)?.cls ?? '';

/** What one player plays, still needs and farms. */
export function playerInfo(data: LeagueData, id: string): PlayerInfo {
  const builds = data.builds.filter((b) => b.id === id).sort((a, b) => a.name.localeCompare(b.name));
  const wants = (core: boolean) => data.items.filter((i) => i.wanters.some((w) => w.id === id && w.core === core));
  const classes = new Set(builds.filter((b) => b.cls).map((b) => (b.asc ? `${b.cls} \u{b7} ${b.asc}` : b.cls)));
  return {
    id,
    name: nameOf(data, id),
    builds,
    core: wants(true),
    nice: wants(false),
    farms: data.mechanics.filter((m) => data.farms.get(m.name)?.includes(id)),
    classes: [...classes].sort((a, b) => a.localeCompare(b)),
    mainClass: mainClass(builds),
  };
}

/** A player's counts for a stat line: builds, the two wishlist tiers and farms. */
export function statsOf(info: PlayerInfo): { value: number; label: string }[] {
  return [
    { value: info.builds.length, label: info.builds.length === 1 ? 'build' : 'builds' },
    { value: info.core.length, label: 'build-enabling' },
    { value: info.nice.length, label: 'nice to have' },
    { value: info.farms.length, label: info.farms.length === 1 ? 'farm' : 'farms' },
  ];
}
