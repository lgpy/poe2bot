import { untrack } from 'svelte';
import type { AppState } from './app-state.svelte';

/** Run `then` each time the site's data is replaced by newer data. Call while a component is
 * being set up. */
export function onNewData(app: AppState, then: () => void): void {
  let seen = app.data;
  $effect(() => {
    if (app.data === seen) return;
    seen = app.data;
    untrack(then);
  });
}
