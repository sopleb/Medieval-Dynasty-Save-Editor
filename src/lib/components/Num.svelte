<script lang="ts">
  import { Tween } from 'svelte/motion';
  import { cubicOut } from 'svelte/easing';

  let { value, pad = 0, decimals = 0 }: { value: number; pad?: number; decimals?: number } = $props();

  const reduce = typeof matchMedia !== 'undefined' && matchMedia('(prefers-reduced-motion: reduce)').matches;
  const t = new Tween(0, { duration: reduce ? 0 : 420, easing: cubicOut });
  let first = true;
  $effect(() => {
    const v = value;
    if (first) {
      first = false;
      t.set(v, { duration: 0 });
    } else t.target = v;
  });
  const shown = $derived((decimals ? t.current.toFixed(decimals) : String(Math.round(t.current))).padStart(pad, '0'));
</script>

{shown}
