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
  /** The class they have most builds in, or '' with none. */
  mainClass: string;
}

export function mainClass(builds: readonly Build[]): string {
  const counts = new Map<string, number>();
  for (const b of builds) if (b.cls) counts.set(b.cls, (counts.get(b.cls) ?? 0) + 1);
  return [...counts].sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))[0]?.[0] ?? '';
}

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
