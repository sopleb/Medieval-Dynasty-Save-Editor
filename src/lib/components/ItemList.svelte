<script lang="ts">
  // One item list (a player's inventory or a village storage): filter, add, count, condition,
  // raw line edit and remove.
  import { app } from '$lib/state.svelte';
  import { api } from '$lib/api/client';
  import NumField from './NumField.svelte';
  import { pretty, unitOf } from '$lib/util';
  import type { CatalogItem } from '$lib/api/types';
  import type { Item, ListKey } from '$lib/api/types';

  let { items, list, title, hint, repair = false }: { items: Item[]; list: ListKey; title: string; hint?: string; repair?: boolean } = $props();

  const uid = $props.id();
  let filter = $state('');
  let addId = $state('');
  let addCount = $state(1);
  let rawAt = $state<number | null>(null);
  let rawText = $state('');
  let confirmRemove = $state<number | null>(null);

  const shown = $derived.by(() => {
    const q = filter.trim().toLowerCase();
    if (!q) return items;
    return items.filter((i) => i.id.toLowerCase().includes(q) || i.name.toLowerCase().includes(q));
  });
  const inSave = $derived(new Set(app.view?.knownItems ?? []));
  /** Items to offer: the game's whole table, plus ids only this save has. */
  const choices = $derived.by(() => {
    const out: CatalogItem[] = [...app.catalog];
    for (const id of app.view?.knownItems ?? [])
      if (!app.catalogById.has(id))
        out.push({ id, name: pretty(id), category: '', subCategory: '', weight: 0, price: 0, dlc: '', full: null, durability: false, freshness: false });
    return out;
  });
  /** What was typed, as an id: an id as is, or the id of an exact (case-insensitive) English name. */
  function resolve(text: string) {
    const t = text.trim();
    if (app.catalogById.has(t) || inSave.has(t)) return t;
    const byName = app.catalog.find((c) => c.name.toLowerCase() === t.toLowerCase());
    return byName ? byName.id : t;
  }
  const addItem = $derived(app.catalogById.get(resolve(addId)));
  const addKnown = $derived(addId.trim() === '' || !!addItem || inSave.has(resolve(addId)));
  const nameOf = (id: string) => app.catalogById.get(id)?.name || pretty(id);
  const worn = $derived(items.filter((i) => i.full !== null && i.condition !== i.full).length);
  const stolen = $derived(items.filter((i) => i.owner !== 0).length);
  /** What the game shows: coins are stored in tenths. */
  const shownCount = (i: Item) => i.count / i.unit;
  const addUnit = $derived(unitOf(addId));

  async function repairAll() {
    const n = worn;
    if (await app.edit(() => api.repairAll(list))) app.toast(`Set ${n} item${n === 1 ? '' : 's'} to a new one's condition.`, 'ok');
  }
  async function clearStolen() {
    const n = stolen;
    if (await app.edit(() => api.clearStolen(list))) app.toast(`${n} stolen item${n === 1 ? ' is' : 's are'} now yours.`, 'ok');
  }

  async function add(e: SubmitEvent) {
    e.preventDefault();
    const id = resolve(addId);
    if (!id) return;
    const raw = Math.max(1, Math.round(addCount * unitOf(id)));
    if (await app.edit(() => api.addItem(list, id, raw))) {
      app.toast(`Added ${addCount} ${nameOf(id)}.`, 'ok');
      addId = '';
      addCount = 1;
    }
  }
  function remove(i: Item) {
    if (confirmRemove !== i.index) {
      confirmRemove = i.index;
      return;
    }
    confirmRemove = null;
    app.edit(() => api.removeItem(list, i.index));
  }
  function openRaw(i: Item) {
    rawAt = rawAt === i.index ? null : i.index;
    rawText = i.line;
  }
  async function saveRaw(i: Item) {
    if (rawText.trim() !== i.line && !(await app.edit(() => api.editItem(list, i.index, { line: rawText })))) return;
    rawAt = null;
  }
</script>

