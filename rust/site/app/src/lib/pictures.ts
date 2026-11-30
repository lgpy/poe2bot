// The bot downloads a new item's picture on its next website update, up to a minute or so
// after the item is added, so My page asks again for a while.
export const ASK_AGAIN_MS = 10_000;
export const MOST_ASKS = 12;

/**
 * Call `refresh` a while from now, and again each time the caller reports a picture still
 * missing. Returns a function for an effect's cleanup. Some items have no picture at all, so
 * it gives up after MOST_ASKS.
 */
export function waitForPictures() {
  let asks = 0;
  return {
    /** Start counting afresh, after something new was added. */
    reset: () => (asks = 0),
    next(missing: boolean, refresh: () => void): (() => void) | undefined {
      if (!missing || asks >= MOST_ASKS) return undefined;
      const timer = setTimeout(() => {
        asks += 1;
        refresh();
      }, ASK_AGAIN_MS);
      return () => clearTimeout(timer);
    },
  };
}
