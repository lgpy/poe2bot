import { render } from '@testing-library/svelte';
import { createAgent } from '@ui-sdk/svelte/agent';
import { expect, test } from 'vitest';
import Avatar from './Avatar.svelte';
import PlayerCard from './PlayerCard.svelte';
import PlayerRow from './PlayerRow.svelte';

const agent = createAgent();

const onPage = () => agent.snapshot().filter((entry) => !entry.offPage && entry.component !== 'more');

test('an agent finds a named avatar, and not a decorative one', () => {
  render(Avatar, { name: 'Lar Ping' });
  render(Avatar, { name: 'The Director', decorative: true });

  const avatars = onPage().filter((entry) => entry.component === 'avatar');
  expect(avatars.map((entry) => entry.label)).toEqual(['Lar Ping']);
});

test('a player row offers no picture of its own to an agent', () => {
  render(PlayerRow, { name: 'Lar Ping', rank: 1, href: '#player-p1' });

  expect(onPage().filter((entry) => entry.component === 'avatar')).toEqual([]);
});

test('a player card offers no picture of its own either', () => {
  render(PlayerCard, { name: 'The Director', subtitle: 'Witch \u{b7} Blood Mage', href: '#player-p2' });

  expect(onPage().filter((entry) => entry.component === 'avatar')).toEqual([]);
});
