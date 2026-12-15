<script lang="ts">
  import { app } from '$lib/state.svelte';
  import { api } from '$lib/api/client';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import PlayerTabs from '$lib/components/PlayerTabs.svelte';
  import Num from '$lib/components/Num.svelte';
  import NumField from '$lib/components/NumField.svelte';
  import Slider from '$lib/components/Slider.svelte';

  const p = $derived(app.current!);
  const ix = $derived(p.index);

  let nameDraft = $state('');
  $effect(() => {
    nameDraft = p.name;
  });
  // live slider preview per stat; commits on release
  let drag = $state<Record<string, number>>({});

  function commitName() {
    const n = nameDraft.trim();
    if (!n) nameDraft = p.name;
    else if (n !== p.name) app.edit(() => api.setPlayerName(ix, n));
  }
  async function setStat(key: string, pct: number) {
    delete drag[key];
    await app.edit(() => api.setStat(ix, key, pct / 100));
  }
  async function fillAll() {
    for (const s of p.stats) if (s.value < 1) if (!(await app.edit(() => api.setStat(ix, s.key, 1)))) return;
  }
  const allFull = $derived(p.stats.every((s) => s.value >= 1));
</script>

<PageHeader title={p.name || `Player ${ix + 1}`}>
  {#snippet aside()}<PlayerTabs />{/snippet}
</PageHeader>

<div class="grid scroll">
  <section class="coins rise" style:--i={0}>
    <span class="label">Coins</span>
    <div class="big num"><Num value={p.coins} decimals={1} /></div>
    <div class="row">
      <NumField label="Coins" value={p.coins} min={0} max={100_000_000} decimals={1} width="180px" big oncommit={(v) => app.edit(() => api.setCoins(ix, v))} />
      <div class="quick">
        {#each [1000, 10000] as n}
          <button class="btn sm" onclick={() => app.edit(() => api.setCoins(ix, p.coins + n))}>+{n.toLocaleString('en-US')}</button>
        {/each}
      </div>
    </div>
    <p class="note">As the game shows them. The save keeps coins in tenths (689.0 is stored as 6890); Reeve converts both ways.</p>
  </section>

  <section class="card rise" style:--i={1}>
    <h2 class="display">Identity</h2>
    <label class="field">
      <span class="label">Name</span>
      <input
        class="input"
        bind:value={nameDraft}
        maxlength="40"
        spellcheck="false"
        onblur={commitName}
        onkeydown={(e) => {
          if (e.key === 'Enter') e.currentTarget.blur();
          if (e.key === 'Escape') {
            nameDraft = p.name;
            e.currentTarget.blur();
          }
        }}
      />
    </label>
    <dl>
      <div><dt class="label">Sex</dt><dd>{p.sex || '—'}</dd></div>
      <div><dt class="label">Age</dt><dd>{Math.floor(p.age)}</dd></div>
      <div><dt class="label">Player ID</dt><dd class="mono id">{p.id || '—'}</dd></div>
    </dl>
    {#if app.view?.multiplayer}
      <p class="note">
        In a multiplayer world the host's save keeps every player's character. Edit the host's save with the game closed on the
        host's computer.
      </p>
    {/if}
  </section>

  <section class="card needs rise" style:--i={2}>
    <div class="ch">
      <h2 class="display">Needs</h2>
      <button class="btn sm" disabled={allFull} onclick={fillAll}>Fill all</button>
    </div>
    {#each p.stats as s (s.key)}
      {@const shown = drag[s.key] ?? Math.round(s.value * 100)}
      <div class="need">
        <span class="nl">{s.label}</span>
        <Slider
          label={s.label}
          value={shown}
          min={0}
          max={100}
          oninput={(v) => (drag[s.key] = v)}
          onchange={(v) => setStat(s.key, v)}
        />
        <span class="nv mono">{shown}%</span>
      </div>
    {/each}
  </section>
</div>

<style>
  .grid {
    flex: 1;
    display: grid;
    grid-template-columns: minmax(0, 1.1fr) minmax(0, 1fr);
    grid-template-rows: auto auto;
    gap: 16px;
    padding: 20px var(--pad) 24px;
    align-content: start;
  }
  .coins {
    grid-row: span 2;
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 8px 0;
  }
  .big {
    font-size: var(--t-xl);
    color: var(--accent);
  }
  .row {
    display: flex;
    gap: 12px;
    align-items: center;
    flex-wrap: wrap;
  }
  .quick {
    display: flex;
    gap: 6px;
  }
  .note {
    color: var(--ink-2);
    margin: 4px 0 0;
    max-width: 52ch;
  }
  .card {
    background: var(--surface);
    padding: 18px 20px 20px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .ch {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  h2 {
    margin: 0;
    font-size: var(--t-m);
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  dl {
    margin: 0;
    display: grid;
    grid-template-columns: repeat(3, auto);
    justify-content: start;
    gap: 8px 32px;
  }
  dl div {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }
  dd {
    margin: 0;
  }
  .id {
    color: var(--ink-2);
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .need {
    display: grid;
    grid-template-columns: 90px 1fr 56px;
    gap: 14px;
    align-items: center;
  }
  .nl {
    font-weight: 500;
  }
  .nv {
    text-align: right;
    color: var(--ink);
  }
</style>
