import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import type { ComponentProps } from 'svelte';
import { expect, test, vi } from 'vitest';
import BuildRow from './BuildRow.svelte';

type RowProps = ComponentProps<typeof BuildRow>;

const uniques = [
  { value: 'Mageblood', label: 'Mageblood' },
  { value: 'Original Sin', label: 'Original Sin' },
];

const props: RowProps = {
  name: 'Atlas',
  ascendancy: 'Gemling Legionnaire',
  uniqueCount: 2,
  classIcon: null,
  playing: false,
  uniques,
  needed: [],
  onsetplaying: () => {},
  onsaveneeded: () => {},
  onremove: () => {},
};

const showing = (more: Partial<RowProps> = {}) => render(BuildRow, { ...props, ...more });
const neededButton = () => screen.getByRole('button', { name: 'Build-enabling uniques for Atlas' });
const playingButton = () => screen.getByRole('button', { name: 'Set as playing: Atlas' });
const removeButton = () => screen.getByRole('button', { name: 'Remove Atlas' });
const confirmGroup = () => screen.queryByRole('group', { name: 'Confirm removing Atlas' });

test('the row reads the build name, its ascendancy and how many uniques it has', () => {
  const { container } = showing();
  expect(screen.getByText('Atlas')).toBeTruthy();
  expect(container.querySelector('.what small')!.textContent).toBe('Gemling Legionnaire, 2 uniques');
});

test('one unique is said in the singular', () => {
  const { container } = showing({ uniqueCount: 1 });
  expect(container.querySelector('.what small')!.textContent).toBe('Gemling Legionnaire, 1 unique');
});

test('the class tint comes in as the left edge, and falls back to the control edge', () => {
  const first = showing({ color: '#6f7cb0' });
  expect(first.container.querySelector('.brow')!.getAttribute('style')).toContain('--cc: #6f7cb0');
  first.unmount();

  const second = showing();
  expect(second.container.querySelector('.brow')!.getAttribute('style')).toContain('--cc: var(--edge)');
});

test('a build with a link offers it in a new tab, named for the build', () => {
  showing({ link: 'https://pobb.in/abc' });
  const link = screen.getByRole('link', { name: /Open build: Atlas/ });
  expect(link.getAttribute('href')).toBe('https://pobb.in/abc');
  expect(link.getAttribute('target')).toBe('_blank');
});

test('a build with no link has no link', () => {
  showing();
  expect(screen.queryByRole('link')).toBeNull();
});

test('the build being played says so, and is not offered as a switch', () => {
  showing({ playing: true });
  expect(screen.getByText('Playing now')).toBeTruthy();
  expect(screen.queryByRole('button', { name: /Set as playing/ })).toBeNull();
});

test('a build not playing offers to start, and says when it counts anyway', () => {
  const onsetplaying = vi.fn();
  showing({ onsetplaying, implicitCurrent: true });
  expect(screen.queryByText('Playing now')).toBeNull();
  expect(screen.getByText('Newest, so it counts for now')).toBeTruthy();
});

test('setting a build playing calls the callback', async () => {
  const onsetplaying = vi.fn();
  showing({ onsetplaying });
  expect(screen.queryByText('Newest, so it counts for now')).toBeNull();
  await fireEvent.click(playingButton());
  expect(onsetplaying).toHaveBeenCalledTimes(1);
});

test('a build with no uniques has nothing to tick, so no Build-enabling button', () => {
  showing({ uniques: [] });
  expect(screen.queryByRole('button', { name: /Build-enabling/ })).toBeNull();
});

test('Build-enabling says whether its panel is open, and points at it', async () => {
  showing();
  const button = neededButton();
  expect(button.getAttribute('aria-expanded')).toBe('false');
  const panel = document.getElementById(button.getAttribute('aria-controls')!);
  expect(panel).toBeTruthy();
  expect(panel!.hasAttribute('hidden')).toBe(true);

  await fireEvent.click(button);
  expect(button.getAttribute('aria-expanded')).toBe('true');
  expect(panel!.hasAttribute('hidden')).toBe(false);
  expect(screen.getByRole('checkbox', { name: 'Mageblood' })).toBeTruthy();

  await fireEvent.click(button);
  expect(button.getAttribute('aria-expanded')).toBe('false');
  expect(screen.queryByRole('checkbox', { name: 'Mageblood' })).toBeNull();
});

