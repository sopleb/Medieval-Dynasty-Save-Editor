<script lang="ts">
  // Range input over a flat two-tone track: filled part in the accent (live value), rest a tone step.
  let {
    value,
    min,
    max,
    step = 1,
    label,
    oninput,
    onchange
  }: {
    value: number;
    min: number;
    max: number;
    step?: number;
    label: string;
    oninput?: (v: number) => void;
    onchange?: (v: number) => void;
  } = $props();
  const pct = $derived(max > min ? ((value - min) / (max - min)) * 100 : 0);
</script>

<div class="sl">
  <span class="track" aria-hidden="true"><i style:width="{pct}%"></i></span>
  <input
    type="range"
    {min}
    {max}
    {step}
    {value}
    aria-label={label}
    oninput={(e) => oninput?.(Number(e.currentTarget.value))}
    onchange={(e) => onchange?.(Number(e.currentTarget.value))}
  />
</div>

<style>
  .sl {
    position: relative;
    height: 22px;
    width: 100%;
  }
  .track {
    position: absolute;
    left: 0;
    right: 0;
    top: 50%;
    height: 3px;
    margin-top: -1.5px;
    background: var(--surface-3);
    pointer-events: none;
  }
  .track i {
    display: block;
    height: 100%;
    background: var(--accent);
  }
  input {
    position: relative;
    display: block;
  }
</style>
