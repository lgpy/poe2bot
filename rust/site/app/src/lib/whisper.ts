// The in-game whisper a player copies from a showcase card to message the poster.
import type { LeagueData } from './data';

/** The poster's highest-level character on the ladder, or empty if they have none there. */
export const whisperTarget = (data: LeagueData, player: string): string =>
  (player && data.ladder.filter((r) => r.id === player).sort((a, b) => b.level - a.level)[0]?.character) || '';

/** Just the name, with a space after it so the player can type their message straight away. */
export const whisperText = (character: string): string => `@${character} `;
