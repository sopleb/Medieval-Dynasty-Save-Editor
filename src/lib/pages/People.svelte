<script lang="ts">
  import { untrack } from 'svelte';
  import { app, msg } from '$lib/state.svelte';
  import { api } from '$lib/api/client';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import NumField from '$lib/components/NumField.svelte';
  import Slider from '$lib/components/Slider.svelte';
  import type { Npc, NpcRef, Relations } from '$lib/api/types';

  const MAX = 100;
  type Filter = 'mine' | 'free' | 'other' | 'all';

  let rel = $state.raw<Relations | null>(null);
  let filter = $state<Filter>('mine');
  let query = $state('');
  let sel = $state<number | null>(null);
  /** Live slider value while dragging, per player key. */
  let drag = $state<Record<string, number>>({});

  async function load() {
    try {
      rel = await api.relations();
      if (sel === null || !rel.npcs[sel]) sel = rel.npcs.find((n) => n.village === 0)?.index ?? rel.npcs[0]?.index ?? null;
    } catch (e) {
      app.toast(msg(e));
    }
  }
  $effect(() => {
    void app.epoch;
    untrack(load);
  });

  const villageName = (v: number) => (v === 0 ? 'Your village' : v === 1 ? 'No village' : `Village ${v}`);
  const inFilter = (n: Npc) =>
    filter === 'all' || (filter === 'mine' && n.village === 0) || (filter === 'free' && n.village === 1) || (filter === 'other' && n.village > 1);
  const count = (f: Filter) => rel?.npcs.filter((n) => f === 'all' || (f === 'mine' ? n.village === 0 : f === 'free' ? n.village === 1 : n.village > 1)).length ?? 0;
  const list = $derived.by(() => {
    if (!rel) return [];
    const q = query.trim().toLowerCase();
    return rel.npcs.filter((n) => inFilter(n) && (!q || n.name.toLowerCase().includes(q))).sort((a, b) => a.name.localeCompare(b.name));
  });
  const cur = $derived(rel && sel !== null ? rel.npcs[sel] : null);
  const moodTop = $derived(rel ? Math.max(0, ...rel.npcs.map((n) => n.mood)) : 0);

  /** Affection rows: one per player in multiplayer, the single value otherwise. */
  const rows = $derived.by(() => {
    if (!rel || !cur) return [];
    if (!rel.multiplayer) return [{ key: 'sp', netId: null as string | null, label: 'Affection', value: cur.affection as number | null }];
    return rel.players.map((p) => ({ key: p.netId, netId: p.netId as string | null, label: p.label, value: cur.coop[p.netId] ?? null }));
  });
  const shortAff = (n: Npc) =>
    rel?.multiplayer ? rel.players.map((p) => n.coop[p.netId] ?? null) : [n.affection];

  async function setAff(netId: string | null, key: string, v: number) {
    if (!cur) return;
    delete drag[key];
    await app.edit(() => api.setAffection(cur.index, netId, v));
  }
  async function maxAll() {
    if (!cur) return;
    for (const r of rows) if (r.value !== MAX) if (!(await app.edit(() => api.setAffection(cur.index, r.netId, MAX)))) return;
  }
  const go = (r: NpcRef | null) => r && (sel = r.index);
</script>

