<script lang="ts">
  import { onMount } from 'svelte';
  import { app } from '$lib/state.svelte';
  import { api } from '$lib/api/client';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import Num from '$lib/components/Num.svelte';
  import { ago, bytes, when } from '$lib/util';
  import type { BackupEntry } from '$lib/api/types';

  const v = $derived(app.view!);
  const running = $derived(!!app.status?.gameRunning);
  let confirmRestore = $state<string | null>(null);

  onMount(() => {
    app.loadBackups();
  });

  async function restore(b: BackupEntry) {
    if (confirmRestore !== b.path) {
      confirmRestore = b.path;
      return;
    }
    confirmRestore = null;
    if (await app.edit(() => api.restoreBackup(b.path))) app.toast(`Loaded ${b.label} as pending changes. Save to write it.`, 'ok');
  }
  const tail = (p: string, n = 46) => (p.length > n ? '…' + p.slice(-n) : p);
  const reveal = (path: string) => api.revealPath(path).catch((e) => app.toast(String(e)));
</script>

<PageHeader>
  {#snippet aside()}
    <div class="fig" class:live={app.pending > 0}>
      <span class="label">Pending</span>
      <span class="n num"><Num value={app.pending} /></span>
    </div>
  {/snippet}
</PageHeader>

<div class="cols">
  <section class="col changes">
    <div class="ch">
      <h2 class="display">Pending changes</h2>
      <div class="ur">
        <button class="btn sm" disabled={!v.canUndo} onclick={() => app.undo()} title="Ctrl+Z">Undo</button>
        <button class="btn sm" disabled={!v.canRedo} onclick={() => app.redo()} title="Ctrl+Shift+Z">Redo</button>
      </div>
    </div>
    <div class="scroll list">
      {#if v.changes.length === 0}
        <p class="empty">Nothing to write. The file on disk matches what you see.</p>
      {:else}
        <ol>
          {#each v.changes as c, i}
            <li><span class="mono ix">{String(i + 1).padStart(2, '0')}</span><span>{c}</span></li>
          {/each}
        </ol>
      {/if}

    </div>
    <div class="act">
      {#if v.diskChanged}
        <p class="reason">Medieval Dynasty saved this world after you opened it. Reload from disk (banner above) before saving again.</p>
      {:else if running && app.pending}
        <p class="info">
          Medieval Dynasty is running. After saving, load this save from the game's menu to see the changes. If the game saves over
          it first, Reeve notices and asks you to reload.
        </p>
      {/if}
      <div class="btns">
        <button class="btn primary big" disabled={!app.pending || v.diskChanged} onclick={() => app.save()}>
          Save to game{app.pending ? ` · ${app.pending}` : ''}
        </button>
        <button class="btn" disabled={!app.pending} onclick={() => app.discard()}>Discard</button>
      </div>
      <p class="mono note">A backup of the current file is written before every save (Ctrl+S).</p>
      <label class="opt">
        <input type="checkbox" class="check" checked={app.closeAfterSave} onchange={(e) => app.setCloseAfterSave(e.currentTarget.checked)} />
        <span>Close the world after saving, so only the game writes it until you reopen it</span>
      </label>
    </div>
  </section>

  <section class="col">
    <div class="ch">
      <h2 class="display">Backups</h2>
      <button class="btn sm" onclick={() => app.loadBackups()}>Refresh</button>
    </div>
    <div class="scroll list">
      {#if app.backups.length === 0}
        <p class="empty">No backups for {v.file} yet. Reeve writes one before its first save.</p>
      {:else}
        <table>
          <thead>
            <tr><th>Backup</th><th>Players</th><th class="r rp">Reputation</th><th>Modified</th><th class="r">Size</th><th></th></tr>
          </thead>
          <tbody>
            {#each app.backups as b (b.path)}
              <tr>
                <td class="mono lab" title={b.path}>{b.label}</td>
                <td class="pl">{b.players.join(', ') || '—'}</td>
                <td class="mono r rp">{b.reputation ?? '—'}</td>
                <td><span>{ago(b.modified)}</span></td>
                <td class="mono r">{bytes(b.size)}</td>
                <td class="r">
                  <button class="btn sm" class:confirm={confirmRestore === b.path} onclick={() => restore(b)} onblur={() => confirmRestore === b.path && (confirmRestore = null)}>
                    {confirmRestore === b.path ? 'Confirm' : 'Restore'}
                  </button>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
    </div>
    <div class="paths">
      <div class="p">
        <span class="label">Save file</span>
        <span class="mono pv" title={v.path}>{tail(v.path)}</span>
        <button class="btn sm" onclick={() => reveal(v.path)}>Show in folder</button>
      </div>
      {#if app.status}
        <div class="p">
          <span class="label">Reeve backups</span>
          <span class="mono pv" title={app.status.backupDir}>{tail(app.status.backupDir)}</span>
          <button class="btn sm" onclick={() => reveal(app.status!.backupDir)}>Show in folder</button>
        </div>
      {/if}
      <p class="mono note">Last saved {when(v.savedAt)} · revision {v.revision}</p>
    </div>
  </section>
</div>

<style>
  .fig {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 8px;
  }
  .fig .n {
    font-size: var(--t-l);
  }
  .fig.live .n {
    color: var(--accent);
  }
  .cols {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: minmax(0, 0.9fr) minmax(0, 1.3fr);
    gap: 16px;
    padding: 20px var(--pad);
  }
  .col {
    background: var(--surface);
    display: flex;
    flex-direction: column;
    min-height: 0;
  }
  .ch {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 18px 20px 14px;
  }
  h2 {
    margin: 0;
    font-size: var(--t-m);
  }
  .ur {
    display: flex;
    gap: 6px;
  }
  .list {
    flex: 1;
    padding: 0 20px;
  }
  .empty {
    color: var(--ink-2);
    margin: 8px 0;
  }
  ol {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li {
    display: grid;
    grid-template-columns: 32px 1fr;
    gap: 8px;
    padding: 9px 0;
    border-bottom: 1px solid var(--line);
  }
  .ix {
    color: var(--ink-3);
    padding-top: 2px;
  }
    .act {
    padding: 18px 20px 20px;
    background: var(--surface-2);
  }
  .info {
    margin: 0 0 12px;
    color: var(--ink-2);
  }
  .reason {
    margin: 0 0 12px;
    color: var(--warn);
  }
  .btns {
    display: flex;
    gap: 8px;
  }
  .btn.big {
    flex: 1;
    height: 46px;
  }
  .btns .btn:not(.big) {
    height: 46px;
  }
  .note {
    color: var(--ink-2);
    margin: 10px 0 0;
  }
  table {
    width: 100%;
    border-collapse: collapse;
  }
  th {
    text-align: left;
    font-family: var(--f-mono);
    font-size: var(--t-data);
    font-weight: 500;
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: var(--ink-3);
    padding: 0 10px 8px 0;
    border-bottom: 1px solid var(--line);
  }
  td {
    padding: 10px 10px 10px 0;
    border-bottom: 1px solid var(--line);
    vertical-align: middle;
  }
  .r {
    text-align: right;
    padding-right: 0;
  }
  .r.rp {
    padding-right: 24px;
  }
  .pl {
    max-width: 200px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .lab {
    max-width: 220px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .btn.confirm {
    border-color: var(--accent);
    color: var(--accent);
  }
  .paths {
    padding: 16px 20px 20px;
    background: var(--surface-2);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .p {
    display: grid;
    grid-template-columns: 170px minmax(0, 1fr) auto;
    gap: 12px;
    align-items: center;
  }
  .pv {
    color: var(--ink);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .opt {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-top: 14px;
    color: var(--ink);
    cursor: pointer;
  }
</style>
