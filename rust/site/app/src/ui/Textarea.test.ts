import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import Textarea from './Textarea.svelte';

test('typing reports the value', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  render(Textarea, { label: 'Item text', value: '', onchange });
  await user.type(screen.getByRole('textbox', { name: 'Item text' }), 'Headhunter');
  expect(onchange).toHaveBeenLastCalledWith('Headhunter');
});

test('the hint describes the textarea and rows set its height', () => {
  render(Textarea, { label: 'Item text', value: '', onchange: () => {}, rows: 4, hint: 'Paste the item here.' });
  const field = screen.getByRole('textbox', { name: 'Item text' }) as HTMLTextAreaElement;
  expect(field.rows).toBe(4);
  const description = document.getElementById(field.getAttribute('aria-describedby')!);
  expect(description?.textContent).toBe('Paste the item here.');
});

test('the textarea is styled from its slot, and mono adds the monospace box', () => {
  const { container } = render(Textarea, { label: 'Item text', value: '', onchange: () => {}, mono: true });
  expect(container.querySelector('[data-slot="textarea"]')).toBeTruthy();
  expect(container.querySelector('.ta')?.className).toContain('mono');
});

test('a disabled textarea is marked, out of reach and ignores typing', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  const { container } = render(Textarea, { label: 'Item text', value: '', onchange, disabled: true });
  const field = screen.getByRole('textbox', { name: 'Item text' }) as HTMLTextAreaElement;
  expect(field.disabled).toBe(true);
  expect(field.hasAttribute('data-disabled')).toBe(true);
  expect(container.querySelector('[data-slot="field"]')?.hasAttribute('data-disabled')).toBe(true);
  await user.type(field, 'Headhunter');
  expect(onchange).not.toHaveBeenCalled();
});

test('a name submits the text', () => {
  render(Textarea, { label: 'Item text', value: '', onchange: () => {}, name: 'item' });
  expect((screen.getByRole('textbox', { name: 'Item text' }) as HTMLTextAreaElement).name).toBe('item');
});

test('the placeholder reaches the textarea', () => {
  render(Textarea, { label: 'Item text', value: '', onchange: () => {}, placeholder: 'Paste the item here' });
  const field = screen.getByRole('textbox', { name: 'Item text' }) as HTMLTextAreaElement;
  expect(field.placeholder).toBe('Paste the item here');
});
