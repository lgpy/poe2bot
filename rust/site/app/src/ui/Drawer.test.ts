import { render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { createRawSnippet } from 'svelte';
import { expect, test, vi } from 'vitest';
import Drawer from './Drawer.svelte';

const body = (words: string) => createRawSnippet(() => ({ render: () => `<p>${words}</p>` }));
const props = {
  title: 'Headhunter',
  titleTone: 'unique' as const,
  description: 'Heavy Belt',
  children: body('Wanted by 1'),
};

test('a controlled drawer follows its open prop, and opens again after closing', async () => {
  const onclose = vi.fn();
  const { rerender } = render(Drawer, { ...props, open: true, onclose });

  const drawer = await screen.findByRole('dialog', { name: 'Headhunter' });
  expect(drawer.classList.contains('ui-drw')).toBe(true);

  await rerender({ ...props, open: false, onclose });
  await new Promise((resolve) => setTimeout(resolve, 50));
  expect(screen.queryByRole('dialog', { hidden: true })).toBeNull();

  await rerender({ ...props, open: true, onclose });
  await screen.findByRole('dialog', { name: 'Headhunter' });
});

test('Escape asks to close it', async () => {
  const user = userEvent.setup();
  const onclose = vi.fn();
  render(Drawer, { ...props, open: true, onclose });

  await screen.findByRole('dialog', { name: 'Headhunter' });
  await user.keyboard('{Escape}');

  expect(onclose).toHaveBeenCalledOnce();
});

test('the backdrop asks to close it', async () => {
  const user = userEvent.setup();
  const onclose = vi.fn();
  render(Drawer, { ...props, open: true, onclose });

  await screen.findByRole('dialog', { name: 'Headhunter' });
  await user.click(document.querySelector('[data-slot="drawer-backdrop"]')!);

  expect(onclose).toHaveBeenCalledOnce();
});

test('Close closes it and gives focus back to what opened it', async () => {
  const user = userEvent.setup();
  const trigger = document.createElement('button');
  trigger.textContent = 'Open Headhunter';
  document.body.append(trigger);
  trigger.focus();

  const onclose = vi.fn();
  const close = () => {
    onclose();
    void rerender({ ...props, open: false, onclose: close });
  };
  const { rerender } = render(Drawer, { ...props, open: true, onclose: close });

  await screen.findByRole('dialog', { name: 'Headhunter' });
  await user.click(screen.getByRole('button', { name: 'Close' }));

  expect(onclose).toHaveBeenCalledOnce();
  await waitFor(() => expect(screen.queryByRole('dialog', { hidden: true })).toBeNull());
  expect(document.activeElement).toBe(trigger);
  trigger.remove();
});

test('the title takes its tone from a prop, not an inline style', async () => {
  render(Drawer, { ...props, open: true, onclose: () => {} });

  const title = await screen.findByRole('heading', { name: 'Headhunter' });
  expect(title.getAttribute('data-tone')).toBe('unique');
  expect(title.getAttribute('style')).toBeNull();
});
