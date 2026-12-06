<script lang="ts">
  // Dev only: every component in src/ui, with the states and lengths the pages will give it.
  // Edit a component or src/ui/tokens.css and Vite updates this page in place.
  import type { Snippet } from 'svelte';
  import NavIcon from '../src/components/NavIcon.svelte';
  import Avatar from '../src/ui/Avatar.svelte';
  import Badge from '../src/ui/Badge.svelte';
  import Brand from '../src/ui/Brand.svelte';
  import BuildRow from '../src/ui/BuildRow.svelte';
  import Button from '../src/ui/Button.svelte';
  import Callout from '../src/ui/Callout.svelte';
  import CardGrid from '../src/ui/CardGrid.svelte';
  import Checkbox from '../src/ui/Checkbox.svelte';
  import CheckboxGroup from '../src/ui/CheckboxGroup.svelte';
  import CheckboxTile from '../src/ui/CheckboxTile.svelte';
  import Code from '../src/ui/Code.svelte';
  import { CLASS_COLORS } from '../src/ui/colors';
  import Combobox from '../src/ui/Combobox.svelte';
  import ConfirmInline from '../src/ui/ConfirmInline.svelte';
  import CopyButton from '../src/ui/CopyButton.svelte';
  import CopyField from '../src/ui/CopyField.svelte';
  import DataTable from '../src/ui/DataTable.svelte';
  import Dialog from '../src/ui/Dialog.svelte';
  import Drawer from '../src/ui/Drawer.svelte';
  import EmptyState from '../src/ui/EmptyState.svelte';
  import ErrorState from '../src/ui/ErrorState.svelte';
  import FeedEntry from '../src/ui/FeedEntry.svelte';
  import FeedList from '../src/ui/FeedList.svelte';
  import IconButton from '../src/ui/IconButton.svelte';
  import ItemCard from '../src/ui/ItemCard.svelte';
  import ItemName from '../src/ui/ItemName.svelte';
  import ItemThumb from '../src/ui/ItemThumb.svelte';
  import ItemTooltip from '../src/ui/ItemTooltip.svelte';
  import Kbd from '../src/ui/Kbd.svelte';
  import LinkTile from '../src/ui/LinkTile.svelte';
  import Meter from '../src/ui/Meter.svelte';
  import NavBar from '../src/ui/NavBar.svelte';
  import NavLink from '../src/ui/NavLink.svelte';
  import NavMenu from '../src/ui/NavMenu.svelte';
  import Notice from '../src/ui/Notice.svelte';
  import PageHeader from '../src/ui/PageHeader.svelte';
  import Panel from '../src/ui/Panel.svelte';
  import PlayerCard from '../src/ui/PlayerCard.svelte';
  import PlayerChip from '../src/ui/PlayerChip.svelte';
  import PlayerRow from '../src/ui/PlayerRow.svelte';
  import SectionHeading from '../src/ui/SectionHeading.svelte';
  import SegmentedControl from '../src/ui/SegmentedControl.svelte';
  import Select from '../src/ui/Select.svelte';
  import Slider from '../src/ui/Slider.svelte';
  import Spinner from '../src/ui/Spinner.svelte';
  import StatLine from '../src/ui/StatLine.svelte';
  import StatusDot from '../src/ui/StatusDot.svelte';
  import StatusMessage from '../src/ui/StatusMessage.svelte';
  import StepList from '../src/ui/StepList.svelte';
  import Strip from '../src/ui/Strip.svelte';
  import Tabs from '../src/ui/Tabs.svelte';
  import Textarea from '../src/ui/Textarea.svelte';
  import TextField from '../src/ui/TextField.svelte';
  import TextLink from '../src/ui/TextLink.svelte';
  import Tooltip from '../src/ui/Tooltip.svelte';
  import TopBar from '../src/ui/TopBar.svelte';
  import logo from '../../logo.png?url';

  const GROUPS: { id: string; name: string; parts: string[] }[] = [
    { id: 'foundations', name: 'Foundations', parts: ['Colour', 'Type', 'Space', 'Materials'] },
    { id: 'actions', name: 'Actions', parts: ['Button', 'IconButton', 'CopyButton', 'TextLink'] },
    { id: 'inputs', name: 'Inputs', parts: ['TextField', 'Select', 'Combobox', 'SegmentedControl', 'Checkbox', 'CheckboxGroup', 'CheckboxTile', 'Textarea', 'Slider'] },
    { id: 'layout', name: 'Layout', parts: ['PageHeader', 'SectionHeading', 'Panel', 'CardGrid', 'Callout', 'Notice', 'Tabs'] },
    { id: 'items', name: 'Items', parts: ['ItemName', 'ItemThumb', 'ItemCard', 'ItemTooltip', 'FeedEntry', 'FeedList'] },
    { id: 'players', name: 'Players', parts: ['Avatar', 'PlayerChip', 'PlayerRow', 'PlayerCard', 'BuildRow', 'StatLine'] },
    { id: 'data', name: 'Data', parts: ['DataTable', 'Meter', 'LinkTile', 'CopyField', 'StepList', 'Code', 'Kbd'] },
    { id: 'feedback', name: 'Feedback', parts: ['EmptyState', 'ErrorState', 'Spinner', 'StatusDot', 'Badge', 'StatusMessage', 'ConfirmInline', 'Tooltip'] },
    { id: 'shell', name: 'Navigation', parts: ['TopBar', 'Brand', 'NavBar', 'NavLink', 'NavMenu', 'Strip'] },
    { id: 'overlays', name: 'Overlays', parts: ['Dialog', 'Drawer'] },
    { id: 'pages', name: 'Sample pages', parts: ['HomePage', 'WishlistPage'] },
  ];

  const COLOURS: [string, string[]][] = [
    ['Surfaces', ['--bg', '--panel', '--panel-2', '--raised', '--well']],
    ['Lines', ['--line', '--line-2']],
    ['Text', ['--fg', '--muted', '--faint', '--parchment']],
    ['Metals', ['--gold', '--gold-hi', '--bronze']],
    ['Danger and mana', ['--crimson', '--crimson-hi', '--mana', '--mana-hi']],
    ['Rarity', ['--unique', '--rare', '--magic', '--normal']],
  ];
  const TYPE = ['--t-2xl', '--t-xl', '--t-lg', '--t-md', '--t-sm', '--t-xs'];
  const GRAINS: [string, string][] = [['None', 'none'], ['--grain', 'var(--grain)']];
  const SPACE = ['--s-1', '--s-2', '--s-3', '--s-4', '--s-5', '--s-6', '--s-7'];

  // Sample state, so every control works on the page.
  let search = $state('');
  let slot = $state<string | null>('all');
  let player = $state<string | null>('all');
  let tier = $state<string | null>('all');
  let post = $state<boolean | 'indeterminate'>(true);
  let itemText = $state('');
  let level = $state(60);
  let tab = $state('builds');
  let drawerOpen = $state(false);
  let needed = $state<string[]>(['hh']);
  let farms = $state<string[]>(['abyss']);
  let confirming = $state(true);
  let saved = $state('Saved');

  const SLOTS = [{ value: 'all', label: 'All' }, ...['Weapon', 'Body Armour', 'Belt', 'Ring', 'Jewel', 'Flask', 'Charm'].map((s) => ({ value: s, label: s }))];
  const PLAYERS = [{ value: 'all', label: 'All' }, { value: 'lar', label: 'Lar Ping' }, { value: 'dir', label: 'The Director' }, { value: 'long', label: 'Bartholomew Longname-Smythe' }];
  const C = CLASS_COLORS;
  const COMMANDS: Record<string, string> = { builds: '/build add', uniques: '/wishlist add', showcase: '/showcase', farms: '/farming' };
