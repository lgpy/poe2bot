import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import Slider from './Slider.svelte';
import source from './Slider.svelte?raw';

const level = () => screen.getByRole('slider', { name: 'Level' }) as HTMLInputElement;
const rule = (selector: string) => {
  const at = source.indexOf(selector);
  return at < 0 ? '' : source.slice(at, source.indexOf('}', at));
};

test('the thumb is named by the field label and reads its formatted value', () => {
  render(Slider, { label: 'Level', value: 60, min: 1, max: 100, format: (v: number) => `Level ${v}`, onchange: () => {} });
  expect(level()).toBeTruthy();
  expect(screen.getByRole('status', { name: 'Level' }).textContent).toBe('Level 60');
});

test('the shell carries the styling class the readout lives under', () => {
  const { container } = render(Slider, { label: 'Level', value: 60, onchange: () => {} });
  const field = container.querySelector('[data-slot="field"]');
  expect(field?.className).toContain('sl');
  expect(field?.querySelector('[data-slot="slider-value"]')).toBe(screen.getByRole('status', { name: 'Level' }));
});

test('the label focuses the thumb and the arrow keys step it', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  render(Slider, { label: 'Level', value: 50, min: 0, max: 100, step: 1, onchange });
  await user.click(screen.getByText('Level'));
  expect(document.activeElement).toBe(level());
  await user.keyboard('{ArrowRight}');
  await user.keyboard('{PageUp}');
  await user.keyboard('{Home}');
  await user.keyboard('{End}');
  expect(onchange.mock.calls).toEqual([[51], [61], [0], [100]]);
});

test('bounds and step reach the range input', () => {
  render(Slider, { label: 'Level', value: 0, min: 0, max: 100, step: 5, onchange: () => {} });
  expect([level().min, level().max, level().step]).toEqual(['0', '100', '5']);
});

test('the track, indicator and thumb are drawn from their slots', () => {
  const { container } = render(Slider, { label: 'Level', value: 60, onchange: () => {} });
  expect(container.querySelector('[data-slot="slider-track"] [data-slot="slider-indicator"]')).toBeTruthy();
  expect(container.querySelector('[data-slot="slider-thumb"]')).toBeTruthy();
  expect(container.querySelector('[data-slot="slider"]')?.querySelector('[data-slot="slider-value"]')).toBeTruthy();
});

test('a disabled slider is marked, out of reach and ignores keys', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  const { container } = render(Slider, { label: 'Level', value: 60, onchange, disabled: true });
  expect(level().disabled).toBe(true);
  expect(container.querySelector('[data-slot="slider"]')?.hasAttribute('data-disabled')).toBe(true);
  expect(container.querySelector('[data-slot="field"]')?.hasAttribute('data-disabled')).toBe(true);
  await user.click(screen.getByText('Level'));
  await user.keyboard('{ArrowRight}');
  expect(onchange).not.toHaveBeenCalled();
});

// jsdom paints nothing, so the drawn colour and the press area are read from the styles.
test('the track is drawn in the edge colour and the control is what takes a press', () => {
  expect(rule('[data-slot="slider-track"]')).toContain('var(--edge)');
  expect(rule('[data-slot="slider-control"]')).toContain('height: 34px');
  expect(source).not.toContain('::before');
});

test('a name submits the value', () => {
  const { container } = render(Slider, { label: 'Level', value: 60, onchange: () => {}, name: 'level' });
  expect(container.querySelector('[data-slot="slider-input"]')?.getAttribute('name')).toBe('level');
});
