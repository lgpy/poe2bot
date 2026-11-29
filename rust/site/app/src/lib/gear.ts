// The Gear guide's slots, laid out like the in-game inventory, and what to look for on each.

// Priority 1 shows three chevrons, priority 2 shows two, priority 3 shows one.
export const PRIORITY_NAMES = { 1: 'Top priority', 2: 'Second priority', 3: 'Third priority' } as const;
export type GearMod = { text: string; priority: keyof typeof PRIORITY_NAMES; why: string };

export type Style = 'attack' | 'spell';
export const STYLES: { id: Style; name: string }[] = [
  { id: 'attack', name: 'Attack builds' },
  { id: 'spell', name: 'Spellcasting builds' },
];

export type SlotId = 'weapon' | 'helmet' | 'offhand' | 'amulet' | 'body' | 'ring' | 'gloves' | 'belt' | 'boots' | 'flask' | 'charm';
export const SLOT_NAMES: Record<SlotId, string> = {
  weapon: 'Weapon', helmet: 'Helmet', offhand: 'Off hand', amulet: 'Amulet', body: 'Body armour', ring: 'Ring',
  gloves: 'Gloves', belt: 'Belt', boots: 'Boots', flask: 'Flasks', charm: 'Charms',
};

/** A box in the inventory: its picture (img/guide/gear-<art>.png) and its place on a 572 by 478 grid. */
export type Box = { key: string; slot: SlotId; art: string; x: number; y: number; w: number; h: number };
export const GRID = { w: 572, h: 478 };
const box = (key: string, slot: SlotId, art: string, x: number, y: number, w: number, h: number): Box => ({ key, slot, art, x, y, w, h });
export const boxes = (style: Style): Box[] => [
  box('weapon', 'weapon', style === 'spell' ? 'wand' : 'bow', 19, 18, 111, 214),
  box('offhand', 'offhand', style === 'spell' ? 'focus' : 'offhand', 435, 22, 118, 210),
  box('helmet', 'helmet', 'helmet', 228, 8, 108, 107),
  box('body', 'body', 'body', 228, 127, 108, 158),
  box('belt', 'belt', 'belt', 228, 295, 108, 55),
  box('ring-left', 'ring', 'ring', 150, 176, 54, 54),
  box('ring-right', 'ring', 'ringb', 356, 176, 54, 54),
  box('amulet', 'amulet', 'amulet', 356, 110, 54, 55),
  box('gloves', 'gloves', 'gloves', 98, 243, 110, 107),
  box('boots', 'boots', 'boots', 356, 243, 110, 107),
  box('life-flask', 'flask', 'lifeflask', 125, 360, 55, 107),
  box('charm-1', 'charm', 'charma', 201, 388, 52, 52),
  box('charm-2', 'charm', 'charmb', 256, 388, 52, 52),
  box('charm-3', 'charm', 'charmc', 311, 388, 52, 52),
  box('mana-flask', 'flask', 'manaflask', 383, 360, 55, 107),
];

const mod = (text: string, priority: GearMod['priority'], why: string): GearMod => ({ text, priority, why });
const flat = mod('Flat additional damage', 1, 'The main source of your hit damage early on.');
const attackSpeed = mod('Attack speed', 3, 'More hits each second.');
const spellLevel = mod('+ Level of Spell Skills', 1, 'Makes your spell gems stronger.');
const spellDamage = mod('% increased Spell Damage', 2, 'A straight boost to your spells.');
const castSpeed = mod('Cast speed', 3, 'Cast more often.');
const moveSpeed = mod('Movement speed', 1, 'Faster clearing and easier dodging.');

const life = mod('Additional life', 1, 'Helps you survive hits.');
const resistances = mod('Resistances', 2, 'Cuts elemental damage you take.');
const LIFE_AND_RES = [life, resistances];
const ATTACK_OFFHAND: Section[] = [
  { title: 'Quiver', mods: [flat, mod('+ Level of Projectile Skills', 2, 'Makes your projectile skill gems stronger.'), attackSpeed] },
  { title: 'Shields', mods: [life, resistances, mod('+ Level of Melee Skills', 2, 'Makes your melee skill gems stronger.')] },
];

/** What each slot wants for itself; a slot left out gets LIFE_AND_RES. */
export const SLOT_MODS: Record<Style, Partial<Record<SlotId, GearMod[]>>> = {
  attack: {
    weapon: [flat, mod('% increased Physical Damage', 2, 'Scales the damage on the weapon.'), attackSpeed],
    gloves: [flat, attackSpeed],
    ring: [flat],
    boots: [moveSpeed],
    amulet: [mod('+ Level of Skills', 1, 'Makes your skill gems stronger.')],
  },
  spell: {
    weapon: [spellLevel, spellDamage, mod('Gain as extra elemental damage', 3, 'Adds damage on top of your spells.'), castSpeed],
    offhand: [spellLevel, spellDamage, mod('Elemental resistances', 2, 'Cuts elemental damage you take.')],
    amulet: [spellLevel],
    ring: [castSpeed],
    boots: [moveSpeed],
  },
};

/** A list in the slot's panel, under its own heading. */
export type Section = { title: string; mods: GearMod[] };

/** These list life and resistances under their own advice too. */
const ALSO_LIFE_AND_RES: SlotId[] = ['amulet', 'gloves', 'ring', 'boots'];

/** Slots that show plain lines, with no priority arrows. */
export const SLOT_LINES: Partial<Record<SlotId, string[]>> = {
  charm: ['Thawing Charm: grants immunity to freeze', 'Stone Charm: cannot be stunned', 'Silver Charm: your speed is unaffected by slows'],
};

/** Flasks and charms can't have life or resistances, so they get no ranked list. */
export const sections = (style: Style, slot: SlotId): Section[] => {
  if (style === 'attack' && slot === 'offhand') return ATTACK_OFFHAND;
  const mods = SLOT_MODS[style][slot] ?? (slot === 'flask' || slot === 'charm' ? undefined : LIFE_AND_RES);
  if (!mods) return [];
  const own = { title: 'Look for on this slot', mods };
  const also = SLOT_MODS[style][slot] && ALSO_LIFE_AND_RES.includes(slot);
  return also ? [own, { title: 'Always worth having', mods: LIFE_AND_RES }] : [own];
};