<PageHeader>
  {#snippet aside()}
    <div class="tabs" role="tablist" aria-label="Who">
      {#each [['mine', 'Your village'], ['free', 'No village'], ['other', 'Other villages'], ['all', 'All']] as [f, label]}
        <button role="tab" class="chip" class:on={filter === f} aria-selected={filter === f} onclick={() => (filter = f as Filter)}>
          {label} <span class="mono n">{count(f as Filter)}</span>
        </button>
      {/each}
    </div>
  {/snippet}
</PageHeader>

{#if !rel}
  <p class="none">Reading villagers…</p>
{:else}
  <div class="cols">
    <section class="left">
      <input class="input q" type="search" placeholder="Find by name" aria-label="Find by name" bind:value={query} spellcheck="false" />
      {#if rel.multiplayer}
        <div class="legend mono">
          Affection: {#each rel.players as p, i}<span>{i ? ' · ' : ''}{p.label}</span>{/each}
        </div>
      {/if}
      <div class="scroll list">
        {#each list as n (n.index)}
          <button class="row" class:on={sel === n.index} onclick={() => (sel = n.index)}>
            <span class="nm">{n.name}</span>
            <span class="mono meta">{n.female ? 'F' : 'M'} {Math.floor(n.age)}{n.partner ? ' · ♥' : ''}{n.pregnant ? ' · expecting' : ''}</span>
            <span class="affs">
              {#each shortAff(n) as a}
                <span class="bar" title={a === null ? 'Never talked' : `Affection ${a}`}><i style:width="{a ?? 0}%" class:unk={a === null}></i></span>
              {/each}
            </span>
          </button>
        {:else}
          <p class="none">Nobody here{query ? ' by that name' : ''}.</p>
        {/each}
      </div>
    </section>

    {#if cur}
      {#key cur.index}
        <section class="detail scroll rise">
          <div class="head">
            <h2 class="display">{cur.name}</h2>
            <div class="tags mono">
              <span>{cur.female ? 'Woman' : 'Man'}, {Math.floor(cur.age)}</span>
              <span>{villageName(cur.village)}</span>
              {#if cur.story}<span class="t">Story character</span>{/if}
              {#if cur.vendor}<span class="t">Trader</span>{/if}
              {#if cur.pregnant}<span class="t">Expecting</span>{/if}
            </div>
          </div>

          <div class="card">
            <div class="ch">
              <h3 class="display">Affection</h3>
              <button class="btn sm" disabled={rows.every((r) => r.value === MAX)} onclick={maxAll}>All to {MAX}</button>
            </div>
            {#each rows as r (r.key)}
              {@const shown = drag[r.key] ?? r.value ?? 0}
              <div class="aff">
                <span class="al">{r.label}{#if r.value === null}<span class="mono never">never talked</span>{/if}</span>
                <Slider label="{r.label} affection" value={shown} min={0} max={MAX} oninput={(v) => (drag[r.key] = v)} onchange={(v) => setAff(r.netId, r.key, v)} />
                <NumField label="{r.label} affection" value={r.value ?? 0} min={0} max={MAX} width="70px" oncommit={(v) => setAff(r.netId, r.key, v)} />
              </div>
            {/each}
            <p class="note">
              {#if rel.multiplayer}Each player has their own affection with each villager. Setting it for a player who never talked to
                {cur.name} adds that player's entry.{:else}How much {cur.name} likes you.{/if}
            </p>
          </div>

          <div class="card">
            <h3 class="display">Mood</h3>
            <div class="mood">
              <NumField label="Mood" value={cur.mood} min={0} max={100} decimals={1} width="100px" oncommit={(v) => app.edit(() => api.setMood(cur.index, v))} />
              <span class="note">As the save stores it. The highest mood in this save is {moodTop.toFixed(1)}.</span>
            </div>
          </div>

          <div class="card">
            <h3 class="display">Family</h3>
            <dl class="fam">
              <dt class="label">Partner</dt>
              <dd>{#if cur.partner}<button class="link" onclick={() => go(cur.partner)}>{cur.partner.name}</button>{:else}<span class="dim">None</span>{/if}</dd>
              <dt class="label">Parents</dt>
              <dd>
                {#if cur.mother || cur.father}
                  {#each [cur.mother, cur.father].filter(Boolean) as p}<button class="link" onclick={() => go(p)}>{p!.name}</button>{/each}
                {:else}<span class="dim">Not in the save</span>{/if}
              </dd>
              <dt class="label">Siblings</dt>
              <dd>
                {#each cur.siblings as p}<button class="link" onclick={() => go(p)}>{p.name}</button>{:else}<span class="dim">None</span>{/each}
              </dd>
              <dt class="label">Children</dt>
              <dd>
                {#each cur.children as p}<button class="link" onclick={() => go(p)}>{p.name}</button>{:else}<span class="dim">None</span>{/each}
              </dd>
              {#if cur.candidates.length}
                <dt class="label">Good matches</dt>
                <dd>
                  {#each cur.candidates as c}<button class="link" onclick={() => go(c.npc)}>{c.npc.name} <span class="mono dim">{Math.round(c.matchScore * 100)}%</span></button>{/each}
                </dd>
              {/if}
            </dl>
            <p class="note">Marriages and children are read-only: they tie together houses, both partners and quest state.</p>
          </div>
        </section>
      {/key}
    {/if}
  </div>
{/if}

<style>
  .tabs {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
    justify-content: flex-end;
  }
  .n {
    color: var(--ink-3);
  }
  .chip.on .n {
    color: var(--ground);
  }
  .none {
    color: var(--ink-2);
    padding: 16px var(--pad);
  }
  .cols {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: minmax(0, 0.85fr) minmax(0, 1.15fr);
    gap: 16px;
    padding: 20px var(--pad) 24px;
  }
  .left {
    background: var(--surface);
    display: flex;
    flex-direction: column;
    min-height: 0;
    padding: 16px 0 8px;
  }
  .q {
    margin: 0 16px 10px;
    height: 32px;
    font-size: var(--t-data);
  }
  .legend {
    color: var(--ink-3);
    padding: 0 16px 8px;
  }
  .list {
    flex: 1;
  }
  .row {
    position: relative;
    width: 100%;
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto 96px;
    gap: 12px;
    align-items: center;
    padding: 8px 16px;
    text-align: left;
    border-bottom: 1px solid var(--line);
    transition: background var(--dur) var(--ease);
  }
  .row:hover {
    background: var(--surface-2);
  }
  .row.on {
    background: var(--surface-2);
  }
  .row.on::before {
    content: '';
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    width: 3px;
    background: var(--accent);
  }
  .nm {
    font-weight: 500;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .meta {
    color: var(--ink-2);
  }
  .affs {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .bar {
    display: block;
    height: 4px;
    background: var(--surface-3);
  }
  .bar i {
    display: block;
    height: 100%;
    background: var(--accent);
  }
  .detail {
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-height: 0;
  }
  .head {
    padding: 4px 0 4px;
  }
  h2 {
    margin: 0 0 8px;
    font-size: 48px;
  }
  .tags {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 16px;
    color: var(--ink-2);
  }
  .t {
    color: var(--accent);
  }
  .card {
    background: var(--surface);
    padding: 16px 20px 18px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .ch {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  h3 {
    margin: 0;
    font-size: var(--t-m);
  }
  .aff {
    display: grid;
    grid-template-columns: 170px 1fr auto;
    gap: 14px;
    align-items: center;
  }
  .al {
    display: flex;
    flex-direction: column;
    font-weight: 500;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .never {
    color: var(--ink-3);
    font-weight: 400;
  }
  .mood {
    display: flex;
    gap: 16px;
    align-items: center;
  }
  .note {
    color: var(--ink-2);
    margin: 0;
  }
  .fam {
    margin: 0;
    display: grid;
    grid-template-columns: 130px 1fr;
    gap: 10px 16px;
    align-items: baseline;
  }
  dd {
    margin: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 6px 14px;
  }
  .link {
    color: var(--ink);
    text-decoration: underline;
    text-decoration-color: var(--line-2);
    text-underline-offset: 3px;
  }
  .link:hover {
    color: var(--accent);
    text-decoration-color: var(--accent);
  }
  .dim {
    color: var(--ink-3);
  }
</style>
