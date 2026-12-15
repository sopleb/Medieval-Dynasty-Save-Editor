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
    hint="Adding an item stacks it onto an existing stack of the same kind. Condition is durability for tools and clothes."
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
