<script lang="ts">
  import { app } from '$lib/state.svelte';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import { SOURCE_LABEL, ago, bytes, fmt, when } from '$lib/util';

  let browsing = $state(false);
  let manualPath = $state('');
  let opening = $state<string | null>(null);
  let refreshing = $state(false);

  async function open(path: string) {
    opening = path;
    await app.open(path);
    opening = null;
  }
  async function refresh() {
    refreshing = true;
    await app.refreshSaves();
    refreshing = false;
  }
  async function openManual(e: SubmitEvent) {
    e.preventDefault();
    const p = manualPath.trim();
    if (!p) return;
    if (await app.open(p)) {
      browsing = false;
      manualPath = '';
    }
  }
  const ok = $derived(app.saves.filter((s) => !s.error).length);
</script>

<PageHeader>
  {#snippet aside()}
    <div class="count">
      <span class="label">Worlds</span>
      <span class="n num">{ok}</span>
    </div>
  {/snippet}
</PageHeader>

<div class="tools">
  <span class="hint">World saves found in the game's save folders. Autosaves rotate, so edit the newest one or a manual save.</span>
  <div class="acts">
    <button class="btn sm" onclick={refresh} disabled={refreshing}>{refreshing ? 'Scanning…' : 'Rescan'}</button>
    <button class="btn sm" onclick={() => (browsing = !browsing)} aria-expanded={browsing}>Browse…</button>
  </div>
</div>

{#if browsing}
  <form class="manual rise" onsubmit={openManual}>
    <label class="label" for="mp">Path to a world save</label>
    <div class="mrow">
      <input
        id="mp"
        class="input"
        placeholder="/path/to/SaveGames/Save000.sav"
        bind:value={manualPath}
        spellcheck="false"
        autocomplete="off"
        {@attach (el) => el.focus()}
      />
      <button class="btn sm primary" type="submit" disabled={!manualPath.trim()}>Open</button>
    </div>
  </form>
{/if}

<div class="list scroll">
  {#if !app.savesLoaded}
    <div class="empty"><span class="label">Scanning save folders…</span></div>
  {:else if app.savesError}
    <div class="empty">
      <h2 class="display">Could not list saves</h2>
      <p>{app.savesError}</p>
      <button class="btn sm" onclick={refresh}>Try again</button>
    </div>
  {:else if app.saves.length === 0}
    <div class="empty">
      <h2 class="display">No worlds found</h2>
      <p>
        Reeve looks in <span class="mono">%LOCALAPPDATA%\Medieval_Dynasty\Saved\SaveGames</span> on Windows and in the Proton prefix
        (<span class="mono">compatdata/1129580</span>) of every Steam library on Linux. Use Browse… to open a file directly.
      </p>
    </div>
  {:else}
    <div class="head row" aria-hidden="true">
      <span>Year</span><span>World</span><span>Players</span><span>Reputation</span><span>Modified</span><span></span>
    </div>
    {#each app.saves as s, i (s.path)}
      {@const cur = app.view?.path === s.path}
      <button
        class="row save rise"
        style:--i={i}
        class:cur
        class:bad={!!s.error}
        disabled={!!s.error || opening !== null}
        onclick={() => (cur ? app.go('character') : open(s.path))}
        title={s.path}
      >
        <span class="yr">
          <span class="num n">{s.year ?? '?'}</span>
          <span class="mono sub">{s.day !== null ? `day ${s.day}` : ''}</span>
        </span>
        <span class="who">
          <span class="nm">{s.saveName ?? (s.error ? 'Unreadable file' : s.file)}</span>
          <span class="file mono">{s.file} · {SOURCE_LABEL[s.source]}{s.gameVersion ? ` · v${s.gameVersion}` : ''}</span>
          {#if s.error}<span class="err">{s.error}</span>{/if}
        </span>
        <span class="pl">
          <span class="v">{s.players.join(', ') || '—'}</span>
          <span class="mono sub">{s.multiplayer ? 'Multiplayer' : 'Single player'}</span>
        </span>
        <span class="v mono rep">{s.reputation === null ? '—' : fmt(s.reputation)}</span>
        <span class="mod">
          <span class="v">{ago(s.modified)}</span>
          <span class="mono sub">{when(s.modified)} · {bytes(s.size)}</span>
        </span>
        <span class="go">
          {#if opening === s.path}<span class="label">Opening…</span>
          {:else if cur}<span class="open-tag">Open</span>
          {:else if !s.error}<svg viewBox="0 0 16 10" aria-hidden="true"
              ><path d="M0 5h14M10 1l4 4-4 4" fill="none" stroke="currentColor" stroke-width="1.5" /></svg
            >{/if}
        </span>
      </button>
    {/each}
  {/if}
</div>

<style>
  .count {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 8px;
  }
  .count .n {
    font-size: var(--t-l);
  }
  .tools {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 16px;
    padding: 16px var(--pad);
  }
  .hint {
    color: var(--ink-2);
  }
  .acts {
    display: flex;
    gap: 8px;
  }
  .manual {
    margin: 0 var(--pad) 16px;
    padding: 16px;
    background: var(--surface);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .mrow {
    display: flex;
    gap: 8px;
  }
  .mrow .input {
    flex: 1;
  }
  .list {
    flex: 1;
    padding: 0 var(--pad) 24px;
  }
  .row {
    display: grid;
    grid-template-columns: 110px minmax(0, 1.4fr) minmax(0, 1fr) 110px minmax(0, 0.9fr) 56px;
    align-items: center;
    gap: 20px;
    width: 100%;
    text-align: left;
  }
  .head {
    padding: 0 20px 8px 16px;
    font-family: var(--f-mono);
    font-size: var(--t-data);
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: var(--ink-3);
    border-bottom: 1px solid var(--line);
  }
  .save {
    position: relative;
    padding: 16px 20px 16px 16px;
    background: var(--ground);
    border-bottom: 1px solid var(--line);
    transition: background var(--dur) var(--ease);
  }
  .save:hover:not(:disabled) {
    background: var(--surface);
  }
  .save:focus-visible {
    outline-offset: -2px;
  }
  .save.cur {
    background: var(--surface);
  }
  .save.cur::before {
    content: '';
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    width: 3px;
    background: var(--accent);
  }
  .save:disabled {
    cursor: default;
  }
  .yr {
    display: flex;
    align-items: baseline;
    gap: 8px;
  }
  .yr .n {
    font-size: var(--t-l);
  }
  .bad .yr .n {
    color: var(--surface-3);
  }
  .who,
  .pl,
  .mod {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }
  .nm {
    font-family: var(--f-display);
    font-weight: 800;
    font-size: var(--t-m);
    text-transform: uppercase;
    letter-spacing: 0.02em;
    line-height: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .bad .nm {
    color: var(--ink-2);
  }
  .file,
  .sub {
    color: var(--ink-2);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .err {
    color: var(--warn);
    white-space: normal;
  }
  .v {
    color: var(--ink);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .rep {
    font-size: var(--t-text);
  }
  .go {
    justify-self: end;
    color: var(--ink-2);
    display: flex;
    align-items: center;
  }
  .go svg {
    width: 16px;
    height: 10px;
  }
  .save:hover .go {
    color: var(--ink);
  }
  .open-tag {
    font-family: var(--f-mono);
    font-size: var(--t-data);
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: var(--accent);
  }
  .empty {
    padding: 48px 0;
  }
  .empty h2 {
    font-size: var(--t-m);
    margin: 0 0 8px;
  }
  .empty p {
    color: var(--ink-2);
    max-width: 64ch;
    margin: 0 0 16px;
  }
  @media (max-width: 1300px) {
    .row {
      grid-template-columns: 96px minmax(0, 1.3fr) minmax(0, 1fr) 112px minmax(0, 0.9fr) 24px;
      gap: 14px;
    }
  }
</style>
