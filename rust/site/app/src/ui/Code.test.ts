import { render, screen } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import { expect, test } from 'vitest';
import Code from './Code.svelte';

test('code renders its text inside a code element', () => {
  render(Code, { children: createRawSnippet(() => ({ render: () => '/build add' })) });
  const code = screen.getByText('/build add');
  expect(code.tagName).toBe('CODE');
});
