import { render, screen, waitFor } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import { expect, test, vi } from 'vitest';
import { createAgent } from '@ui-sdk/svelte/agent';
import Checkbox from './Checkbox.svelte';
import CheckboxGroup from './CheckboxGroup.svelte';
import CheckboxTile from './CheckboxTile.svelte';
import Combobox from './Combobox.svelte';
import SegmentedControl from './SegmentedControl.svelte';
import Select from './Select.svelte';
import Slider from './Slider.svelte';
import Textarea from './Textarea.svelte';
import TextField from './TextField.svelte';

const agent = createAgent();
const items = [
  { value: 'ring', label: 'Ring' },
  { value: 'belt', label: 'Belt' },
];
const uniques = [
  { value: 'map', label: 'Map' },
  { value: 'boss', label: 'Boss' },
];
const text = (label: string) => createRawSnippet(() => ({ render: () => `<span>${label}</span>` }));

test('an agent finds every input by its label and can change them', async () => {
  const search = vi.fn();
  const itemText = vi.fn();
  const level = vi.fn();
  const slot = vi.fn();
  const player = vi.fn();
  const tier = vi.fn();
  const post = vi.fn();
  const mustHave = vi.fn();
  const ritual = vi.fn();

  render(TextField, { label: 'Search', value: '', onchange: search });
  render(Textarea, { label: 'Item text', value: '', onchange: itemText });
  render(Slider, { label: 'Level', value: 60, min: 0, max: 100, onchange: level });
  render(Select, { label: 'Slot', items, value: 'ring', onchange: slot });
  render(Combobox, { label: 'Player', items, value: 'ring', onchange: player });
  render(SegmentedControl, { label: 'Tier', items, value: 'ring', onchange: tier });
  render(Checkbox, { checked: false, onchange: post, children: text('Post it') });
  render(CheckboxGroup, { legend: 'Must-have uniques', items: uniques, value: ['map'], onchange: mustHave });
  render(CheckboxTile, { checked: false, onchange: ritual, children: text('Ritual') });

  await waitFor(() => expect(agent.snapshot()).toHaveLength(11));

  const components = agent.snapshot().filter((entry) => !entry.offPage && entry.component !== 'more');
  for (const entry of components) {
    expect(entry.label, `${entry.component} ${entry.ref} has no name`).toBeTruthy();
    expect(entry.actions.length, `${entry.component} ${entry.ref} takes no action`).toBeGreaterThan(0);
  }
  const labels = components.map((entry) => entry.label);
  for (const label of ['Search', 'Item text', 'Level', 'Slot', 'Player', 'Tier', 'Post it', 'Must-have uniques', 'Map', 'Boss', 'Ritual']) {
    expect(labels, `${label} is missing from the snapshot`).toContain(label);
  }

  const result = await agent.act({
    steps: [
      { ref: 'Search', action: 'setValue', args: ['Headhunter'] },
      { ref: 'Item text', action: 'setValue', args: ['WTS Headhunter 12ex'] },
      { ref: 'Level', action: 'setValue', args: [80] },
      { ref: 'Slot', action: 'setValue', args: ['Belt'] },
      { ref: 'Player', action: 'setValue', args: ['Belt'] },
      { ref: 'Tier', action: 'setValue', args: ['belt'] },
      { ref: 'Post it', action: 'setChecked', args: [true] },
      { ref: 'Boss', action: 'setChecked', args: [true] },
      { ref: 'Ritual', action: 'setChecked', args: [true] },
    ],
  });
  expect(result.ok, result.error?.message).toBe(true);

  expect(screen.getByRole('textbox', { name: 'Search' })).toHaveProperty('value', 'Headhunter');
  expect(search).toHaveBeenLastCalledWith('Headhunter');
  expect(screen.getByRole('textbox', { name: 'Item text' })).toHaveProperty('value', 'WTS Headhunter 12ex');
  expect(itemText).toHaveBeenLastCalledWith('WTS Headhunter 12ex');
  expect(screen.getByRole('status', { name: 'Level' }).textContent).toBe('80');
  expect(level).toHaveBeenLastCalledWith(80);
  expect(screen.getByRole('combobox', { name: 'Slot' }).textContent).toContain('Belt');
  expect(slot).toHaveBeenLastCalledWith('belt');
  expect(screen.getByRole('combobox', { name: 'Player' })).toHaveProperty('value', 'Belt');
  expect(player).toHaveBeenLastCalledWith('belt');
  expect(screen.getByRole('radio', { name: 'Belt' }).getAttribute('aria-checked')).toBe('true');
  expect(tier).toHaveBeenLastCalledWith('belt');
  expect(screen.getByRole('checkbox', { name: 'Post it' }).getAttribute('aria-checked')).toBe('true');
  expect(post).toHaveBeenLastCalledWith(true);
  expect(screen.getByRole('checkbox', { name: 'Boss' }).getAttribute('aria-checked')).toBe('true');
  expect(mustHave).toHaveBeenLastCalledWith(['map', 'boss']);
  expect(screen.getByRole('checkbox', { name: 'Ritual' }).getAttribute('aria-checked')).toBe('true');
  expect(ritual).toHaveBeenLastCalledWith(true);
});

test('an agent reads the choices of a list that only opens on a press', async () => {
  render(Select, { label: 'Slot', items, value: 'ring', onchange: () => {} });
  await waitFor(() => expect(agent.snapshot().filter((entry) => !entry.offPage)).toHaveLength(1));
  const found = await agent.query({ within: 'Slot' });
  if ('error' in found) throw new Error(found.error);
  expect(found[0]?.items?.map((item) => item.label)).toEqual(['Ring', 'Belt']);
});
