<script lang="ts">
  import { app } from '$lib/state.svelte';
</script>

{#if app.view && app.view.players.length > 1}
  <div class="tabs" role="tablist" aria-label="Player">
    {#each app.view.players as p (p.index)}
      <button role="tab" class="chip" class:on={app.player === p.index} aria-selected={app.player === p.index} onclick={() => (app.player = p.index)}>
        {p.name || `Player ${p.index + 1}`}
      </button>
    {/each}
  </div>
{/if}

<style>
  .tabs {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
  }
  .chip {
    height: 30px;
    font-family: var(--f-display);
    font-weight: 800;
    font-size: var(--t-m);
    text-transform: uppercase;
    letter-spacing: 0.02em;
    padding: 0 12px;
  }
</style>
