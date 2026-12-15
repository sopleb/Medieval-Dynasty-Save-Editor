<script lang="ts">
  import { app } from '$lib/state.svelte';
  import { api } from '$lib/api/client';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import NumField from '$lib/components/NumField.svelte';

  const s = $derived(app.view!.village.settings);
  const toggles = $derived(s.filter((x) => x.kind === 'bool'));
  const numbers = $derived(s.filter((x) => x.kind !== 'bool'));
  const set = (key: string, value: number) => app.edit(() => api.setSetting(key, value));
</script>

<PageHeader />

<div class="tools">
  <span class="hint">This world's custom difficulty. Values the game re-applies at each new season are written to both copies, so they stick.</span>
</div>

{#if s.length === 0}
  <p class="none">This save was made before custom world rules existed, so it has none to edit.</p>
{:else}
  <div class="cols scroll">
    <section class="card rise" style:--i={0}>
      <h2 class="display">Multipliers</h2>
      <table>
        <tbody>
          {#each numbers as x (x.key)}
            <tr>
              <td><div class="l">{x.label}<span class="mono key">{x.key}</span></div></td>
              <td class="r">
                <NumField
                  label={x.label}
                  value={x.value}
                  min={x.kind === 'int' ? 1 : 0}
                  max={1000}
                  decimals={x.kind === 'float' ? 2 : 0}
                  width="100px"
                  oncommit={(v) => set(x.key, v)}
                />
              </td>
              <td class="u mono">{x.unit}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </section>
    <section class="card rise" style:--i={1}>
      <h2 class="display">Switches</h2>
      {#each toggles as x (x.key)}
        <label class="tg">
          <input type="checkbox" class="check" checked={x.value !== 0} onchange={(e) => set(x.key, e.currentTarget.checked ? 1 : 0)} />
          <span>{x.label}</span>
          <span class="mono key">{x.key}</span>
        </label>
      {/each}
    </section>
  </div>
{/if}

<style>
  .tools {
    padding: 16px var(--pad);
  }
  .hint,
  .none {
    color: var(--ink-2);
  }
  .none {
    padding: 0 var(--pad);
  }
  .cols {
    flex: 1;
    display: grid;
    grid-template-columns: minmax(0, 1.3fr) minmax(0, 1fr);
    gap: 16px;
    padding: 0 var(--pad) 24px;
    align-content: start;
  }
  .card {
    background: var(--surface);
    padding: 18px 20px 20px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  h2 {
    margin: 0 0 4px;
    font-size: var(--t-m);
  }
  table {
    border-collapse: collapse;
    width: 100%;
  }
  td {
    padding: 6px 0;
    border-bottom: 1px solid var(--line);
  }
  .l {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .key {
    color: var(--ink-3);
  }
  .r {
    text-align: right;
  }
  .u {
    width: 48px;
    padding-left: 10px;
    color: var(--ink-3);
  }
  .tg {
    display: grid;
    grid-template-columns: 18px 1fr;
    column-gap: 12px;
    align-items: center;
    padding: 8px 0;
    border-bottom: 1px solid var(--line);
    cursor: pointer;
  }
  .tg .key {
    grid-column: 2;
  }
</style>
