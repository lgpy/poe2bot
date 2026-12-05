import { render } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import Kbd from './Kbd.svelte';

test('a key renders in a kbd element', () => {
  const { container } = render(Kbd, { key: 'Ctrl' });
  const kbd = container.querySelector('.kb')!;
  expect(kbd.tagName).toBe('KBD');
  expect(kbd.textContent).toBe('Ctrl');
});
