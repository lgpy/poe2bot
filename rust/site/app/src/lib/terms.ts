// The words the game underlines on an item (the ones it explains on hover). Copied item text
// doesn't mark them, so they're matched from this list. Add any the game shows that we miss.
// Longer terms go before the words they start with, so "Cold Resistance" wins over "Cold".
const TERMS = [
  // Resistances
  '(?:Fire|Cold|Lightning|Chaos) Resistances?', 'Elemental Resistances?',
  // Damage
  'Physical', 'Fire', 'Cold', 'Lightning', 'Chaos', 'Attacks', 'Critical Damage Bonus',
  // Defences. In a modifier only "Evasion" is underlined, not "Evasion Rating".
  'Armour', 'Evasion', 'Energy Shield',
  // Attributes
  'Str', 'Dex', 'Int', 'Strength', 'Dexterity', 'Intelligence', 'Attributes?',
  'Rarity of Items', 'Quality', 'Corrupted',
];

const PATTERN = new RegExp(`\\b(${TERMS.join('|')})\\b`, 'g');

export interface Part {
  text: string;
  term: boolean;
}

/** `text` cut into plain stretches and underlined terms, in order. */
export function terms(text: string): Part[] {
  // Splitting on a captured group puts the matches at the odd positions.
  return text
    .split(PATTERN)
    .map((part, i) => ({ text: part, term: i % 2 === 1 }))
    .filter((part) => part.text !== '');
}

/** A modifier line. `marked` is the game's own wording, with its underlines in [brackets];
 *  the list above is only used when the bot didn't know the wording. */
export function modTerms(text: string, marked: string): Part[] {
  if (marked.replace(/[[\]]/g, '') !== text) return terms(text);
  return marked
    .split(/\[([^\]]*)\]/)
    .map((part, i) => ({ text: part, term: i % 2 === 1 }))
    .filter((part) => part.text !== '');
}

/** A property's name. Here the game underlines "Evasion Rating" as a whole. */
export function labelTerms(name: string): Part[] {
  return name === 'Evasion Rating' ? [{ text: name, term: true }] : terms(name);
}