test('ticking a unique and saving hands every ticked value to the callback', async () => {
  const onsaveneeded = vi.fn();
  showing({ onsaveneeded, needed: ['Mageblood'] });
  await fireEvent.click(neededButton());

  expect(screen.getByRole('checkbox', { name: 'Mageblood' }).getAttribute('aria-checked')).toBe('true');
  await fireEvent.click(screen.getByRole('checkbox', { name: 'Original Sin' }));
  await fireEvent.click(screen.getByRole('button', { name: 'Save: Atlas' }));

  expect(onsaveneeded).toHaveBeenCalledTimes(1);
  expect(onsaveneeded).toHaveBeenLastCalledWith(['Mageblood', 'Original Sin']);
  expect(neededButton().getAttribute('aria-expanded')).toBe('false');
});

test('cancelling closes without saving and puts the ticks back', async () => {
  const onsaveneeded = vi.fn();
  showing({ onsaveneeded, needed: ['Mageblood'] });
  await fireEvent.click(neededButton());
  await fireEvent.click(screen.getByRole('checkbox', { name: 'Original Sin' }));
  await fireEvent.click(screen.getByRole('button', { name: 'Cancel: Atlas' }));

  expect(onsaveneeded).not.toHaveBeenCalled();
  expect(neededButton().getAttribute('aria-expanded')).toBe('false');

  await fireEvent.click(neededButton());
  expect(screen.getByRole('checkbox', { name: 'Mageblood' }).getAttribute('aria-checked')).toBe('true');
  expect(screen.getByRole('checkbox', { name: 'Original Sin' }).getAttribute('aria-checked')).toBe('false');
});

test('a second opening starts from the ticks the build needs now', async () => {
  const rows = showing({ needed: [] });
  await fireEvent.click(neededButton());
  await fireEvent.click(screen.getByRole('checkbox', { name: 'Original Sin' }));
  await fireEvent.click(screen.getByRole('button', { name: 'Cancel: Atlas' }));

  await rows.rerender({ ...props, needed: ['Original Sin'] });
  await fireEvent.click(neededButton());
  expect(screen.getByRole('checkbox', { name: 'Original Sin' }).getAttribute('aria-checked')).toBe('true');
});

test('asking to remove asks first, and shows the question and both answers', async () => {
  showing({ needed: ['Mageblood'] });
  await fireEvent.click(neededButton());
  await fireEvent.click(removeButton());

  expect(neededButton().getAttribute('aria-expanded')).toBe('false');
  expect(screen.queryByRole('checkbox', { name: 'Mageblood' })).toBeNull();
  expect(confirmGroup()!.textContent).toContain(
    'Remove Atlas? Its uniques leave your wishlist unless another build wants them.',
  );
  expect(screen.getByRole('button', { name: 'Keep it: Atlas' })).toBeTruthy();
  expect(screen.getByRole('button', { name: 'Remove build: Atlas' })).toBeTruthy();
});

test('opening the ticks closes a remove that was open', async () => {
  showing();
  await fireEvent.click(removeButton());
  expect(confirmGroup()).toBeTruthy();

  await fireEvent.click(neededButton());
  expect(confirmGroup()).toBeNull();
  expect(neededButton().getAttribute('aria-expanded')).toBe('true');
});

test('keeping the build closes the question and removes nothing', async () => {
  const onremove = vi.fn();
  showing({ onremove });
  await fireEvent.click(removeButton());
  await fireEvent.click(screen.getByRole('button', { name: 'Keep it: Atlas' }));

  expect(confirmGroup()).toBeNull();
  expect(onremove).not.toHaveBeenCalled();
});

test('confirming runs the removal', async () => {
  const onremove = vi.fn();
  showing({ onremove });
  await fireEvent.click(removeButton());
  await fireEvent.click(screen.getByRole('button', { name: 'Remove build: Atlas' }));
  expect(onremove).toHaveBeenCalledTimes(1);
});

test('while a change is in flight the confirm cannot be pressed', async () => {
  const onremove = vi.fn();
  showing({ onremove, busy: true });
  await fireEvent.click(removeButton());

  const confirm = screen.getByRole('button', { name: 'Remove build: Atlas' });
  expect(confirm.hasAttribute('data-disabled')).toBe(true);
  await fireEvent.click(confirm);
  expect(onremove).not.toHaveBeenCalled();
});