</script>

{#snippet spec(name: string, about: string, body: Snippet)}
  <article class="spec" id={name}>
    <header><h3>{name}</h3><p>{about}</p></header>
    <div class="demo">{@render body()}</div>
  </article>
{/snippet}

{#snippet homeI()}<NavIcon name="home" />{/snippet}
{#snippet heartI()}<NavIcon name="heart" />{/snippet}
{#snippet leagueI()}<NavIcon name="league" />{/snippet}
{#snippet gemI()}<NavIcon name="gem" />{/snippet}
{#snippet searchI()}<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="11" cy="11" r="7" /><path d="M20 20l-3.5-3.5" /></svg>{/snippet}

{#snippet colour()}
  {#each COLOURS as [group, names] (group)}
    <div class="tokrow">
      <span class="toklabel">{group}</span>
      <div class="swatches">{#each names as n (n)}<div class="sw"><span style:background="var({n})"></span><code>{n}</code></div>{/each}</div>
    </div>
  {/each}
  <div class="tokrow">
    <span class="toklabel">Class tints</span>
    <div class="swatches">{#each Object.entries(C) as [cls, c] (cls)}<div class="sw"><span style:background={c}></span><code>{cls}</code></div>{/each}</div>
  </div>
{/snippet}
{#snippet type()}
  <div class="types">
    {#each TYPE as t (t)}
      <div class="ty"><code>{t}</code><span style:font-size="var({t})" class="disp">Wake of Destruction</span><span style:font-size="var({t})">Beginner builds, what gear to keep.</span></div>
    {/each}
  </div>
  <p class="note">Small caps (<code>--font-display</code>, Fontin SmallCaps) for headings, labels, buttons and item names. Plain serif (<code>--font-body</code>, Spectral) for reading text.</p>
{/snippet}
{#snippet space()}
  <div class="spaces">{#each SPACE as s (s)}<div class="spc"><code>{s}</code><span style:width="var({s})"></span></div>{/each}</div>
{/snippet}

{#snippet materials()}
  <div class="tokrow">
    <span class="toklabel">Grain</span>
    <div class="mats">{#each GRAINS as [n, g] (n)}<div class="mat"><span style:background="{g}, var(--glass)"></span><code>{n}</code></div>{/each}</div>
  </div>
  <div class="tokrow">
    <span class="toklabel">Glass</span>
    <div class="glassdemo"><i></i><div><code>--glass</code> over a lit backdrop</div><div class="solid"><code>--panel</code> (solid)</div></div>
  </div>
  <div class="tokrow">
    <span class="toklabel">Metals</span>
    <div class="mats">{#each ['--metal-gold', '--metal-bronze', '--rule-gold'] as m (m)}<div class="mat bar"><span style:background="var({m})"></span><code>{m}</code></div>{/each}</div>
  </div>
  <div class="tokrow">
    <span class="toklabel">Bevel</span>
    <div class="mats"><div class="mat"><span class="plate" style:box-shadow="var(--bevel)"></span><code>--bevel</code></div><div class="mat"><span class="plate sunk" style:box-shadow="var(--bevel-sunk)"></span><code>--bevel-sunk</code></div></div>
  </div>
  <div class="tokrow">
    <span class="toklabel">Frames</span>
    <div class="frames">
      <div class="fr gold"><b>Gold frame</b><p>For focal points: the page title, a callout, a dialog.</p></div>
      <div class="fr bronze"><b>Bronze frame</b><p>For a secondary focal piece. Plain rows stay flat.</p></div>
    </div>
  </div>
{/snippet}
{#snippet button()}
  <div class="row">
    <Button variant="primary">Get set up</Button>
    <Button>New player guide</Button>
    <Button variant="ghost">Cancel</Button>
    <Button variant="danger">Remove build</Button>
    <Button disabled>Disabled</Button>
  </div>
  <div class="row">
    <Button variant="primary" size="sm">Add</Button>
    <Button size="sm">Edit</Button>
    <Button size="sm" href="#Button">As a link</Button>
    <Button variant="primary" icon={heartI}>Add to wishlist</Button>
  </div>
  <div class="narrow"><Button variant="primary" block>Full width on a phone</Button></div>
{/snippet}
{#snippet iconbutton()}
  <div class="row">
    <IconButton label="Menu"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M4 6h16M4 12h16M4 18h16" /></svg></IconButton>
    <IconButton label="Search" variant="plain">{@render searchI()}</IconButton>
  </div>
{/snippet}
{#snippet copybutton()}<div class="row"><CopyButton text="/build add" what="/build add" /><CopyButton text="/build add" what="/build add" size="md" /><CopyButton text="@LarPing " what="to LarPing" label="Whisper" /></div>{/snippet}
{#snippet textlink()}
  <div class="row">
    <TextLink href="#TextLink">All found uniques</TextLink>
    <TextLink href="#TextLink" kind="back">All players</TextLink>
    <TextLink href="https://www.poe2wiki.net" kind="external">Open</TextLink>
  </div>
  <p>Data from <TextLink href="https://www.poe2wiki.net" kind="inline">poe2wiki.net</TextLink>, refreshed every minute.</p>
{/snippet}

{#snippet textfield()}
  <div class="row">
    <TextField label="Search" value={search} onchange={(v) => (search = v)} placeholder="Player name" />
    <TextField label="Search" hideLabel type="search" value={search} onchange={(v) => (search = v)} placeholder="Search uniques" kbd="/" icon={searchI} />
    <TextField label="Search" value="" onchange={() => {}} placeholder="Disabled" disabled />
  </div>
{/snippet}
{#snippet select()}<div class="row"><Select label="Slot" items={SLOTS} value={slot} onchange={(v) => (slot = v)} /><Select label="Rarity" items={SLOTS} value={null} onchange={() => {}} /><Select label="Class" items={SLOTS} value="all" onchange={() => {}} disabled /></div>{/snippet}
{#snippet combobox()}<div class="row"><Combobox label="Player" items={PLAYERS} value={player} onchange={(v) => (player = v)} empty="No player matches that." /></div>{/snippet}
{#snippet segmented()}
  <div class="row">
    <SegmentedControl label="Tier" items={[{ value: 'all', label: 'All' }, { value: 'core', label: 'Build-enabling' }, { value: 'nice', label: 'Nice to have' }]} value={tier} onchange={(v) => (tier = v)} />
    <SegmentedControl label="Rarity" items={[{ value: 'all', label: 'All' }, { value: 'r', label: 'Rare' }, { value: 'u', label: 'Unique' }, { value: 'm', label: 'Magic' }]} value="all" onchange={() => {}} />
  </div>
{/snippet}
{#snippet checkbox()}<div class="row"><Checkbox checked={post} onchange={(v) => (post = v)}>Also post it in #showcase</Checkbox><Checkbox checked="indeterminate" onchange={() => {}}>Partly selected</Checkbox><Checkbox checked={false} onchange={() => {}} disabled>Disabled</Checkbox></div>{/snippet}
{#snippet textarea()}<div class="narrow wide"><Textarea label="Item text" mono value={itemText} onchange={(v) => (itemText = v)} placeholder={'Item Class: Belts\nRarity: Unique\nHeadhunter\nHeavy Belt'} hint="Hover the item in game and press Ctrl+Alt+C, then paste here." /></div>{/snippet}
{#snippet slider()}<div class="narrow wide"><Slider label="Level" value={level} min={1} max={100} onchange={(v) => (level = v)} /><Slider label="Locked" value={40} disabled onchange={() => {}} /></div>{/snippet}

{#snippet pageheader()}
  <PageHeader title="Wishlist" level={2}>
    {#snippet help()}Found one? Paste in <Code>#found-uniques</Code>.{/snippet}
    {#snippet actions()}<Select label="Slot" items={SLOTS} value={slot} onchange={(v) => (slot = v)} />{/snippet}
  </PageHeader>
  <PageHeader title="Bartholomew Longname-Smythe the Unyielding" level={2}>
    {#snippet back()}<TextLink href="#PageHeader" kind="back">All players</TextLink>{/snippet}
    {#snippet help()}Mercenary &middot; Gemling Legionnaire{/snippet}
  </PageHeader>
{/snippet}
{#snippet sectionheading()}
  <SectionHeading text="Recently found" count={12} />
  <SectionHeading text="Build-enabling" count={4} tone="core" level={3} />
  <SectionHeading text="Body Armour" level={3} />
  <SectionHeading text="Nice to have" count={5} tone="nice" level={3} />
  <SectionHeading text="Recently found" level={3} />
{/snippet}
{#snippet panel()}
  <div class="grid2 roomy">
    <Panel><b>Plain</b><p class="note">Everyday content. Stays flat.</p></Panel>
    <Panel variant="focal"><b>Focal</b><p class="note">The one thing a page is about. A metal rail and a bevel.</p></Panel>
    <Panel variant="focal" title="Leaderboard" titleAlign="center" padding="sm" level={3}>{@render ladder()}</Panel>
    <Panel title="Weapon" padding="sm" level={3}><p class="note">With a title bar, like the gear guide.</p></Panel>
    <Panel title="Leaderboard" titleAlign="center" padding="sm" level={3}>{@render ladder()}</Panel>
  </div>
{/snippet}
{#snippet setUp()}<Button variant="primary">Get set up</Button>{/snippet}
{#snippet guide()}<Button href="#Callout">New player guide</Button>{/snippet}
{#snippet callout()}
  <div class="stack">
    <Callout title="Join our Discord" text="Get set up in a couple of minutes." action={setUp} level={3} />
    <Callout title="New to POE? Start with this" text="Beginner builds, what gear to keep and tips." action={guide} level={3} />
  </div>
{/snippet}
{#snippet notice()}
  <div class="stack">
    <Notice title="Campaign gearing only.">This advice gets you through the story. Once you reach maps, follow your build guide&rsquo;s gear instead.</Notice>
    <Notice tone="danger" title={'This can\u{2019}t be undone.'}>Removing a build also removes its uniques from your wishlist.</Notice>
  </div>
{/snippet}
{#snippet tabPanel(v: string)}<CopyField text={COMMANDS[v] ?? ''} what="command" /><p class="note">Paste a pobb.in, poe.ninja or pastebin link.</p>{/snippet}
{#snippet tabs()}
  <Tabs label="Bot commands" tabs={[{ value: 'builds', label: 'Builds' }, { value: 'uniques', label: 'Uniques' }, { value: 'showcase', label: 'Showcase' }, { value: 'farms', label: 'Farms' }]} value={tab} onchange={(v) => (tab = v)} panel={tabPanel} />
{/snippet}

{#snippet itemname()}
  <div class="row">
    <ItemName name="Headhunter" />
    <ItemName name="Cadiro's Gambit" rarity="rare" />
    <ItemName name="Sapphire Ring of the Fox" rarity="magic" />
    <ItemName name="Heavy Belt" rarity="normal" />
    <ItemName name="Clickable" onclick={() => {}} />
  </div>
{/snippet}
{#snippet itemthumb()}<div class="row"><ItemThumb src={null} size="sm" /><ItemThumb src={null} /><ItemThumb src={null} size="lg" /></div><p class="note">Pictures aren&rsquo;t downloaded in dev, so these show the placeholder.</p>{/snippet}
{#snippet itemcard()}
  <div class="cards">
    <ItemCard name="Headhunter" base={'Heavy Belt \u{b7} Belt'} img={null} onopen={() => (drawerOpen = true)}><PlayerChip name="The Director" color={C.witch} href="#ItemCard" /></ItemCard>
    <ItemCard name="Prism of Belief" base={'Diamond \u{b7} Jewel'} img={null} onopen={() => {}}><PlayerChip name="Lar Ping" color={C.mercenary} /><PlayerChip name="The Director" color={C.witch} /><PlayerChip name="Bartholomew" color={C.monk} /></ItemCard>
    <ItemCard name="Mageblood" base="Utility Belt" slot="Belt" img={null} layout="row" onopen={() => {}}><PlayerChip name="Lar Ping" color={C.mercenary} /></ItemCard>
    <ItemCard name="The Unbreakable Will of the Ancestors" base={'Crimson Amulet \u{b7} Amulet'} img={null} />
  </div>
{/snippet}
{#snippet ttA()}<p>Amulet</p><p>Requires: <b>Level 60</b></p><p>Item Level: <b>79</b></p>{/snippet}
{#snippet ttB()}<p class="implicit">+10 to Spirit</p>{/snippet}
{#snippet ttC()}<p class="mod">+45 to Spirit</p><p class="mod">37% increased Evasion Rating</p><p class="mod">+37% to Fire Resistance</p>{/snippet}
{#snippet ttD()}<p>Quiver</p><p>Requires: <b>Level 66</b></p>{/snippet}
{#snippet ttE()}<p class="mod">8% increased Attack Speed</p><p class="flavour">One can never fully eliminate chance.</p>{/snippet}
{#snippet ttArt()}<ItemThumb src={null} />{/snippet}
{#snippet tooltip()}
  <div class="row top">
    <ItemTooltip header={poster} name="Hate Idol" base="Solar Amulet" sections={[{ key: 'base', block: ttA }, { key: 'implicit', block: ttB }, { key: 'mods', block: ttC }]} art={ttArt} />
    <ItemTooltip name="Cadiro's Gambit" base="Primed Quiver" rarity="rare" sections={[{ key: 'base', block: ttD }, { key: 'mods', block: ttE }]} />
  </div>
{/snippet}
{#snippet feed()}
  <div class="feed"><FeedList>
    <FeedEntry name="Lavianga's Spirits" img={null} meta={'The Director \u{b7} 7 days ago'} onopen={() => {}} />
    <FeedEntry name="Blood of the Warrior" img={null} meta={'The Director \u{b7} 7 days ago'} />
    <FeedEntry name="The Unbreakable Will of the Ancestors" img={null} meta={'Bartholomew Longname-Smythe \u{b7} just now'} />
  </FeedList></div>
{/snippet}

{#snippet avatar()}<div class="row"><Avatar name="Lar Ping" color={C.mercenary} /><Avatar name="The Director" color={C.witch} size={48} /><Avatar name="?" size={28} /></div>{/snippet}
{#snippet chip()}<div class="row"><PlayerChip name="Lar Ping" color={C.mercenary} href="#PlayerChip" /><PlayerChip name="The Director" color={C.witch} /><PlayerChip name="Ranger Rick" color={C.ranger} /><PlayerChip name="(left server)" /></div>{/snippet}
{#snippet prow()}
  <div class="narrow">
    <div class="stack sm">
      <PlayerRow rank={1} name="Lar Ping" subtitle="Gemling Legionnaire" level={92} color={C.mercenary} href="#PlayerRow" />
      <PlayerRow rank={2} name="The Director" subtitle="Blood Mage" level={88} color={C.witch} href="#PlayerRow" />
      <PlayerRow name="Bartholomew Longname-Smythe" subtitle="No character yet" />
    </div>
  </div>
{/snippet}
{#snippet pcard()}
  <div class="cards">
    <PlayerCard name="Lar Ping" subtitle={'Mercenary \u{b7} Gemling Legionnaire'} color={C.mercenary} href="#PlayerCard" stats={[{ value: 2, label: 'builds' }, { value: 2, label: 'build-enabling' }, { value: 4, label: 'nice to have' }, { value: 2, label: 'farms' }]} />
    <PlayerCard name="The Director" subtitle={'Witch \u{b7} Blood Mage'} color={C.witch} href="#PlayerCard" stats={[{ value: 1, label: 'build' }, { value: 0, label: 'farms' }]} />
  </div>
{/snippet}
{#snippet stat()}<StatLine stats={[{ value: 2, label: 'builds' }, { value: 2, label: 'build-enabling' }, { value: 4, label: 'nice to have' }, { value: 2, label: 'farms' }]} />{/snippet}

{#snippet table()}
  <DataTable heads={[{ key: 'unique', label: 'Unique' }, { key: 'slot', label: 'Slot' }, { key: 'wanted', label: 'Wanted by' }, { key: 'found', label: 'Found', end: true }]}>
    <tr class="group"><th scope="colgroup" colspan="4">Flask</th></tr>
    <tr><td><span class="cell"><ItemThumb src={null} size="sm" /><ItemName name="Lavianga's Spirits" href="#DataTable" /></span></td><td class="muted">Flask</td><td><PlayerChip name="Lar Ping" color={C.mercenary} /></td><td class="end">0</td></tr>
    <tr class="group"><th scope="colgroup" colspan="4">Charm</th></tr>
    <tr><td><span class="cell"><ItemThumb src={null} size="sm" /><ItemName name="Nascent Hope" href="#DataTable" /></span></td><td class="muted">Charm</td><td><PlayerChip name="Lar Ping" color={C.mercenary} /> <PlayerChip name="The Director" color={C.witch} /></td><td class="end">2</td></tr>
    <tr><td><span class="cell"><ItemThumb src={null} size="sm" /><ItemName name="Rite of Passage" href="#DataTable" /></span></td><td class="muted">Charm</td><td><PlayerChip name="The Director" color={C.witch} /></td><td class="end">1</td></tr>
  </DataTable>
{/snippet}
{#snippet meter()}
  <div class="stack sm">
    <Meter label="Mercenary" sublabel="Gemling Legionnaire" value={2} max={2} valueText="2 builds" tone="class" color={C.mercenary} />
    <Meter label="Witch" sublabel="Blood Mage" value={1} max={2} valueText="1 build" tone="class" color={C.witch} />
    <Meter label="Abyss" sublabel="Lar Ping, The Director" value={2} max={2} valueText="2 players" />
    <Meter label="Life" value={72} max={100} valueText="72%" tone="life" />
    <Meter label="Mana" value={45} max={100} valueText="45%" tone="mana" />
  </div>
{/snippet}
{#snippet linktile()}
  <div class="cards">
    <LinkTile href="https://mobalytics.gg" title="Mobalytics builds" domain="mobalytics.gg" />
    <LinkTile href="https://poe.ninja" title="poe.ninja builds" domain="poe.ninja" />
    <LinkTile href="https://pathofbuilding.community" title="Path of Building (PoE2)" domain="pathofbuilding.community" />
  </div>
{/snippet}
{#snippet copyfield()}<div class="narrow wide"><CopyField text="https://example.com/fat-ark-private-league" what="invite link" /></div>{/snippet}
{#snippet steps()}<StepList steps={[{ key: 'invite', text: 'Open the invite link and accept it.' }, { key: 'make', text: 'Make a new character.' }, { key: 'league', text: 'Choose the Fat Ark private league for that character.' }]} />{/snippet}
{#snippet code()}<p>Add with <Code>/build add</Code>, or paste in <Code>#found-uniques</Code>.</p>{/snippet}
{#snippet kbd()}<p>Press <Kbd key="/" /> to search, <Kbd key="Esc" /> to close, <Kbd key="Ctrl" /> + <Kbd key="Alt" /> + <Kbd key="C" /> to copy an item.</p>{/snippet}

{#snippet addBuild()}<Button size="sm">Add a build</Button>{/snippet}
{#snippet retry()}<Button size="sm">Try again</Button>{/snippet}
{#snippet empty()}
  <div class="grid2">
    <EmptyState text="None yet. Paste in #found-uniques." />
    <EmptyState text={'You haven\u{2019}t added a build.'} action={addBuild} />
  </div>
{/snippet}
{#snippet error()}<ErrorState title={'Couldn\u{2019}t load the board'} detail="The data file answered HTTP 500." action={retry} />{/snippet}
{#snippet spinner()}<div class="row"><Spinner /><Spinner label="Signing in" /></div>{/snippet}
{#snippet status()}<div class="row"><StatusDot>Updated 7 days ago</StatusDot><StatusDot tone="idle">Not signed in</StatusDot><StatusDot tone="bad">Couldn&rsquo;t load</StatusDot></div>{/snippet}
{#snippet tip()}<p>Updated <Tooltip text="28 Nov 2026, 14:31">7 days ago</Tooltip>.</p>{/snippet}

{#snippet barBrand()}<Brand href="#TopBar" name="Fat Ark" tagline="League Board" {logo} />{/snippet}
{#snippet navLinks(at: string, label: string)}
  <NavBar {label}>
  <NavLink href="#TopBar" current={at === 'home'} icon={homeI}>Home</NavLink>
  <NavLink href="#TopBar" current={at === 'wishlist'} icon={heartI}>Wishlist</NavLink>
  <NavMenu label="League" icon={leagueI} items={[{ href: '#TopBar-leaderboard', label: 'Leaderboard' }, { href: '#TopBar-players', label: 'Players' }, { href: '#TopBar-builds', label: 'Builds' }]} />
  <NavMenu label="Loot" icon={gemI} items={[{ href: '#TopBar-showcase', label: 'Showcase' }, { href: '#TopBar-found-uniques', label: 'Found uniques' }]} />
  </NavBar>
{/snippet}
{#snippet barNav()}{@render navLinks('home', 'TopBar example')}{/snippet}
{#snippet sampleNav()}{@render navLinks('wishlist', 'Sample page')}{/snippet}
{#snippet homeNav()}{@render navLinks('home', 'Sample home page')}{/snippet}
{#snippet barEnd()}<StatusDot>Updated 7 days ago</StatusDot>{/snippet}
{#snippet topbar()}
  <div class="bleed">
    <TopBar brand={barBrand} nav={barNav} end={barEnd} />
    <Strip>1.0 launches in <span class="strip-value">6d 0h 54m 27s</span></Strip>
  </div>
{/snippet}
{#snippet brand()}<div class="row"><Brand href="#Brand" name="Fat Ark" tagline="League Board" {logo} /></div>{/snippet}
{#snippet navbar()}<NavBar label="NavBar example"><NavLink href="#NavBar" current>Home</NavLink><NavLink href="#NavBar">Wishlist</NavLink><NavMenu label="League" items={[{ href: '#NavBar-leaderboard', label: 'Leaderboard' }, { href: '#NavBar-players', label: 'Players' }]} /></NavBar>{/snippet}
{#snippet navlink()}<NavBar label="NavLink example"><NavLink href="#NavLink" current>Current</NavLink><NavLink href="#NavLink">Other</NavLink></NavBar>{/snippet}
{#snippet navmenu()}<NavBar label="NavMenu example"><NavMenu label="League" items={[{ href: '#NavMenu-leaderboard', label: 'Leaderboard' }, { href: '#NavMenu-players', label: 'Players' }]} /><NavMenu label="Help" items={[{ href: '#NavMenu-new-player', label: 'New player', current: true }, { href: '#NavMenu-resources', label: 'Resources' }]} /></NavBar>{/snippet}
{#snippet strip()}<div class="bleed"><Strip>1.0 launches in <span class="strip-value">6d 0h 54m 27s</span></Strip></div>{/snippet}

{#snippet homepage()}
  <div class="bleed">
    <TopBar brand={barBrand} nav={homeNav} end={barEnd} />
    <Strip>1.0 launches in <span class="strip-value">6d 0h 54m 27s</span></Strip>
    <div class="sample home">
      <div class="h-centre">
        <PageHeader title="Quick start">{#snippet help()}Everything you need to play with Fat Ark.{/snippet}</PageHeader>
        <div class="stack">
          <Callout title="Join our Discord" text="Get set up in a couple of minutes." action={dialog} />
          <Callout title="New to POE? Start with this" text="Beginner builds, what gear to keep and tips." action={guide} />
        </div>
        <SectionHeading text="Join the private league" />
        <div class="stack sm">
        <CopyField text="https://example.com/fat-ark-private-league" what="invite link" />
        <StepList steps={[{ key: 'invite', text: 'Open the invite link and accept it.' }, { key: 'make', text: 'Make a new character.' }, { key: 'league', text: 'Choose the Fat Ark private league for that character.' }]} />
        </div>
        <SectionHeading text="Using the Discord bot" />
        {@render tabs()}
      </div>
      <div class="h-left"><Panel variant="focal" title="Leaderboard" titleAlign="center" padding="sm">{@render ladder()}</Panel></div>
      <div class="h-right">
        <SectionHeading text="Recently found" level={3} />
        <FeedList>
          <FeedEntry name="Lavianga's Spirits" img={null} meta={'The Director \u{b7} 7 days ago'} onopen={() => {}} />
          <FeedEntry name="Blood of the Warrior" img={null} meta={'The Director \u{b7} 7 days ago'} />
          <FeedEntry name="The Unbreakable Will of the Ancestors" img={null} meta={'Bartholomew Longname-Smythe \u{b7} just now'} />
        </FeedList>
      </div>
    </div>
  </div>
{/snippet}
{#snippet wishlistpage()}
  <div class="bleed">
    <TopBar brand={barBrand} nav={sampleNav} end={barEnd} />
    <div class="sample">
      <PageHeader title="Wishlist">
        {#snippet help()}Found one? Paste in <Code>#found-uniques</Code>.{/snippet}
        {#snippet actions()}
          <SegmentedControl label="Tier" items={[{ value: 'all', label: 'All' }, { value: 'core', label: 'Build-enabling' }, { value: 'nice', label: 'Nice to have' }]} value={tier} onchange={(v) => (tier = v)} />
          <Select label="Slot" items={SLOTS} value={slot} onchange={(v) => (slot = v)} />
        {/snippet}
      </PageHeader>
      <SectionHeading text="Build-enabling" count={4} tone="core" />
      <SectionHeading text="Belt" level={3} />
      <CardGrid>
        <ItemCard name="Headhunter" base="Heavy Belt" img={null} showSlot={false} onopen={() => (drawerOpen = true)}><PlayerChip name="The Director" color={C.witch} /></ItemCard>
        <ItemCard name="Mageblood" base="Utility Belt" img={null} showSlot={false} onopen={() => {}}><PlayerChip name="Lar Ping" color={C.mercenary} /><PlayerChip name="Bartholomew" color={C.monk} /></ItemCard>
      </CardGrid>
      <SectionHeading text="Body Armour" level={3} />
      <CardGrid>
        <ItemCard name="Temporalis" base="Silk Robe" img={null} showSlot={false} onopen={() => {}}><PlayerChip name="The Director" color={C.witch} /></ItemCard>
        <ItemCard name="The Unbreakable Will of the Ancestors" base="Full Plate" img={null} showSlot={false} onopen={() => {}}><PlayerChip name="Lar Ping" color={C.mercenary} /></ItemCard>
      </CardGrid>
      <SectionHeading text="Nice to have" count={3} tone="nice" />
      {@render table()}
    </div>
  </div>
{/snippet}

{#snippet dialog()}
  <Dialog title="Get set up" trigger="Get set up">
    <p class="note">Link your Path of Exile account, then add your build.</p>
    <CopyField text="/account link" what="/account link" />
  </Dialog>
{/snippet}
{#snippet drawer()}
  <Button onclick={() => (drawerOpen = true)}>Open the drawer</Button>
  <Drawer open={drawerOpen} onclose={() => (drawerOpen = false)} title="Headhunter" titleTone="unique">
    <p class="note">Heavy Belt &middot; Belt</p>
    <SectionHeading text="Wanted by" count={1} level={3} />
    <PlayerChip name="The Director" color={C.witch} />
  </Drawer>
{/snippet}

{#snippet ladder()}
  <div class="ladder">
    <PlayerRow variant="list" rank={1} name="Lar Ping" subtitle="Gemling Legionnaire" level={92} href="#Panel" />
    <PlayerRow variant="list" rank={2} name="The Director" subtitle="Blood Mage" level={88} href="#Panel" />
    <PlayerRow variant="list" rank={4} name="Ranger Rick" subtitle="Deadeye" level={71} href="#Panel" />
  </div>
{/snippet}
{#snippet poster()}<div class="poster"><Avatar name="The Director" color={C.witch} size={28} decorative /><span><b>The Director</b> <small>Blood Mage, crafted Nov 28</small></span><CopyButton text="@TheDirector " what="to TheDirector" label="Whisper" /></div>{/snippet}
{#snippet checkboxgroup()}<CheckboxGroup legend="Tick the uniques Gemling Flameblast needs to work" items={[{ value: 'hh', label: 'Headhunter' }, { value: 'mb', label: 'Mageblood' }, { value: 'pb', label: 'Prism of Belief' }]} value={needed} onchange={(v) => (needed = v)} />{/snippet}
{#snippet gem()}<NavIcon name="gem" />{/snippet}
{#snippet checkboxtile()}
  <div class="tiles">
    {#each [{ id: 'abyss', label: 'Abyss' }, { id: 'ritual', label: 'Ritual' }, { id: 'expedition', label: 'Expedition' }, { id: 'breach', label: 'Breach' }] as f (f.id)}
      <CheckboxTile checked={farms.includes(f.id)} onchange={(on) => (farms = on ? [...farms, f.id] : farms.filter((x) => x !== f.id))} icon={gem}>{f.label}</CheckboxTile>
    {/each}
  </div>
{/snippet}
{#snippet cardgrid()}
  <CardGrid>
    <ItemCard name="Headhunter" base="Heavy Belt" img={null} onopen={() => {}}><PlayerChip name="The Director" color={C.witch} /></ItemCard>
    <ItemCard name="Mageblood" base="Utility Belt" img={null} onopen={() => {}}><PlayerChip name="Lar Ping" color={C.mercenary} /></ItemCard>
    <ItemCard name="Prism of Belief" base="Diamond" img={null} onopen={() => {}}><PlayerChip name="Lar Ping" color={C.mercenary} /></ItemCard>
    <ItemCard name="Temporalis" base="Silk Robe" img={null} onopen={() => {}}><PlayerChip name="The Director" color={C.witch} /></ItemCard>
  </CardGrid>
{/snippet}
{#snippet badge()}<div class="row"><Badge tone="gold">Playing now</Badge><Badge>Newest</Badge><Badge tone="danger">Left server</Badge></div>{/snippet}
{#snippet statusmessage()}<div class="row"><Button size="sm" onclick={() => (saved = saved ? '' : 'Saved')}>Toggle</Button><StatusMessage label="Save status" message={saved} /><StatusMessage label="Error status" tone="danger" message={'Couldn\u{2019}t save. Try again.'} /></div>{/snippet}
{#snippet confirminline()}
  {#if confirming}
    <ConfirmInline label="Confirm removing Gemling Flameblast" message="Remove Gemling Flameblast? Its uniques leave your wishlist unless another build wants them." confirmLabel="Remove build" onkeep={() => (confirming = false)} onconfirm={() => (confirming = false)} />
  {:else}
    <Button size="sm" variant="danger" onclick={() => (confirming = true)}>Remove</Button>
  {/if}
{/snippet}

{#snippet buildrow()}
  <div class="stack sm">
    <BuildRow name="Gemling Flameblast" ascendancy="Gemling Legionnaire" uniqueCount={3} classIcon={null} color={C.mercenary} link="https://pobb.in/example" playing={false} implicitCurrent needed={['hh']} uniques={[{ value: 'hh', label: 'Headhunter' }, { value: 'mb', label: 'Mageblood' }, { value: 'pb', label: 'Prism of Belief' }]} onsetplaying={() => {}} onsaveneeded={() => {}} onremove={() => {}} />
    <BuildRow name="Ember Comet Storm" ascendancy="Blood Mage" uniqueCount={0} classIcon={null} color={C.witch} playing uniques={[]} needed={[]} onsetplaying={() => {}} onsaveneeded={() => {}} onremove={() => {}} />
  </div>
{/snippet}

{#snippet catalogue()}
  <section id="foundations">
    <h2 class="group">Foundations</h2>
    {@render spec('Colour', 'Charcoal and black with antique gold. Crimson only for danger and life, cold blue only for mana.', colour)}
    {@render spec('Type', 'One small-caps serif for anything you scan, one plain serif for anything you read.', type)}
    {@render spec('Space', 'A 4px-based scale. Corners are square everywhere (--radius: 0).', space)}
    {@render spec('Materials', 'Grain, see-through panels, metal gradients, bevels and frames. Components build their flair from these.', materials)}
  </section>
  <section id="actions">
    <h2 class="group">Actions</h2>
    {@render spec('Button', 'Primary once per screen; secondary for the rest; ghost for quiet actions; danger for things that can\u{2019}t be undone.', button)}
    {@render spec('IconButton', 'A square button with only an icon: the phone menu, search.', iconbutton)}
    {@render spec('CopyButton', 'Copies text and says so for a moment.', copybutton)}
    {@render spec('TextLink', 'Links in text, and the small "more" and "back" links.', textlink)}
  </section>
  <section id="inputs">
    <h2 class="group">Inputs</h2>
    {@render spec('TextField', 'A filter or search box with its label inside.', textfield)}
    {@render spec('Select', 'A dropdown for short, fixed lists.', select)}
    {@render spec('Combobox', 'A dropdown you can type in, for lists that grow with the league.', combobox)}
    {@render spec('SegmentedControl', 'A few choices, all on show.', segmented)}
    {@render spec('Checkbox', 'An on/off choice in a form.', checkbox)}
    {@render spec('CheckboxGroup', 'A labelled set of checkboxes, like a build\u{2019}s must-have uniques.', checkboxgroup)}
    {@render spec('CheckboxTile', 'A tickable tile with a picture, like the farms on My page.', checkboxtile)}
    {@render spec('Textarea', 'Longer pasted text, like an item copied from the game.', textarea)}
    {@render spec('Slider', 'A number on a range: a thin track and a small lozenge.', slider)}
  </section>
  <section id="layout">
    <h2 class="group">Layout</h2>
    {@render spec('PageHeader', 'The page title, its help line, an optional back link and filters.', pageheader)}
    {@render spec('SectionHeading', 'Labels a part of a page (h2) or a group inside one (h3).', sectionheading)}
    {@render spec('Panel', 'A box for content: plain, or focal for the thing that matters.', panel)}
    {@render spec('CardGrid', 'Cards in as many columns as fit.', cardgrid)}
    {@render spec('Callout', 'A call to action with a title, a line and a button.', callout)}
    {@render spec('Notice', 'A heads-up inside a page. Danger is crimson.', notice)}
    {@render spec('Tabs', 'Switches between views of one thing.', tabs)}
  </section>
  <section id="items">
    <h2 class="group">Items</h2>
    {@render spec('ItemName', 'An item\u{2019}s name in its rarity colour.', itemname)}
    {@render spec('ItemThumb', 'An item picture in a dark well; 32, 72 or 112px.', itemthumb)}
    {@render spec('ItemCard', 'A wanted item: picture, name, base and who wants it. Opens the item.', itemcard)}
    {@render spec('ItemTooltip', 'An item as the game prints it, for the showcase.', tooltip)}
    {@render spec('FeedEntry', 'One line of a feed, like Recently found. Goes inside a FeedList.', feed)}
    {@render spec('FeedList', 'The list that holds FeedEntries.', feed)}
  </section>
  <section id="players">
    <h2 class="group">Players</h2>
    {@render spec('Avatar', 'A Discord picture, or the first letter. Ringed in the class tint.', avatar)}
    {@render spec('PlayerChip', 'A player\u{2019}s name as a small tag, tinted by class.', chip)}
    {@render spec('PlayerRow', 'A player in a list: rank, avatar, name, class and level.', prow)}
    {@render spec('PlayerCard', 'A player on the Players page.', pcard)}
    {@render spec('BuildRow', 'One build on My page: class, name, ascendancy, its uniques and what you can do with it.', buildrow)}
    {@render spec('StatLine', 'A row of counts.', stat)}
  </section>
  <section id="data">
    <h2 class="group">Data</h2>
    {@render spec('DataTable', 'Rows of data. Flat rows, heading rows for groups; scrolls sideways on a phone.', table)}
    {@render spec('Meter', 'A count as a bar: classes, farms.', meter)}
    {@render spec('LinkTile', 'A link to another site, on Resources.', linktile)}
    {@render spec('CopyField', 'A link or command to copy.', copyfield)}
    {@render spec('StepList', 'Numbered steps.', steps)}
    {@render spec('Code', 'A command or channel inside a sentence.', code)}
    {@render spec('Kbd', 'A key to press.', kbd)}
  </section>
  <section id="feedback">
    <h2 class="group">Feedback</h2>
    {@render spec('EmptyState', 'When a list has nothing in it.', empty)}
    {@render spec('ErrorState', 'When something failed. Crimson.', error)}
    {@render spec('Spinner', 'Waiting for something.', spinner)}
    {@render spec('StatusDot', 'A short status with a coloured mark.', status)}
    {@render spec('Badge', 'A small status tag.', badge)}
    {@render spec('StatusMessage', 'Quiet feedback after a save, read out by screen readers.', statusmessage)}
    {@render spec('ConfirmInline', 'Asks before something that can\u{2019}t be undone, in place.', confirminline)}
    {@render spec('Tooltip', 'Extra detail on hover or tap.', tip)}
  </section>
  <section id="shell">
    <h2 class="group">Navigation</h2>
    {@render spec('TopBar', 'The bar at the top of every page: brand, nav and status.', topbar)}
    {@render spec('Brand', 'The logo and site name.', brand)}
    {@render spec('NavBar', 'The site links: a nav landmark holding NavLinks and NavMenus.', navbar)}
    {@render spec('NavLink', 'A page in the nav. The open one is gold, with a gold line.', navlink)}
    {@render spec('NavMenu', 'A nav entry that opens a list of pages.', navmenu)}
    {@render spec('Strip', 'A thin band under the top bar.', strip)}
  </section>
  <section id="overlays">
    <h2 class="group">Overlays</h2>
    {@render spec('Dialog', 'A popup over the page for a short task.', dialog)}
    {@render spec('Drawer', 'A panel from the side with an item\u{2019}s details.', drawer)}
  </section>
  <section id="pages">
    <h2 class="group">Sample pages</h2>
    {@render spec('HomePage', 'The home page built from the components: leaderboard, quick start and recent finds.', homepage)}
    {@render spec('WishlistPage', 'The Wishlist page built from the components, to judge them together.', wishlistpage)}
  </section>
{/snippet}

<div class="ds">
  <aside class="index">
    <b>Fat Ark UI</b>
    <small>Dev only &middot; src/ui</small>
    <nav aria-label="Components">
      {#each GROUPS as g (g.id)}
        <a class="grp" href="#{g.id}">{g.name}</a>
        {#each g.parts as p (p)}<a href="#{p}">{p}</a>{/each}
      {/each}
    </nav>
  </aside>
  <main>
    <h1 class="title">Design system</h1>
    <p class="lede">Base styles: flat near-black panels, thin bronze lines, square corners, small-caps serif labels. Flair comes next, one component at a time.</p>
    {@render catalogue()}
  </main>
</div>

<style>
  .ds { display: grid; grid-template-columns: 220px minmax(0, 1fr); min-height: 100vh; }
  .index { position: sticky; top: 0; height: 100vh; overflow-y: auto; padding: var(--s-5) var(--s-4); border-right: 1px solid var(--line); background: var(--well); scrollbar-width: thin; }
  .index > b { display: block; color: var(--gold-hi); font: var(--t-lg) var(--font-display); letter-spacing: var(--track); }
  .index > small { color: var(--faint); font: var(--t-xs) var(--font-mono); }
  .index nav { display: grid; margin-top: var(--s-4); }
  .index a { padding: 2px 0 2px var(--s-3); color: var(--muted); font-size: var(--t-sm); text-decoration: none; }
  .index a:hover { color: var(--gold-hi); }
  .index a.grp { margin-top: var(--s-3); padding-left: 0; color: var(--parchment); font: var(--t-sm) var(--font-display); letter-spacing: var(--track-wide); }
  main { max-width: 1040px; padding: var(--s-6) var(--s-6) 120px; }
  .title { margin: 0; color: var(--gold-hi); font: 400 var(--t-2xl) var(--font-display); letter-spacing: var(--track); }
  .lede { margin: var(--s-2) 0 0; color: var(--muted); font-style: italic; max-width: 70ch; }
  .group { margin: var(--s-7) 0 0; padding-bottom: var(--s-2); border-bottom: 1px solid var(--bronze); color: var(--parchment); font: 400 var(--t-xl) var(--font-display); letter-spacing: var(--track-wide); }
  .spec { padding: var(--s-5) 0; border-bottom: 1px solid var(--line); scroll-margin-top: var(--s-4); }
  .spec header { display: flex; flex-wrap: wrap; align-items: baseline; gap: var(--s-1) var(--s-3); margin-bottom: var(--s-4); }
  .spec h3 { margin: 0; color: var(--gold-hi); font: 400 var(--t-md) var(--font-mono); }
  .spec header p { margin: 0; color: var(--muted); font-size: var(--t-sm); }
  .demo { min-width: 0; }
  .demo > p, .note { margin: var(--s-2) 0 0; color: var(--muted); font-size: var(--t-sm); }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s-3); }
  .row + .row { margin-top: var(--s-3); }
  .row.top { align-items: flex-start; }
  .stack { display: grid; gap: var(--s-4); }
  .stack.sm { gap: var(--s-2); }
  .narrow { max-width: 360px; margin-top: var(--s-3); }
  .narrow.wide { max-width: 520px; margin-top: 0; }
  .grid2 { display: grid; grid-template-columns: repeat(auto-fit, minmax(240px, 1fr)); align-items: start; gap: var(--s-3); }
  .roomy { gap: var(--s-6); padding: var(--s-3); }
  .cards { display: grid; grid-template-columns: repeat(auto-fill, minmax(280px, 1fr)); gap: var(--s-3); }
  .feed { display: grid; gap: var(--s-3); margin: 0; padding: 0; max-width: 320px; }
  .bleed { border: 1px solid var(--line); }
  .sample { padding: var(--s-5) var(--s-5) var(--s-6); }
  .home { display: grid; grid-template-columns: 230px minmax(0, 1fr) 260px; grid-template-areas: "left centre right"; align-items: start; gap: var(--s-5); }
  .h-centre { grid-area: centre; min-width: 0; }
  .h-left { grid-area: left; }
  .h-right { grid-area: right; min-width: 0; }
  .h-right :global(h3) { margin-top: 0; }
  @media (max-width: 1100px) { .home { grid-template-columns: minmax(0, 1fr); grid-template-areas: "centre" "left" "right"; } }
  @media (max-width: 767px) { .sample { padding: var(--s-4) var(--s-3) var(--s-5); } }
  .tiles { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: var(--s-2); max-width: 680px; }
  .poster { display: flex; align-items: center; gap: var(--s-2); padding: var(--s-2) var(--s-3); text-align: left; }
  .poster span { flex: 1; min-width: 0; line-height: 1.25; }
  .poster small { display: block; color: var(--muted); font: var(--t-xs) var(--font-body); }
  .tokrow { display: grid; grid-template-columns: 140px minmax(0, 1fr); gap: var(--s-3); padding: var(--s-2) 0; }
  .toklabel { color: var(--parchment); font: var(--t-sm) var(--font-display); letter-spacing: var(--track); }
  .swatches { display: flex; flex-wrap: wrap; gap: var(--s-3); }
  .sw { display: grid; gap: 2px; width: 96px; }
  .sw span { height: 36px; border: 1px solid var(--line-2); }
  .sw code, .ty code, .spc code { color: var(--faint); font: var(--t-xs) var(--font-mono); }
  .types { display: grid; gap: var(--s-2); }
  .ty { display: grid; grid-template-columns: 70px minmax(0, 1fr) minmax(0, 1fr); align-items: baseline; gap: var(--s-4); }
  .disp { color: var(--gold-hi); font-family: var(--font-display); letter-spacing: var(--track); }
  .spaces { display: grid; gap: var(--s-2); }
  .spc { display: grid; grid-template-columns: 70px auto; align-items: center; gap: var(--s-3); }
  .spc span { height: 10px; background: var(--bronze); }
  .mats { display: flex; flex-wrap: wrap; gap: var(--s-3); }
  .mat { display: grid; gap: 4px; width: 150px; }
  .mat > span { height: 90px; border: 1px solid var(--line-2); }
  .mat.bar > span { height: 14px; border: 0; }
  .mat code, .glassdemo code { color: var(--faint); font: var(--t-xs) var(--font-mono); }
  .plate { background: var(--raised); }
  .plate.sunk { background: var(--well); }
  .glassdemo { position: relative; display: flex; gap: var(--s-3); padding: var(--s-4); max-width: 520px; }
  .glassdemo i { position: absolute; inset: 0; background: linear-gradient(110deg, #3a2a16 0 30%, #5a1418 30% 55%, #1d2c44 55%); }
  .glassdemo div { position: relative; flex: 1; padding: var(--s-4) var(--s-3); background: var(--grain), var(--glass); border: 1px solid var(--line); }
  .glassdemo .solid { background: var(--panel); }
  .frames { display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: var(--s-5); max-width: 620px; padding: 4px; }
  .fr { padding: var(--s-4) var(--s-5); background: var(--grain), var(--glass-2); border: var(--rail-width) solid; border-color: var(--rail-color); box-shadow: var(--rail-shadow), var(--bevel); }
  .fr.bronze { border-color: #9a7a52 #7a5c3a #4e3a24 #7a5c3a; }
  .fr b { color: var(--gold-hi); font: 400 var(--t-lg) var(--font-display); letter-spacing: var(--track); }
  .fr p { margin: var(--s-1) 0 0; color: var(--fg); }
  @media (max-width: 860px) {
    .ds { grid-template-columns: minmax(0, 1fr); }
    .index { position: static; height: auto; border-right: 0; border-bottom: 1px solid var(--line); }
    .index nav { display: none; }
    main { padding: var(--s-5) var(--s-4) 80px; }
    .tokrow, .ty { grid-template-columns: minmax(0, 1fr); gap: var(--s-1); }
  }
</style>
