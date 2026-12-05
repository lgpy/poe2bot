import { render } from '@testing-library/svelte';
import { createAgent } from '@ui-sdk/svelte/agent';
import { expect, test } from 'vitest';
import Spinner from './Spinner.svelte';

const agent = createAgent();

const onPage = () => agent.snapshot().filter((entry) => !entry.offPage && entry.component !== 'more');

test('an agent finds the wait by the words shown beside it', () => {
  render(Spinner, { label: 'Signing in' });

  const labels = onPage().map((entry) => entry.label);
  expect(labels).toContain('Signing in');
  expect(labels).not.toContain('Loading');
});
