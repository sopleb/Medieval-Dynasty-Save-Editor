<script lang="ts">
  import { untrack } from 'svelte';
  import { app, msg } from '$lib/state.svelte';
  import { api } from '$lib/api/client';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import type { Hit, Seg, TreeNode } from '$lib/api/types';

  let path = $state<Seg[]>([]);
  /** Labels for each step of `path`, for the breadcrumb. */
  let crumbs = $state<string[]>([]);
  let nodes = $state.raw<TreeNode[]>([]);
  let hits = $state.raw<Hit[] | null>(null);
  let query = $state('');
  let loading = $state(false);
  let drafts = $state<Record<string, string>>({});

  const key = (p: Seg[]) => JSON.stringify(p);

  async function load() {
    loading = true;
    try {
      nodes = await api.treeChildren(path);
    } catch (e) {
      app.toast(msg(e));
      path = [];
      crumbs = [];
      nodes = await api.treeChildren([]).catch(() => []);
    } finally {
      loading = false;
    }
  }
  async function runSearch() {
    const q = query.trim();
    if (!q) {
      hits = null;
      return;
    }
    try {
      hits = await api.treeSearch(q);
    } catch (e) {
      app.toast(msg(e));
    }
  }

  // Reload whatever is shown after any edit (from here or elsewhere).
  $effect(() => {
    void app.epoch;
    untrack(() => {
      drafts = {};
      if (hits !== null) runSearch();
      else load();
    });
  });

  function enter(n: TreeNode, trail?: string) {
    path = n.path;
    crumbs = trail !== undefined ? [...trail.split(' › ').filter(Boolean), n.label] : [...crumbs, n.label];
    hits = null;
    query = '';
    load();
  }
  function up(to: number) {
    path = path.slice(0, to === 0 ? 0 : stepsFor(to));
    crumbs = crumbs.slice(0, to);
    load();
  }
  /** Map entries take two path steps (index, then @v); count segments per crumb. */
  function stepsFor(crumbCount: number) {
    let steps = 0;
    let seen = 0;
    while (steps < path.length && seen < crumbCount) {
      steps++;
      if (path[steps] === '@v' || path[steps] === '@k') steps++;
      seen++;
    }
    return steps;
  }

  async function commit(n: TreeNode) {
    const k = key(n.path);
    const text = drafts[k];
    if (text === undefined || text === n.value || !n.editPath) {
      delete drafts[k];
      return;
    }
    const ok = await app.edit(() => api.setValue(n.editPath!, text));
    if (!ok) delete drafts[k];
  }
  function onKey(e: KeyboardEvent, n: TreeNode) {
    if (e.key === 'Enter') (e.currentTarget as HTMLInputElement).blur();
    if (e.key === 'Escape') {
      delete drafts[key(n.path)];
      (e.currentTarget as HTMLInputElement).blur();
    }
  }
  const list = $derived(hits ?? nodes.map((node) => ({ trail: '', node })));
</script>

<PageHeader>
  {#snippet aside()}
    <form
      class="search"
      onsubmit={(e) => {
        e.preventDefault();
        runSearch();
      }}
    >
      <input class="input" type="search" placeholder="Search names and values" aria-label="Search the save" bind:value={query} spellcheck="false" />
      <button class="btn sm" type="submit">Search</button>
      {#if hits !== null}<button class="btn sm" type="button" onclick={() => ((hits = null), (query = ''), load())}>Clear</button>{/if}
    </form>
  {/snippet}
</PageHeader>

<div class="bar">
  {#if hits !== null}
    <span class="mono">{hits.length}{hits.length >= 300 ? '+' : ''} match{hits.length === 1 ? '' : 'es'} for “{query}”</span>
  {:else}
    <nav class="crumbs mono" aria-label="Location in the save">
      <button onclick={() => up(0)} class:here={crumbs.length === 0}>Save</button>
      {#each crumbs as c, i}
        <span class="sl">›</span>
        <button onclick={() => up(i + 1)} class:here={i === crumbs.length - 1}>{c}</button>
      {/each}
    </nav>
  {/if}
  <span class="warnline">Every value in the file, unfiltered. Edits go through undo and backups like the rest.</span>
</div>

<div class="tbl scroll">
  <table>
    <thead><tr><th>Name</th><th>Type</th><th>Value</th></tr></thead>
    <tbody>
      {#each list as h (key(h.node.path))}
        {@const n = h.node}
        <tr>
          <td><div class="nm">
            {#if n.children !== null}
              <button class="open" onclick={() => enter(n, hits !== null ? h.trail : undefined)}>
                <span>{n.label}</span><span class="mono kids">{n.children}</span>
              </button>
            {:else}
              <span title={n.fullName || undefined}>{n.label}</span>
            {/if}
            {#if h.trail}<span class="mono trail">{h.trail}</span>{/if}
          </div></td>
          <td class="mono ty">{n.kind}{n.detail ? ` · ${n.detail}` : ''}</td>
          <td class="val">
            {#if n.editPath && n.value !== null}
              {#if n.kind === 'Bool'}
                <input
                  type="checkbox"
                  class="check"
                  checked={n.value === 'true'}
                  aria-label={n.label}
                  onchange={(e) => app.edit(() => api.setValue(n.editPath!, e.currentTarget.checked ? 'true' : 'false'))}
                />
              {:else}
                <input
                  class="input mono"
                  aria-label={n.label}
                  value={drafts[key(n.path)] ?? n.value}
                  oninput={(e) => (drafts[key(n.path)] = e.currentTarget.value)}
                  onblur={() => commit(n)}
                  onkeydown={(e) => onKey(e, n)}
                  spellcheck="false"
                />
              {/if}
            {:else if n.value !== null}
              <span class="mono ro">{n.value}</span>
            {/if}
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
  {#if !loading && list.length === 0}<p class="empty">{hits !== null ? 'No matches.' : 'Empty.'}</p>{/if}
</div>

<style>
  .search {
    display: flex;
    gap: 6px;
  }
  .search .input {
    width: 300px;
    height: 30px;
    font-size: var(--t-data);
  }
  .bar {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 16px;
    padding: 14px var(--pad);
  }
  .crumbs {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    align-items: center;
  }
  .crumbs button {
    color: var(--ink-2);
  }
  .crumbs button:hover {
    color: var(--ink);
  }
  .crumbs .here {
    color: var(--accent);
  }
  .sl {
    color: var(--ink-4);
  }
  .warnline {
    color: var(--ink-3);
    font-size: var(--t-data);
  }
  .tbl {
    flex: 1;
    padding: 0 var(--pad) 24px;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    table-layout: fixed;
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
    position: sticky;
    top: 0;
    background: var(--ground);
    z-index: 1;
  }
  th:nth-child(1) {
    width: 36%;
  }
  th:nth-child(2) {
    width: 22%;
  }
  td {
    padding: 5px 10px 5px 0;
    border-bottom: 1px solid var(--line);
    vertical-align: middle;
    overflow: hidden;
  }
  .nm {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .open {
    display: inline-flex;
    gap: 10px;
    align-items: baseline;
    color: var(--ink);
    text-align: left;
  }
  .open:hover span:first-child {
    color: var(--accent);
    text-decoration: underline;
  }
  .kids {
    color: var(--ink-3);
  }
  .trail {
    color: var(--ink-3);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .ty {
    color: var(--ink-2);
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .val .input {
    width: 100%;
    height: 30px;
    font-size: var(--t-data);
  }
  .ro {
    color: var(--ink-2);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    display: block;
  }
  .empty {
    color: var(--ink-2);
  }
</style>
