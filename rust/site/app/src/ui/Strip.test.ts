import { render, screen } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import { expect, test } from 'vitest';
import Strip from './Strip.svelte';

test('it renders the text it is given, and the value keeps its own hook', () => {
  render(Strip, {
    children: createRawSnippet(() => ({
      render: () => '<span>1.0 launches in <span class="strip-value">6d 0h 54m</span></span>',
    })),
  });

  const strip = document.querySelector('.strip')!;
  expect(strip.textContent!.trim()).toBe('1.0 launches in 6d 0h 54m');
  expect(strip.querySelector('.strip-value')!.textContent).toBe('6d 0h 54m');
});
