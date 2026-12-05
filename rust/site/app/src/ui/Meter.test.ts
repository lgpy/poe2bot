import { render, screen } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import Meter from './Meter.svelte';

test('a meter is named, carries its range and reads its value once', () => {
  render(Meter, { label: 'Mercenary', sublabel: 'Gemling Legionnaire', value: 2, max: 3, valueText: '2 builds' });
  const meter = screen.getByRole('meter', { name: /Mercenary/ });
  expect(meter.getAttribute('aria-valuenow')).toBe('2');
  expect(meter.getAttribute('aria-valuemin')).toBe('0');
  expect(meter.getAttribute('aria-valuemax')).toBe('3');
  expect(meter.getAttribute('aria-valuetext')).toBe('2 builds');
  expect(screen.getByText('Gemling Legionnaire')).toBeTruthy();

  const values = screen.getAllByText('2 builds');
  expect(values).toHaveLength(1);
  expect(values[0]!.getAttribute('aria-hidden')).toBe('true');
  expect(meter.textContent).toContain('2 builds');
});

test('the track fills as far as the value sits in the range', () => {
  const { container } = render(Meter, { label: 'Witch', value: 1, max: 4, valueText: '1 build' });
  const indicator = container.querySelector('[data-slot="meter-indicator"]')!;
  expect((indicator as HTMLElement).style.width).toBe('25%');
});

test('the tone reaches the bar through data-tone, and only a class tint sets a colour', () => {
  const { container } = render(Meter, { label: 'Mana', value: 45, max: 100, valueText: '45%', tone: 'mana' });
  const meter = container.querySelector('[data-slot="meter"]') as HTMLElement;
  expect(meter.getAttribute('data-tone')).toBe('mana');
  expect(meter.style.getPropertyValue('--mc')).toBe('');
  expect(screen.getByRole('meter', { name: /Mana/ }).getAttribute('aria-valuetext')).toBe('45%');
});

test('a class tone takes the class colour, and other tones set none', () => {
  const { container } = render(Meter, { label: 'Witch', value: 1, max: 2, valueText: '1 build', tone: 'class', color: '#8a72a6' });
  const meter = container.querySelector('[data-slot="meter"]') as HTMLElement;
  expect(meter.style.getPropertyValue('--mc')).toBe('#8a72a6');

  // @ts-expect-error a colour only goes with tone "class"
  const plain = render(Meter, { label: 'Life', value: 72, max: 100, valueText: '72%', color: '#c0423f' });
  expect((plain.container.querySelector('[data-slot="meter"]') as HTMLElement).style.getPropertyValue('--mc')).toBe('');
});
