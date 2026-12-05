import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { createRawSnippet } from 'svelte';
import { expect, test, vi } from 'vitest';
import Dialog from './Dialog.svelte';

const body = (words: string) => createRawSnippet(() => ({ render: () => `<p>${words}</p>` }));
const props = {
  title: 'Get set up',
  description: 'Link your account, then add your build.',
  trigger: 'Get set up',
  children: body('Step one'),
};

test('the trigger opens it, focus goes in, and it is named and described', async () => {
  const user = userEvent.setup();
  const onopenchange = vi.fn();
  render(Dialog, { ...props, onopenchange });

  expect(screen.queryByRole('dialog')).toBeNull();
  await user.click(screen.getByRole('button', { name: 'Get set up' }));

  const dialog = await screen.findByRole('dialog', { name: 'Get set up' });
  expect(dialog.getAttribute('aria-describedby')).toBeTruthy();
  expect(document.getElementById(dialog.getAttribute('aria-describedby')!)!.textContent).toBe(
    'Link your account, then add your build.',
  );
  expect(document.activeElement).toBe(dialog);
  expect(onopenchange).toHaveBeenCalledWith(true);
});

test('Escape closes it and gives focus back to the trigger', async () => {
  const user = userEvent.setup();
  render(Dialog, props);

  const trigger = screen.getByRole('button', { name: 'Get set up' });
  await user.click(trigger);
  await screen.findByRole('dialog');

  await user.keyboard('{Escape}');

  expect(screen.queryByRole('dialog')).toBeNull();
  expect(document.activeElement).toBe(trigger);
});

test('Close closes it and gives focus back to the trigger', async () => {
  const user = userEvent.setup();
  render(Dialog, props);

  const trigger = screen.getByRole('button', { name: 'Get set up' });
  await user.click(trigger);
  await screen.findByRole('dialog');

  await user.click(screen.getByRole('button', { name: 'Close' }));

  expect(screen.queryByRole('dialog')).toBeNull();
  expect(document.activeElement).toBe(trigger);
});

test('a controlled one follows its open prop in both directions', async () => {
  const onopenchange = vi.fn();
  const { rerender } = render(Dialog, { ...props, open: false, onopenchange });
  expect(screen.queryByRole('dialog', { hidden: true })).toBeNull();

  await rerender({ ...props, open: true, onopenchange });
  await screen.findByRole('dialog', { name: 'Get set up' });

  await rerender({ ...props, open: false, onopenchange });
  await new Promise((resolve) => setTimeout(resolve, 50));
  expect(screen.queryByRole('dialog', { hidden: true })).toBeNull();
});
