<script lang="ts">
  import { app } from '$lib/state.svelte';
  import { api } from '$lib/api/client';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import Num from '$lib/components/Num.svelte';
  import NumField from '$lib/components/NumField.svelte';
  import { fmt } from '$lib/util';

  const TECH = ['Building', 'Production', 'Farming', 'Survival'];
  const v = $derived(app.view!.village);
</script>

<PageHeader title={app.view!.saveName} />

<div class="grid scroll">
  <section class="rep rise" style:--i={0}>
    <span class="label">Dynasty reputation</span>
    {#if v.reputation !== null}
      <div class="big num"><Num value={v.reputation} /></div>
      <div class="row">
        <NumField label="Dynasty reputation" value={v.reputation} min={0} max={2_000_000_000} width="180px" big oncommit={(x) => app.edit(() => api.setReputation(x))} />
        <button class="btn sm" onclick={() => app.edit(() => api.setReputation(v.reputation! + 1000))}>+1,000</button>
      </div>
      <p class="note">Shared by the whole dynasty, in single player and multiplayer alike.</p>
    {:else}
      <p class="note">This save has no dynasty reputation field.</p>
    {/if}
    <dl class="counts">
      <div><dt class="label">Villagers</dt><dd class="num">{v.villagers}</dd></div>
      <div><dt class="label">Buildings</dt><dd class="num">{v.buildings}</dd></div>
      <div><dt class="label">Animals</dt><dd class="num">{v.animals}</dd></div>
    </dl>
  </section>

  <section class="card rise" style:--i={1}>
    <h2 class="display">Technology points</h2>
    {#if v.technology}
      <div class="tech">
        {#each v.technology as t, i}
          <label class="tf">
            <span class="label">{TECH[i] ?? `Type ${i + 1}`}</span>
            <NumField label="{TECH[i] ?? 'Technology'} points" value={t} min={0} max={1_000_000_000} width="100%" oncommit={(x) => app.edit(() => api.setTechnology(i, x))} />
            <span class="mono sub">{fmt(t)}</span>
          </label>
        {/each}
      </div>
      <p class="note">The four totals behind the Technology menu, in the order the save stores them.</p>
    {:else}
      <p class="note">Technology points aren't in the expected format in this save.</p>
    {/if}
  </section>

  <section class="card rise" style:--i={2}>
    <h2 class="display">Calendar</h2>
    {#if v.time}
      {@const t = v.time}
      <div class="time">
        <label class="tf"><span class="label">Year</span><NumField label="Year" value={t.year} min={1} max={999} width="100%" oncommit={(x) => app.edit(() => api.setTime('year', x))} /></label>
        <label class="tf"><span class="label">Day</span><NumField label="Day" value={t.day} min={1} max={999} width="100%" oncommit={(x) => app.edit(() => api.setTime('day', x))} /></label>
        <label class="tf"><span class="label">Hour</span><NumField label="Hour" value={t.hour} min={0} max={23} width="100%" oncommit={(x) => app.edit(() => api.setTime('hour', x))} /></label>
        <label class="tf"><span class="label">Minute</span><NumField label="Minute" value={t.minute} min={0} max={59} width="100%" oncommit={(x) => app.edit(() => api.setTime('minute', x))} /></label>
      </div>
      <p class="note">The in-game clock when this save was written.</p>
    {:else}
      <p class="note">This save has no calendar.</p>
    {/if}
  </section>
</div>

<style>
  .grid {
    flex: 1;
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    gap: 16px;
    padding: 20px var(--pad) 24px;
    align-content: start;
  }
  .rep {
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
  }
  .note {
    color: var(--ink-2);
    margin: 0;
    max-width: 52ch;
  }
  .counts {
    margin: 20px 0 0;
    display: flex;
    gap: 40px;
  }
  .counts div {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .counts dd {
    margin: 0;
    font-size: 48px;
  }
  .card {
    background: var(--surface);
    padding: 18px 20px 20px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  h2 {
    margin: 0;
    font-size: var(--t-m);
  }
  .tech,
  .time {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 12px;
  }
  .tf {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }
  .sub {
    color: var(--ink-3);
  }
</style>
