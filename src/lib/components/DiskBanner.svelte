<script lang="ts">
  import { app } from '$lib/state.svelte';

  let confirming = $state(false);
  const n = $derived(app.pending);

  function reload() {
    if (!confirming) {
      confirming = true;
      return;
    }
    confirming = false;
    app.reloadFromDisk();
  }
</script>

<div class="banner" role="alert">
  <p>
    <strong>Medieval Dynasty saved this world</strong> while you had {n} unsaved change{n === 1 ? '' : 's'}. Saving is blocked so the
    game's newer version isn't overwritten.
  </p>
  <div class="acts">
    {#if confirming}
      <button class="btn sm ghost" onclick={() => (confirming = false)}>Cancel</button>
    {/if}
    <button class="btn sm solid" onclick={reload}>
      {confirming ? `Discard ${n} change${n === 1 ? '' : 's'} and reload` : 'Reload from disk'}
    </button>
  </div>
</div>

<style>
  .banner {
    display: flex;
    align-items: center;
    gap: 24px;
    padding: 14px 32px;
    background: var(--accent);
    color: var(--accent-ink);
  }
  p {
    flex: 1;
    margin: 0;
  }
  strong {
    font-weight: 600;
  }
  .acts {
    display: flex;
    gap: 8px;
    flex-shrink: 0;
  }
  .solid {
    background: var(--accent-ink);
    color: var(--accent);
    border-color: var(--accent-ink);
  }
  .solid:hover {
    background: var(--ground);
  }
  .ghost {
    background: transparent;
    color: var(--accent-ink);
    border-color: var(--accent-ink);
  }
</style>
