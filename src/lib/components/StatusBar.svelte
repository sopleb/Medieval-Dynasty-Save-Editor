<script lang="ts">
  import { app } from '$lib/state.svelte';
  const v = $derived(app.view);
</script>

<footer class="st">
  <span>
    {#if v}
      {v.file} · game {v.gameVersion || '?'} · {v.multiplayer ? 'multiplayer' : 'single player'} · {v.players.length} player{v.players.length === 1
        ? ''
        : 's'} · {v.village.villagers} villagers
    {:else}
      {app.saves.length} world save{app.saves.length === 1 ? '' : 's'} found
    {/if}
  </span>
  <span class="r">
    {#if app.busy}<span class="busy">working…</span>{/if}
    {#if v}
      <span class:live={app.pending > 0}>{app.pending} unsaved change{app.pending === 1 ? '' : 's'}</span>
    {:else}
      no save open
    {/if}
  </span>
</footer>

<style>
  .st {
    height: var(--statusbar-h);
    flex: none;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 0 16px;
    background: var(--ground);
    border-top: 1px solid var(--line);
    font-family: var(--f-mono);
    font-size: var(--t-data);
    color: var(--ink-2);
    white-space: nowrap;
    overflow: hidden;
  }
  span:first-child {
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .r {
    display: flex;
    gap: 16px;
  }
  .live {
    color: var(--accent);
  }
  .busy {
    color: var(--ink-3);
  }
</style>
