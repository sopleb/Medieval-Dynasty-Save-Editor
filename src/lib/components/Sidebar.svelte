<script lang="ts">
  import { app, GROUPS, PAGES, type PageId } from '$lib/state.svelte';
  import Wordmark from './Wordmark.svelte';
  import Num from './Num.svelte';
  import { fmt } from '$lib/util';

  const v = $derived(app.view);
  const p = $derived(app.current);
  const freePoints = $derived(p ? p.skills.reduce((a, s) => a + s.points, 0) : 0);

  function counter(id: PageId): string {
    if (id === 'saves') return app.saves.length ? String(app.saves.length) : '';
    if (!v) return '';
    switch (id) {
      case 'character':
        return p ? `${Math.round(p.age)} y` : '';
      case 'skills':
        return `${freePoints} pts`;
      case 'inventory':
        return p ? String(p.inventory.length) : '';
      case 'village':
        return v.village.reputation === null ? '' : fmt(v.village.reputation);
      case 'storage':
        return String((v.village.resourceStorage?.length ?? 0) + (v.village.foodStorage?.length ?? 0));
      case 'rules':
        return String(v.village.settings.length);
      case 'values':
        return '';
      case 'save':
        return app.pending ? `${app.pending}` : '';
    }
  }
  const live = (id: PageId) => (id === 'save' && app.pending > 0) || (id === 'skills' && freePoints > 0);
</script>

<nav class="sb" aria-label="Pages">
  <div class="brand"><Wordmark /></div>

  <div class="nav">
    {#each GROUPS as g}
      <div class="grp">
        <div class="gl">{g}</div>
        {#each PAGES.filter((x) => x.group === g) as pg}
          <button class="it" class:on={app.page === pg.id} aria-current={app.page === pg.id ? 'page' : undefined} onclick={() => app.go(pg.id)}>
            <span class="ix">{pg.n}</span>
            <span class="tt">{pg.title}</span>
            <span class="ct" class:live={live(pg.id)}>{counter(pg.id)}</span>
          </button>
        {/each}
      </div>
    {/each}
  </div>

  <div class="foot">
    <div class="fp-head">
      <span class="gl">Coins</span>
      {#if p}<span class="fp-of">{p.name}</span>{/if}
    </div>
    <div class="fp num">
      {#if p}<Num value={p.coins} />{:else}<span class="dim">0</span>{/if}
    </div>
    <div class="rule"></div>
    <button
      class="savebtn"
      class:live={app.pending > 0 && !v?.diskChanged}
      disabled={!v || app.pending === 0 || v.diskChanged}
      onclick={() => (app.page === 'save' ? app.save() : app.go('save'))}
      title={app.status?.gameRunning && app.pending ? 'Close the game to save' : undefined}
    >
      {#if !v}No save open{:else if v.diskChanged}Reload first{:else if app.pending === 0}No changes{:else}Save {app.pending} change{app.pending === 1
          ? ''
          : 's'}{/if}
    </button>
  </div>
</nav>

<style>
  .sb {
    width: var(--sidebar-w);
    flex: none;
    background: var(--field);
    display: flex;
    flex-direction: column;
    min-height: 0;
    overflow: hidden;
  }
  .brand {
    padding: 22px 20px 16px;
  }
  .nav {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    scrollbar-color: var(--field-2) transparent;
  }
  .grp {
    padding-bottom: 4px;
  }
  .gl {
    font-family: var(--f-mono);
    font-size: var(--t-data);
    letter-spacing: 0.18em;
    text-transform: uppercase;
    color: var(--field-ink-2);
    padding: 10px 20px 4px;
  }
  .it {
    position: relative;
    display: grid;
    grid-template-columns: 26px 1fr auto;
    align-items: baseline;
    width: 100%;
    padding: 6px 16px 6px 20px;
    text-align: left;
    color: var(--ink);
    transition: background var(--dur) var(--ease);
  }
  .it:hover:not(.on) {
    background: var(--field-2);
  }
  .it:focus-visible {
    outline-offset: -2px;
  }
  .it.on {
    background: var(--ground);
  }
  .it.on::before {
    content: '';
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    width: 3px;
    background: var(--accent);
  }
  .ix {
    font-family: var(--f-mono);
    font-size: var(--t-data);
    color: var(--field-ink-2);
  }
  .it.on .ix {
    color: var(--ink-2);
  }
  .tt {
    font-family: var(--f-display);
    font-weight: 800;
    font-size: var(--t-m);
    text-transform: uppercase;
    letter-spacing: 0.02em;
    line-height: 1.05;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .ct {
    font-family: var(--f-mono);
    font-size: var(--t-data);
    color: var(--field-ink-2);
    padding-left: 8px;
  }
  .it.on .ct {
    color: var(--ink-2);
  }
  .ct.live {
    color: var(--ink);
    font-weight: 500;
  }
  .it.on .ct.live {
    color: var(--accent);
  }
  .foot {
    padding: 14px 20px 20px;
    background: var(--field-2);
  }
  .fp-head {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 8px;
  }
  .fp-head .gl {
    padding: 0;
  }
  .fp-of {
    font-family: var(--f-mono);
    font-size: var(--t-data);
    color: var(--field-ink-2);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .fp {
    font-size: var(--t-l);
    margin: 10px 0 12px;
    color: var(--ink);
  }
  .dim {
    color: var(--field-ink-2);
  }
  .rule {
    height: 2px;
    background: var(--ink);
    margin-bottom: 14px;
  }
  .savebtn {
    width: 100%;
    height: 40px;
    font-family: var(--f-display);
    font-weight: 800;
    font-size: var(--t-m);
    text-transform: uppercase;
    letter-spacing: 0.04em;
    background: var(--field);
    color: var(--field-ink-2);
    transition:
      background var(--dur) var(--ease),
      color var(--dur) var(--ease);
  }
  .savebtn.live {
    background: var(--accent);
    color: var(--accent-ink);
  }
  .savebtn.live:hover {
    background: var(--accent-hi);
  }
  .savebtn:disabled {
    cursor: default;
  }
  @media (max-height: 940px) {
    .gl {
      padding-top: 6px;
    }
    .it {
      padding-top: 4px;
      padding-bottom: 4px;
    }
    .grp {
      padding-bottom: 2px;
    }
    .brand {
      padding-bottom: 10px;
    }
  }
  @media (max-height: 780px) {
    .brand {
      padding: 14px 20px 6px;
    }
    .sb .brand :global(.word) {
      font-size: 40px;
    }
    .sb .brand :global(.sub) {
      display: none;
    }
    .gl {
      padding-top: 4px;
      padding-bottom: 2px;
    }
    .it {
      padding-top: 2px;
      padding-bottom: 2px;
    }
    .tt {
      font-size: 20px;
    }
    .foot {
      padding-top: 10px;
      padding-bottom: 14px;
    }
    .fp {
      margin: 4px 0 8px;
      font-size: 48px;
    }
    .rule {
      margin-bottom: 10px;
    }
  }
</style>
