<script lang="ts">
  import { app } from '$lib/state.svelte';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import ItemList from '$lib/components/ItemList.svelte';

  const v = $derived(app.view!.village);
  let tab = $state<'resources' | 'food'>('resources');
</script>

<PageHeader>
  {#snippet aside()}
    <div class="tabs" role="tablist" aria-label="Storage">
      <button role="tab" class="chip" class:on={tab === 'resources'} aria-selected={tab === 'resources'} onclick={() => (tab = 'resources')}>Resources</button>
      <button role="tab" class="chip" class:on={tab === 'food'} aria-selected={tab === 'food'} onclick={() => (tab = 'food')}>Food</button>
    </div>
  {/snippet}
</PageHeader>

<div class="wrap">
  {#if tab === 'resources'}
    {#if v.resourceStorage}
      <ItemList items={v.resourceStorage} list={{ kind: 'resources' }} title="Resource storage" hint="What villagers draw on for work: wood, stone, tools and goods." />
    {:else}
      <p class="none">This save has no resource storage yet.</p>
    {/if}
  {:else if v.foodStorage}
    <ItemList items={v.foodStorage} list={{ kind: 'food' }} title="Food storage" hint="Food and drink villagers eat from." />
  {:else}
    <p class="none">This save has no food storage yet.</p>
  {/if}
</div>

<style>
  .tabs {
    display: flex;
    gap: 6px;
  }
  .chip {
    height: 30px;
    font-family: var(--f-display);
    font-weight: 800;
    font-size: var(--t-m);
    text-transform: uppercase;
    padding: 0 12px;
  }
  .wrap {
    flex: 1;
    min-height: 0;
    display: flex;
    padding: 20px var(--pad) 24px;
  }
  .none {
    color: var(--ink-2);
  }
</style>
