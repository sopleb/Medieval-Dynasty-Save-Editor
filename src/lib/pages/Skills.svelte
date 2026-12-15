<script lang="ts">
  import { app } from '$lib/state.svelte';
  import { api } from '$lib/api/client';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import PlayerTabs from '$lib/components/PlayerTabs.svelte';
  import Num from '$lib/components/Num.svelte';
  import NumField from '$lib/components/NumField.svelte';
  import type { Skill } from '$lib/api/types';

  const MAX = 10;
  const p = $derived(app.current!);
  const ix = $derived(p.index);
  const free = $derived(p.skills.reduce((a, s) => a + s.points, 0));

  const setLevel = (s: Skill, l: number) => app.edit(() => api.setSkill(ix, s.code, 'level', l));
  async function maxAll() {
    for (const s of p.skills) if (s.level < MAX) if (!(await setLevel(s, MAX))) return;
  }
</script>

<PageHeader>
  {#snippet aside()}
    <PlayerTabs />
    <div class="fig" class:live={free > 0}>
      <span class="label">Unspent points</span>
      <span class="n num"><Num value={free} /></span>
    </div>
  {/snippet}
</PageHeader>

<div class="tools">
  <span class="hint">Levels run 1 to {MAX}. Points are a skill's unspent talent points; talent ranks are what's already bought.</span>
  <button class="btn sm" disabled={p.skills.every((s) => s.level >= MAX)} onclick={maxAll}>All to level {MAX}</button>
</div>

<div class="list scroll">
  {#each p.skills as s, i (s.code)}
    <section class="sk rise" style:--i={i}>
      <div class="name">
        <span class="mono code">{s.code}</span>
        <h2 class="display">{s.name}</h2>
      </div>
      <div class="lv">
        <span class="label">Level</span>
        <div class="pips" role="radiogroup" aria-label="{s.name} level">
          {#each Array(MAX) as _, k}
            <button
              class="pip"
              class:on={k < s.level}
              role="radio"
              aria-checked={k + 1 === s.level}
              aria-label="Level {k + 1}"
              onclick={() => setLevel(s, k + 1)}
            ></button>
          {/each}
          <span class="lnum num">{s.level}</span>
        </div>
      </div>
      <label class="f">
        <span class="label">XP</span>
        <NumField label="{s.name} XP" value={s.xp} min={0} max={10_000_000} decimals={1} width="120px" oncommit={(v) => app.edit(() => api.setSkill(ix, s.code, 'xp', v))} />
      </label>
      <label class="f">
        <span class="label">Points</span>
        <NumField label="{s.name} unspent points" value={s.points} min={0} max={999} width="80px" oncommit={(v) => app.edit(() => api.setSkill(ix, s.code, 'points', v))} />
      </label>
      <div class="tal">
        <span class="label">Talent ranks</span>
        <div class="cells">
          {#each s.talents as t, k}
            <NumField label="{s.name} talent {k + 1}" value={t} min={0} max={10} width="34px" oncommit={(v) => app.edit(() => api.setTalent(ix, s.code, k, v))} />
          {/each}
        </div>
      </div>
    </section>
  {/each}
</div>

<style>
  .fig {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 8px;
  }
  .fig .n {
    font-size: var(--t-l);
  }
  .fig.live .n {
    color: var(--accent);
  }
  .tools {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 16px;
    padding: 16px var(--pad);
  }
  .hint {
    color: var(--ink-2);
  }
  .list {
    flex: 1;
    padding: 0 var(--pad) 24px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .sk {
    background: var(--surface);
    padding: 14px 20px;
    display: grid;
    grid-template-columns: 160px auto auto auto minmax(0, 1fr);
    column-gap: 24px;
    gap: 28px;
    align-items: center;
  }
  .name {
    display: flex;
    align-items: baseline;
    gap: 10px;
  }
  .code {
    color: var(--ink-3);
  }
  h2 {
    margin: 0;
    font-size: var(--t-m);
  }
  .lv,
  .f,
  .tal {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .pips {
    display: flex;
    align-items: center;
    gap: 3px;
    height: 38px;
  }
  .pip {
    width: 14px;
    height: 24px;
    background: var(--surface-3);
    transition: background var(--dur) var(--ease);
  }
  .pip.on {
    background: var(--accent);
  }
  .pip:hover {
    background: var(--accent-hi);
  }
  .pip:focus-visible {
    outline-offset: 1px;
  }
  .lnum {
    font-size: 38px;
    margin-left: 12px;
    min-width: 2ch;
  }
  .cells {
    display: flex;
    gap: 3px;
  }
  .cells :global(.input) {
    padding: 0 2px;
    text-align: center;
  }
  @media (max-width: 1300px) {
    .sk {
      grid-template-columns: 150px auto auto auto;
      row-gap: 12px;
    }
    .tal {
      grid-column: 1 / -1;
    }
  }
</style>
