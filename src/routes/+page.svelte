<script lang="ts">
  import { onMount } from 'svelte';
  import { app } from '$lib/state.svelte';
  import TitleBar from '$lib/components/TitleBar.svelte';
  import Sidebar from '$lib/components/Sidebar.svelte';
  import StatusBar from '$lib/components/StatusBar.svelte';
  import Toasts from '$lib/components/Toasts.svelte';
  import DiskBanner from '$lib/components/DiskBanner.svelte';
  import NoSave from '$lib/components/NoSave.svelte';
  import Saves from '$lib/pages/Saves.svelte';
  import Character from '$lib/pages/Character.svelte';
  import Skills from '$lib/pages/Skills.svelte';
  import Inventory from '$lib/pages/Inventory.svelte';
  import Village from '$lib/pages/Village.svelte';
  import Storage from '$lib/pages/Storage.svelte';
  import People from '$lib/pages/People.svelte';
  import Rules from '$lib/pages/Rules.svelte';
  import Values from '$lib/pages/Values.svelte';
  import SaveBackups from '$lib/pages/SaveBackups.svelte';

  const PAGE = {
    character: Character,
    skills: Skills,
    inventory: Inventory,
    village: Village,
    people: People,
    storage: Storage,
    rules: Rules,
    values: Values,
    save: SaveBackups
  };

  onMount(() => {
    app.boot();
    const t = setInterval(() => app.pollStatus(), 3000);
    return () => clearInterval(t);
  });

  function onKey(e: KeyboardEvent) {
    if (!(e.ctrlKey || e.metaKey)) return;
    const k = e.key.toLowerCase();
    const inText = (e.target as HTMLElement)?.matches?.('input, textarea');
    if (k === 's') {
      e.preventDefault();
      (document.activeElement as HTMLElement | null)?.blur?.();
      setTimeout(() => app.save(), 0);
    } else if ((k === 'z' && e.shiftKey) || k === 'y') {
      if (inText) return;
      e.preventDefault();
      app.redo();
    } else if (k === 'z') {
      if (inText) return;
      e.preventDefault();
      app.undo();
    }
  }
</script>

<svelte:window onkeydown={onKey} />
<svelte:document oncontextmenu={(e) => e.preventDefault()} />

<div class="app">
  <TitleBar />
  <div class="body">
    <Sidebar />
    <main class="main">
      {#if app.view?.diskChanged}
        <DiskBanner />
      {/if}
      {#key app.page + (app.view ? ':' + app.view.path : '')}
        <div class="page">
          {#if app.page === 'saves'}
            <Saves />
          {:else if !app.view}
            <NoSave />
          {:else}
            {@const P = PAGE[app.page]}
            <P />
          {/if}
        </div>
      {/key}
    </main>
  </div>
  <StatusBar />
  <Toasts />
</div>

<style>
  .app {
    height: 100dvh;
    display: flex;
    flex-direction: column;
    min-width: 1100px;
    min-height: 720px;
  }
  .body {
    flex: 1;
    display: flex;
    min-height: 0;
  }
  .main {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    background: var(--ground);
  }
  .page {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    animation: rise 220ms var(--ease) both;
  }
</style>
