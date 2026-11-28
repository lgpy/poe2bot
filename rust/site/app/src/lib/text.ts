export const plural = (n: number, word: string): string => `${n} ${word}${n === 1 ? '' : 's'}`;

export function relTime(ms: number, now: number): string {
  const s = Math.max(0, Math.round((now - ms) / 1000));
  if (s < 45) return 'just now';
  const m = Math.round(s / 60);
  if (m < 60) return `${m} min ago`;
  const h = Math.round(m / 60);
  if (h < 24) return `${plural(h, 'hour')} ago`;
  return `${plural(Math.round(h / 24), 'day')} ago`;
}

/** m-<slug> sets a farm mechanic's colour in CSS. */
export function mechClass(name: string): string {
  const slug = name.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');
  return slug ? `m-${slug}` : '';
}

const SINGULARS: Record<string, string> = {
  'Body Armours': 'Body Armour',
  Boots: 'Boots',
  Gloves: 'Gloves',
  Staves: 'Staff',
  Quarterstaves: 'Quarterstaff',
  Foci: 'Focus',
};
/** "Amulets" is an item class; one of them is an "Amulet". */
export const singular = (itemClass: string): string =>
  Object.hasOwn(SINGULARS, itemClass) ? SINGULARS[itemClass]! : itemClass.replace(/ies$/, 'y').replace(/([^s])s$/, '$1');
