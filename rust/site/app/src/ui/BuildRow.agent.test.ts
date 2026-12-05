import { render, screen } from '@testing-library/svelte';
import { expect, test, vi } from 'vitest';
import { createAgent } from '@ui-sdk/svelte/agent';
import BuildRow from './BuildRow.svelte';

let approve = false;
const agent = createAgent({ allow: (step) => !step.confirm || approve });

const row = (more: Record<string, unknown> = {}) =>
  render(BuildRow, {
    name: 'Atlas',
    ascendancy: 'Gemling Legionnaire',
    uniqueCount: 2,
    classIcon: null,
    link: 'https://pobb.in/abc',
    playing: false,
    uniques: [
      { value: 'Mageblood', label: 'Mageblood' },
      { value: 'Original Sin', label: 'Original Sin' },
    ],
    needed: [],
    onsetplaying: () => {},
    onsaveneeded: () => {},
    onremove: () => {},
    ...more,
  });

test('an agent names every control and sets the build playing', async () => {
  const onsetplaying = vi.fn();
  row({ onsetplaying });

  const components = agent.snapshot().filter((entry) => !entry.offPage && entry.component !== 'more');
  for (const entry of components) {
    expect(entry.label, `${entry.component} ${entry.ref} has no name`).toBeTruthy();
  }
  const labels = components.map((entry) => entry.label);
  for (const label of ['Set as playing: Atlas', 'Build-enabling uniques for Atlas', 'Remove Atlas']) {
    expect(labels, `${label} is missing from the snapshot`).toContain(label);
  }

  const result = await agent.act({ steps: [{ ref: 'Set as playing', action: 'press' }] });
  expect(result.ok, result.error?.message).toBe(true);
  expect(onsetplaying).toHaveBeenCalledOnce();
});

test('an agent cannot remove a build until a person allows it', async () => {
  approve = false;
  const onremove = vi.fn();
  row({ onremove });
  expect(screen.queryByRole('group', { name: 'Confirm removing Atlas' })).toBeNull();

  const remove = {
    steps: [
      { ref: 'Remove Atlas', action: 'press' },
      { ref: 'Remove build: Atlas', action: 'press' },
    ],
  };

  const refused = await agent.act(remove);
  expect(refused.ok).toBe(false);
  expect(refused.error?.step, 'the opener should stand and only the confirm be refused').toBe(1);
  expect(onremove).not.toHaveBeenCalled();

  approve = true;
  const allowed = await agent.act(remove);
  expect(allowed.ok, allowed.error?.message).toBe(true);
  expect(onremove).toHaveBeenCalledOnce();
});
