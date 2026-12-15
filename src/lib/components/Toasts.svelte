<script lang="ts">
  import { app } from '$lib/state.svelte';
</script>

<div class="toasts" role="status" aria-live="polite">
  {#each app.toasts as t (t.id)}
    <div class="t {t.kind}" data-ui="toast">
      <span class="k">{t.kind === 'error' ? 'Error' : t.kind === 'ok' ? 'Done' : 'Note'}</span>
      <p>{t.text}</p>
      <button class="x" aria-label="Dismiss" onclick={() => app.dismiss(t.id)}>
        <svg viewBox="0 0 10 10" aria-hidden="true"><path d="M1.5 1.5l7 7M8.5 1.5l-7 7" stroke="currentColor" stroke-width="1.4" /></svg>
      </button>
    </div>
  {/each}
</div>

<style>
  .toasts {
    position: fixed;
    right: 16px;
    bottom: calc(var(--statusbar-h) + 14px);
    display: flex;
    flex-direction: column;
    gap: 8px;
    z-index: 50;
    width: 380px;
    pointer-events: none;
  }
  [data-ui='toast'].t {
    pointer-events: auto;
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 4px 12px;
    padding: 12px 12px 12px 16px;
    background: var(--surface-3);
    box-shadow: 0 12px 32px rgb(0 0 0 / 0.5);
    animation: rise 180ms var(--ease) both;
  }
  .t.error .k {
    color: var(--bad);
  }
  .t.ok .k {
    color: var(--ok);
  }
  .k {
    font-family: var(--f-mono);
    font-size: var(--t-data);
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: var(--ink-2);
    grid-column: 1;
  }
  p {
    margin: 0;
    grid-column: 1;
    color: var(--ink);
    user-select: text;
  }
  .x {
    grid-column: 2;
    grid-row: 1 / span 2;
    align-self: start;
    width: 24px;
    height: 24px;
    display: grid;
    place-items: center;
    color: var(--ink-2);
  }
  .x:hover {
    color: var(--ink);
  }
  .x svg {
    width: 10px;
    height: 10px;
  }
</style>
