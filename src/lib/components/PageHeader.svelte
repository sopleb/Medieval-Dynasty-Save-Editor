<script lang="ts">
  import type { Snippet } from 'svelte';
  import { PAGES, app } from '$lib/state.svelte';

  let { title, tag, aside }: { title?: string; tag?: Snippet; aside?: Snippet } = $props();
  const p = $derived(PAGES.find((x) => x.id === app.page)!);
</script>

<header class="ph">
  <div class="l">
    <div class="path">{p.n} <span class="sl">/</span> {p.group}</div>
    <div class="trow">
      <h1 class="title">{title ?? p.title}</h1>
      {#if tag}<div class="tag">{@render tag()}</div>{/if}
    </div>
  </div>
  {#if aside}<div class="aside">{@render aside()}</div>{/if}
</header>
<div class="rule" aria-hidden="true"></div>

<style>
  .ph {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 24px;
    padding: 26px var(--pad) 18px;
    min-height: 132px;
    flex: none;
  }
  .l {
    min-width: 0;
  }
  .path {
    font-family: var(--f-mono);
    font-size: var(--t-data);
    letter-spacing: 0.18em;
    text-transform: uppercase;
    color: var(--ink-3);
    margin-bottom: 10px;
  }
  .sl {
    color: var(--ink-4);
  }
  .trow {
    display: flex;
    align-items: flex-end;
    gap: 16px;
    min-width: 0;
  }
  .title {
    margin: 0;
    font-family: var(--f-display);
    font-weight: 900;
    font-size: var(--t-l);
    line-height: 0.82;
    letter-spacing: -0.015em;
    text-transform: uppercase;
    white-space: nowrap;
  }
  .tag {
    padding-bottom: 4px;
  }
  .aside {
    display: flex;
    align-items: flex-end;
    gap: 16px;
    flex: none;
  }
  @media (max-height: 800px) {
    .ph {
      min-height: 112px;
      padding-top: 18px;
      padding-bottom: 14px;
    }
    .path {
      margin-bottom: 6px;
    }
  }
  .rule {
    height: 2px;
    background: var(--accent);
    flex: none;
  }
</style>
