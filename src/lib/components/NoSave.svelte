<script lang="ts">
  import { app } from '$lib/state.svelte';
  import PageHeader from './PageHeader.svelte';
</script>

<PageHeader />
<div class="ns rise">
  <div class="big num" aria-hidden="true">00</div>
  <div class="txt">
    <h2 class="display">No world open</h2>
    <p>Pick a save on the Saves page. Nothing is written to it until you press Save.</p>
    <button class="btn primary" onclick={() => app.go('saves')}>Go to saves</button>
  </div>
</div>

<style>
  .ns {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 48px;
    padding: 0 var(--pad);
  }
  .big {
    font-size: var(--t-xl);
    color: var(--surface-3);
  }
  h2 {
    margin: 0 0 8px;
    font-size: var(--t-m);
  }
  p {
    margin: 0 0 20px;
    color: var(--ink-2);
    max-width: 44ch;
  }
</style>
