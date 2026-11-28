import type { Item } from './data';

export const slotLabel = (slot: string): string => (slot === 'Offhand' ? 'Off-hand' : slot);

/** Slots the bot doesn't list go last. */
export function slotRank(order: readonly string[], slot: string): number {
  const i = order.indexOf(slot);
  return i < 0 ? order.length : i;
}

export const bySlot =
  (order: readonly string[]) =>
  (a: Item, b: Item): number =>
    slotRank(order, a.slot) - slotRank(order, b.slot) || a.slot.localeCompare(b.slot);