test('while a change is in flight, saving and setting playing wait too', async () => {
  const onsaveneeded = vi.fn();
  const onsetplaying = vi.fn();
  showing({ busy: true, onsaveneeded, onsetplaying });
  expect((playingButton() as HTMLButtonElement).disabled).toBe(true);

  await fireEvent.click(neededButton());
  const save = screen.getByRole('button', { name: 'Save: Atlas' }) as HTMLButtonElement;
  expect(save.disabled).toBe(true);
  await fireEvent.click(save);
  expect(onsaveneeded).not.toHaveBeenCalled();
});

test('saving the ticks puts focus back on Build-enabling', async () => {
  const user = userEvent.setup();
  showing();
  await user.click(neededButton());
  screen.getByRole('button', { name: 'Save: Atlas' }).focus();
  await user.keyboard('{Enter}');

  expect(screen.queryByRole('checkbox', { name: 'Mageblood' })).toBeNull();
  expect(document.activeElement).toBe(neededButton());
});

test('cancelling the ticks puts focus back on Build-enabling', async () => {
  const user = userEvent.setup();
  showing();
  await user.click(neededButton());
  screen.getByRole('button', { name: 'Cancel: Atlas' }).focus();
  await user.keyboard(' ');

  expect(screen.queryByRole('checkbox', { name: 'Mageblood' })).toBeNull();
  expect(document.activeElement).toBe(neededButton());
});

test('keeping the build puts focus back on Remove', async () => {
  const user = userEvent.setup();
  showing();
  await user.click(removeButton());
  expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Keep it: Atlas' }));

  await user.keyboard('{Enter}');
  expect(confirmGroup()).toBeNull();
  expect(document.activeElement).toBe(removeButton());
});

test('two rows keep their panels apart and every button says which build it acts on', async () => {
  const user = userEvent.setup();
  showing();
  render(BuildRow, {
    ...props,
    name: 'Bex',
    ascendancy: 'Blood Mage',
    uniqueCount: 1,
    uniques: [{ value: 'Headhunter', label: 'Headhunter' }],
  });

  expect(screen.getByRole('button', { name: 'Remove Atlas' })).toBeTruthy();
  expect(screen.getByRole('button', { name: 'Remove Bex' })).toBeTruthy();

  const atlasTicks = screen.getByRole('button', { name: 'Build-enabling uniques for Atlas' });
  const bexTicks = screen.getByRole('button', { name: 'Build-enabling uniques for Bex' });
  const atlasPanel = document.getElementById(atlasTicks.getAttribute('aria-controls')!);
  const bexPanel = document.getElementById(bexTicks.getAttribute('aria-controls')!);
  expect(atlasPanel).toBeTruthy();
  expect(bexPanel).toBeTruthy();
  expect(atlasPanel).not.toBe(bexPanel);

  await user.click(atlasTicks);
  expect(atlasPanel!.hasAttribute('hidden')).toBe(false);
  expect(bexPanel!.hasAttribute('hidden')).toBe(true);
  expect(screen.getByRole('checkbox', { name: 'Mageblood' })).toBeTruthy();
  expect(screen.queryByRole('checkbox', { name: 'Headhunter' })).toBeNull();

  await user.click(bexTicks);
  expect(atlasPanel!.hasAttribute('hidden')).toBe(false);
  expect(bexPanel!.hasAttribute('hidden')).toBe(false);
  expect(screen.getByRole('checkbox', { name: 'Headhunter' })).toBeTruthy();

  for (const label of [
    'Set as playing: Atlas',
    'Set as playing: Bex',
    'Save: Atlas',
    'Cancel: Atlas',
    'Save: Bex',
    'Cancel: Bex',
  ]) {
    expect(screen.getByRole('button', { name: label }), `${label} is not its own button`).toBeTruthy();
  }

  await user.click(screen.getByRole('button', { name: 'Remove Atlas' }));
  expect(screen.getByRole('button', { name: 'Remove build: Atlas' })).toBeTruthy();
  expect(screen.queryByRole('button', { name: 'Remove build: Bex' })).toBeNull();
});
