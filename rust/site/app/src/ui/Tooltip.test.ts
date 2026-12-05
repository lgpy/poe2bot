import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { createRawSnippet } from 'svelte';
import { expect, test, vi } from 'vitest';
import TooltipFixture from '../test/fixtures/Tooltip.fixture.svelte';
import Tooltip from './Tooltip.svelte';

test('the text shows when focus reaches the trigger', async () => {
  const user = userEvent.setup();
  render(TooltipFixture, { text: '28 Nov 2026, 14:31' });

  await user.tab();
  await new Promise((resolve) => setTimeout(resolve, 200));

  const tip = document.querySelector('[data-slot="tooltip-content"]')!;
  expect(tip.textContent!.trim()).toBe('28 Nov 2026, 14:31');
  expect(tip.hasAttribute('hidden')).toBe(false);
});

test('a link stays a link when it is the trigger', () => {
  render(TooltipFixture, { text: 'League board' });

  const link = screen.getByRole('link', { name: 'The Director' });
  expect(link.tagName).toBe('A');
  expect(link.getAttribute('href')).toBe('#players');
  expect(document.querySelector('[data-slot="tooltip-trigger"]')!.tagName).toBe('A');
});

test('without a render snippet the trigger is a button named by its text, and Tab opens the tip', async () => {
  const user = userEvent.setup();
  const warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
  render(Tooltip, {
    text: 'Refreshed every minute',
    children: createRawSnippet(() => ({ render: () => '<span>Updated</span>' })),
  });

  const trigger = screen.getByRole('button', { name: 'Updated' });
  expect(trigger.tagName).toBe('BUTTON');
  expect(trigger.getAttribute('data-slot')).toBe('tooltip-trigger');
  expect(trigger.getAttribute('data-ui')).toBe('tooltip-trigger');

  await user.tab();
  await new Promise((resolve) => setTimeout(resolve, 200));

  const tip = document.querySelector('[data-slot="tooltip-content"]')!;
  expect(tip.textContent!.trim()).toBe('Refreshed every minute');
  expect(tip.hasAttribute('hidden')).toBe(false);
  expect(document.activeElement).toBe(trigger);

  expect(warn, warn.mock.calls.map((call) => String(call[0])).join('\n')).not.toHaveBeenCalled();
  warn.mockRestore();
});
