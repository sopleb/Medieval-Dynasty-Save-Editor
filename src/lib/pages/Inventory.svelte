<script lang="ts">
  import { app } from '$lib/state.svelte';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import PlayerTabs from '$lib/components/PlayerTabs.svelte';
  import ItemList from '$lib/components/ItemList.svelte';

  const p = $derived(app.current!);
</script>

<PageHeader>
  {#snippet aside()}<PlayerTabs />{/snippet}
</PageHeader>

<div class="wrap">
  <ItemList
    items={p.inventory}
    list={{ kind: 'player', index: p.index }}
    title={`${p.name || 'Player'}'s pack`}
    repair
    hint="Type an item id or its English name; added items are yours and new. Condition is shown against a new one's from the game's item table. For food and arrows it is a fixed value, not wear."
  />
</div>

<style>
  .wrap {
    flex: 1;
    min-height: 0;
    display: flex;
    padding: 20px var(--pad) 24px;
  }
</style>
