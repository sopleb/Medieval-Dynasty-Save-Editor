<script lang="ts">
  import { app } from '$lib/state.svelte';
  import { win, inTauri } from '$lib/api/client';
  import { SOURCE_LABEL } from '$lib/util';
  import type { SaveSlot } from '$lib/api/types';
  const who = (s: SaveSlot) => s.players.join(' · ') || 'No players';

  const v = $derived(app.view);
  let menuEl: HTMLDivElement | undefined = $state();

  function onDocDown(e: PointerEvent) {
    if (app.switcherOpen && menuEl && !menuEl.contains(e.target as Node)) app.switcherOpen = false;
  }
  function onKey(e: KeyboardEvent) {
    if (e.key === 'Escape') app.switcherOpen = false;
  }
</script>

<svelte:document onpointerdown={onDocDown} onkeydown={onKey} />

<header class="tb" data-tauri-drag-region>
  <div class="app-id" data-tauri-drag-region>
    Reeve · v{app.status?.version ?? '…'}
    {#if !inTauri}<span class="dev" title="Running in a browser against the in-memory mock backend">DEV MOCK</span>{/if}
  </div>

  <div class="right">
    <div class="sw" bind:this={menuEl}>
      <button
        class="who"
        class:empty={!v}
        aria-haspopup="menu"
        aria-expanded={app.switcherOpen}
        onclick={() => (app.switcherOpen = !app.switcherOpen)}
      >
        {#if v}
          <span class="nm">{v.saveName}</span>
          <span class="meta">{v.multiplayer ? 'Multiplayer' : 'Single player'} · {v.file}</span>
        {:else}
          <span class="meta">No save open</span>
        {/if}
        <svg viewBox="0 0 10 6" class="chev" aria-hidden="true"><path d="M1 1l4 4 4-4" fill="none" stroke="currentColor" stroke-width="1.5" /></svg>
      </button>
      {#if app.switcherOpen}
        <div class="menu" role="menu" data-ui="menu">
          <div class="label mh">Switch world</div>
          {#each app.saves.filter((s) => !s.error) as s (s.path)}
            <button
              role="menuitem"
              class="mi"
              class:cur={v?.path === s.path}
              onclick={() => {
                app.switcherOpen = false;
                if (v?.path !== s.path) app.open(s.path);
              }}
            >
              <span class="mn">{s.saveName ?? s.file}</span>
              <span class="mm">{who(s)} · {s.file} · {SOURCE_LABEL[s.source]}</span>
            </button>
          {/each}
          <div class="sep"></div>
          <button role="menuitem" class="mi" onclick={() => app.go('saves')}><span class="mm">All saves…</span></button>
          {#if v}
            <button
              role="menuitem"
              class="mi"
              onclick={() => {
                app.switcherOpen = false;
                app.close();
              }}><span class="mm">Close {v.file}</span></button
            >
          {/if}
        </div>
      {/if}
    </div>

    <div class="game" class:running={app.status?.gameRunning} title={app.status?.gameRunning ? 'Saving is blocked until the game is closed' : 'Safe to save'}>
      <span class="sq" aria-hidden="true"></span>
      {app.status?.gameRunning ? 'Game running' : 'Game closed'}
    </div>

    <div class="wc">
      <button class="wb" aria-label="Minimise" onclick={() => win.minimize()}>
        <svg viewBox="0 0 10 10" aria-hidden="true"><path d="M1 5.5h8" stroke="currentColor" stroke-width="1.2" /></svg>
      </button>
      <button class="wb" aria-label="Maximise" onclick={() => win.toggleMaximize()}>
        <svg viewBox="0 0 10 10" aria-hidden="true"><rect x="1.5" y="1.5" width="7" height="7" fill="none" stroke="currentColor" stroke-width="1.2" /></svg>
      </button>
      <button class="wb close" aria-label="Close" onclick={() => win.close()}>
        <svg viewBox="0 0 10 10" aria-hidden="true"><path d="M1.5 1.5l7 7M8.5 1.5l-7 7" stroke="currentColor" stroke-width="1.2" /></svg>
      </button>
    </div>
  </div>
</header>

<style>
  .tb {
    height: var(--titlebar-h);
    display: flex;
    align-items: center;
    justify-content: space-between;
    background: var(--ground);
    border-bottom: 1px solid var(--line);
    padding-left: 16px;
    position: relative;
    z-index: 20;
  }
  .app-id {
    font-family: var(--f-mono);
    font-size: var(--t-data);
    color: var(--ink-2);
    letter-spacing: 0.04em;
    display: flex;
    align-items: center;
    gap: 12px;
    height: 100%;
    flex: 1;
  }
  .dev {
    color: var(--warn);
    letter-spacing: 0.14em;
  }
  .right {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 100%;
  }
  .sw {
    position: relative;
  }
  .who {
    height: 28px;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 10px 0 12px;
    background: var(--surface);
    transition: background var(--dur) var(--ease);
  }
  .who:hover {
    background: var(--surface-2);
  }
  .nm {
    font-family: var(--f-display);
    font-weight: 800;
    font-size: var(--t-m);
    text-transform: uppercase;
    letter-spacing: 0.02em;
    line-height: 1;
  }
  .meta {
    font-family: var(--f-mono);
    font-size: var(--t-data);
    color: var(--ink-2);
  }
  .chev {
    width: 10px;
    height: 6px;
    color: var(--ink-2);
  }
  [data-ui='menu'].menu {
    position: absolute;
    right: 0;
    top: calc(100% + 6px);
    min-width: 320px;
    background: var(--surface-2);
    box-shadow: 0 12px 32px rgb(0 0 0 / 0.55);
    padding: 6px 0;
    animation: rise 140ms var(--ease) both;
  }
  .mh {
    padding: 6px 14px 8px;
  }
  .mi {
    width: 100%;
    text-align: left;
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 8px 14px;
    border-left: 2px solid transparent;
  }
  .mi:hover {
    background: var(--surface-3);
  }
  .mi.cur {
    border-left-color: var(--accent);
  }
  .mn {
    font-weight: 500;
  }
  .mm {
    font-family: var(--f-mono);
    font-size: var(--t-data);
    color: var(--ink-2);
  }
  .sep {
    height: 1px;
    background: var(--line);
    margin: 6px 0;
  }
  .game {
    height: 28px;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 12px;
    font-family: var(--f-mono);
    font-size: var(--t-data);
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: var(--ink-2);
    border: 1px solid var(--line);
  }
  .sq {
    width: 7px;
    height: 7px;
    border: 1px solid var(--ink-3);
  }
  .game.running {
    color: var(--accent);
    border-color: var(--accent-deep);
  }
  .game.running .sq {
    background: var(--accent);
    border-color: var(--accent);
  }
  .wc {
    display: flex;
    height: 100%;
    margin-left: 6px;
  }
  .wb {
    width: 46px;
    height: 100%;
    display: grid;
    place-items: center;
    color: var(--ink-2);
    transition:
      background var(--dur) var(--ease),
      color var(--dur) var(--ease);
  }
  .wb svg {
    width: 10px;
    height: 10px;
  }
  .wb:hover {
    background: var(--surface-2);
    color: var(--ink);
  }
  .wb.close:hover {
    background: #b3261e;
    color: #fff;
  }
  .wb:focus-visible {
    outline-offset: -2px;
  }
</style>
