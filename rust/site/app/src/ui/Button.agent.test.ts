import { render } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import { expect, test, vi } from 'vitest';
import { createAgent } from '@ui-sdk/svelte/agent';
import Button from './Button.svelte';
import Dialog from './Dialog.svelte';
import Tabs from './Tabs.svelte';

const text = (words: string) => createRawSnippet(() => ({ render: () => `<span>${words}</span>` }));
const panel = createRawSnippet((value: () => string) => ({ render: () => `<p>${value()} panel</p>` }));

test('an agent finds the controls by name and presses the button', async () => {
  const agent = createAgent();
  const pressed = vi.fn();

  render(Button, { onclick: pressed, children: text('Save build') });
  render(Tabs, {
    label: 'Bot commands',
    tabs: [
      { value: 'builds', label: 'Builds' },
      { value: 'uniques', label: 'Uniques' },
    ],
    value: 'builds',
    onchange: () => {},
    panel,
  });
  render(Dialog, { title: 'Get set up', trigger: 'Get set up', children: text('Step one') });

  const components = agent.snapshot().filter((entry) => !entry.offPage && entry.component !== 'more');
  for (const entry of components) {
    expect(entry.label, `${entry.component} ${entry.ref} has no name`).toBeTruthy();
  }
  const labels = components.map((entry) => entry.label);
  for (const label of ['Save build', 'Bot commands', 'Get set up']) {
    expect(labels, `${label} is missing from the snapshot`).toContain(label);
  }

  const result = await agent.act({ steps: [{ ref: 'Save build', action: 'press' }] });
  expect(result.ok, result.error?.message).toBe(true);
  expect(pressed).toHaveBeenCalledOnce();
});
