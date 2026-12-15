<script lang="ts">
  // A number that commits on Enter or blur; Escape reverts; arrow keys step and commit.
  let {
    value,
    min = -Infinity,
    max = Infinity,
    step = 1,
    decimals = 0,
    label,
    width = '100px',
    big = false,
    oncommit
  }: {
    value: number;
    min?: number;
    max?: number;
    step?: number;
    decimals?: number;
    label: string;
    width?: string;
    big?: boolean;
    oncommit: (v: number) => void;
  } = $props();

  const show = (v: number) => (decimals ? Number(v.toFixed(decimals)).toString() : String(Math.round(v)));
  let text = $state('');
  let focused = $state(false);
  $effect(() => {
    if (!focused) text = show(value);
  });

  function commit() {
    const n = Number(text.replace(/,/g, '').trim());
    if (text.trim() === '' || !Number.isFinite(n)) {
      text = show(value);
      return;
    }
    const v = Math.min(max, Math.max(min, decimals ? n : Math.round(n)));
    text = show(v);
    if (v !== value) oncommit(v);
  }
  function key(e: KeyboardEvent) {
    if (e.key === 'Enter') (e.currentTarget as HTMLInputElement).blur();
    else if (e.key === 'Escape') {
      text = show(value);
      (e.currentTarget as HTMLInputElement).blur();
    } else if (e.key === 'ArrowUp' || e.key === 'ArrowDown') {
      e.preventDefault();
      const s = (e.shiftKey ? 10 : 1) * step * (e.key === 'ArrowUp' ? 1 : -1);
      const cur = Number(text);
      text = show(Math.min(max, Math.max(min, (Number.isFinite(cur) ? cur : value) + s)));
      commit();
    }
  }
</script>

<input
  class="input nf"
  class:big
  style:width
  inputmode={decimals ? 'decimal' : 'numeric'}
  aria-label={label}
  bind:value={text}
  onfocus={(e) => {
    focused = true;
    e.currentTarget.select();
  }}
  onblur={() => {
    focused = false;
    commit();
  }}
  onkeydown={key}
  spellcheck="false"
  autocomplete="off"
/>

<style>
  .nf {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .nf.big {
    height: 46px;
    font-size: var(--t-m);
  }
</style>