<section class="il">
  <div class="top">
    <div class="tl">
      <h2 class="display">{title}</h2>
       <span class="mono cnt">{items.length} stack{items.length === 1 ? '' : 's'}</span>
    </div>
    {#if repair}
      <div class="tacts">
        <button class="btn sm" disabled={stolen === 0} onclick={clearStolen} title="Make every stack here yours, so none shows as stolen">
          Clear stolen{stolen ? ` · ${stolen}` : ''}
        </button>
        <button class="btn sm" disabled={worn === 0} onclick={repairAll} title="Set every item to the condition a new one has">
          Repair all{worn ? ` · ${worn}` : ''}
        </button>
      </div>
    {/if}
    <input class="input flt" type="search" placeholder="Filter" aria-label="Filter {title}" bind:value={filter} spellcheck="false" />
  </div>
  {#if hint}<p class="hint">{hint}</p>{/if}

  <form class="add" onsubmit={add}>
    <input
      class="input aid"
      list="{uid}-ids"
      placeholder="Item id or name, e.g. Plank"
      aria-label="Item id to add"
      bind:value={addId}
      spellcheck="false"
      autocomplete="off"
    />
    <datalist id="{uid}-ids">
      {#each choices as c (c.id)}<option value={c.id}>{c.name || c.id}{c.category ? ` · ${c.category}` : ''}{c.dlc && c.dlc !== 'NONE' ? ` · ${c.dlc} DLC` : ''}</option>{/each}
    </datalist>
    <NumField
      label="How many to add"
      value={addCount}
      min={addUnit > 1 ? 0.1 : 1}
      max={1_000_000}
      decimals={addUnit > 1 ? 1 : 0}
      width="96px"
      oncommit={(v) => (addCount = v)}
    />
    <button class="btn sm primary" type="submit" disabled={!addId.trim()}>Add</button>
    {#if addItem}<span class="mono pick">{addItem.name || addItem.id} · {addItem.category}{addItem.dlc !== 'NONE' ? ` · needs ${addItem.dlc} DLC` : ''}</span>
    {:else if !addKnown}<span class="warn">Not a game item id. The game may drop items it doesn't know.</span>{/if}
  </form>

  <div class="tbl scroll">
    {#if shown.length === 0}
      <p class="empty">{items.length ? 'Nothing matches the filter.' : 'Empty.'}</p>
    {:else}
      <table>
        <thead>
          <tr><th>Item</th><th class="r">Count</th><th class="r">Condition</th><th></th></tr>
        </thead>
        <tbody>
          {#each shown as i (i.index + ':' + i.line)}
            <tr>
              <td>
                <span class="nm">{i.name}</span>
                <span class="mono id">{i.id}</span>
                {#if i.equipped}<span class="tag mono">in use</span>{/if}
                {#if i.owner !== 0}<span class="tag stolen mono" title="Owned by another village (owner {i.owner})">stolen</span>{/if}
              </td>
              <td class="r">
                <NumField
                  label="{i.name} count"
                  value={shownCount(i)}
                  min={0}
                  max={1_000_000_000 / i.unit}
                  decimals={i.unit > 1 ? 1 : 0}
                  width="110px"
                  oncommit={(v) => app.edit(() => api.editItem(list, i.index, { count: Math.round(v * i.unit) }))}
                />
              </td>
              <td class="r">
                {#if i.condition !== null}
                  <span class="cond" class:off={i.full !== null && i.condition !== i.full}>
                    <NumField
                      label="{i.name} condition"
                      value={i.condition}
                      min={0}
                      max={1_000_000}
                      width="84px"
                      oncommit={(v) => app.edit(() => api.editItem(list, i.index, { condition: v }))}
                    />
                    <span class="mono pc" title={i.full === null ? 'No new one of these in other villages to compare with' : 'A new one has this'}
                      >/ {i.full ?? '?'}</span
                    >
                  </span>
                {/if}
              </td>
              <td class="r acts">
                <button class="btn sm" aria-expanded={rawAt === i.index} onclick={() => openRaw(i)}>Line</button>
                <button
                  class="btn sm danger"
                  class:confirm={confirmRemove === i.index}
                  onclick={() => remove(i)}
                  onblur={() => confirmRemove === i.index && (confirmRemove = null)}>{confirmRemove === i.index ? 'Confirm' : 'Remove'}</button
                >
              </td>
            </tr>
            {#if rawAt === i.index}
              <tr class="raw">
                <td colspan="4">
                  <div class="rawrow">
                    <input
                      class="input"
                      aria-label="Raw item line"
                      bind:value={rawText}
                      spellcheck="false"
                      onkeydown={(e) => {
                        if (e.key === 'Enter') saveRaw(i);
                        if (e.key === 'Escape') rawAt = null;
                      }}
                    />
                    <button class="btn sm primary" onclick={() => saveRaw(i)}>Apply</button>
                  </div>
                  <p class="mono rawhint">id · count · then the game's own fields. Only change what you understand.</p>
                </td>
              </tr>
            {/if}
          {/each}
        </tbody>
      </table>
    {/if}
  </div>
</section>

<style>
  .il {
    background: var(--surface);
    display: flex;
    flex-direction: column;
    min-height: 0;
    flex: 1;
  }
  .top {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 16px;
    padding: 18px 20px 10px;
  }
  .tacts {
    margin-left: auto;
    display: flex;
    gap: 6px;
  }
  .tag.stolen {
    color: var(--bad);
  }
  .cond.off .pc {
    color: var(--accent);
  }
  .tl {
    display: flex;
    align-items: baseline;
    gap: 14px;
  }
  h2 {
    margin: 0;
    font-size: var(--t-m);
  }
  .cnt {
    color: var(--ink-2);
  }
  .flt {
    width: 220px;
    height: 32px;
    font-size: var(--t-data);
  }
  .hint {
    color: var(--ink-2);
    margin: 0 20px 10px;
  }
  .add {
    display: flex;
    gap: 8px;
    align-items: center;
    flex-wrap: wrap;
    padding: 0 20px 14px;
  }
  .aid {
    width: 260px;
  }
  .warn {
    color: var(--warn);
  }
  .pick {
    color: var(--ink-2);
  }
  .tbl {
    flex: 1;
    padding: 0 20px 16px;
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
    position: sticky;
    top: 0;
    background: var(--surface);
    z-index: 1;
  }
  td {
    padding: 6px 10px 6px 0;
    border-bottom: 1px solid var(--line);
    vertical-align: middle;
  }
  .r {
    text-align: right;
  }
  th.r {
    padding-right: 10px;
  }
  .nm {
    font-weight: 500;
  }
  .id {
    color: var(--ink-3);
    margin-left: 10px;
  }
  .tag {
    margin-left: 10px;
    color: var(--accent);
  }
  .cond {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .pc {
    color: var(--ink-3);
    min-width: 7ch;
    text-align: left;
  }
  .acts {
    white-space: nowrap;
    padding-right: 0;
  }
  .acts .btn + .btn {
    margin-left: 6px;
  }
  .btn.confirm {
    border-color: var(--bad);
    color: var(--bad);
  }
  .raw td {
    background: var(--surface-2);
    padding: 12px;
  }
  .rawrow {
    display: flex;
    gap: 8px;
  }
  .rawrow .input {
    flex: 1;
  }
  .rawhint {
    color: var(--ink-2);
    margin: 8px 0 0;
  }
  .empty {
    color: var(--ink-2);
    margin: 8px 0;
  }
</style>
