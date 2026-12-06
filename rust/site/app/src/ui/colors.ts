// Class colours for the design system: muted so they sit inside the low-saturation palette.
// Used as a tint on avatars, chips and meters, never as a fill.
export const CLASS_COLORS: Record<string, string> = {
  warrior: '#a0574a',
  mercenary: '#a87a4c',
  huntress: '#a8955a',
  ranger: '#7d9160',
  druid: '#5d8a7b',
  monk: '#5f85a3',
  sorceress: '#6f7cb0',
  witch: '#8a72a6',
  duelist: '#9a9a9a',
  shadow: '#9a6a80',
};

// A class's colour by its name in any case, or undefined for none or an unknown one.
export const classColor = (cls: string): string | undefined => CLASS_COLORS[cls.toLowerCase()];

export type Rarity = 'unique' | 'rare' | 'magic' | 'normal';
