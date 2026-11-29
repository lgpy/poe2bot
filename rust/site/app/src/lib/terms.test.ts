import { describe, expect, it } from 'vitest';
import { labelTerms, modTerms, terms } from './terms';

// What the game underlines, read off in-game screenshots.
const marked = (parts: { text: string; term: boolean }[]) => parts.filter((p) => p.term).map((p) => p.text);

describe('terms', () => {
  it.each([
    ['Adds 11 to 20 Physical Damage to Attacks', ['Physical', 'Attacks']],
    ['Adds 1 to 62 Lightning damage to Attacks', ['Lightning', 'Attacks']],
    ['+116 to maximum Life', []],
    ['13% increased Rarity of Items found', ['Rarity of Items']],
    ['24% increased Critical Damage Bonus', ['Critical Damage Bonus']],
    ['+29 to Dexterity', ['Dexterity']],
    ['60% increased Armour, Evasion and Energy Shield', ['Armour', 'Evasion', 'Energy Shield']],
    ['+84 to Evasion Rating', ['Evasion']],
    ['25% reduced Attribute Requirements', ['Attribute']],
    ['+43% to Cold Resistance', ['Cold Resistance']],
  ])('underlines %s like the game', (text, expected) => {
    expect(marked(terms(text))).toEqual(expected);
    expect(terms(text).map((p) => p.text).join('')).toBe(text);
  });

  it("follows the game's wording when the bot knows it", () => {
    expect(marked(modTerms('+116 to maximum Life', '+116 to maximum Life'))).toEqual([]);
    expect(marked(modTerms('+5 to [x] Fire', ''))).toEqual(['Fire']);
    expect(marked(modTerms('10% chance to Block', '10% chance to [Block]'))).toEqual(['Block']);
    // A wording that doesn't match the line isn't trusted.
    expect(marked(modTerms('+29 to Dexterity', '+1 to [Spirit]'))).toEqual(['Dexterity']);
  });

  it('underlines the whole Evasion Rating property name', () => {
    expect(marked(labelTerms('Evasion Rating'))).toEqual(['Evasion Rating']);
  });
});
