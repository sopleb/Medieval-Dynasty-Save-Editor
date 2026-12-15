<div class="wm" aria-label="Reeve">
  <span class="word" aria-hidden="true">REEVE</span>
  <span class="sub" aria-hidden="true">Medieval Dynasty save editor</span>
  <svg class="ear" viewBox="0 0 20 34" aria-hidden="true">
    <!-- flat ear of wheat: stalk and four pairs of grains -->
    <path d="M10 12 V34" stroke="var(--accent)" stroke-width="2" />
    <path d="M10 2 C13 4 13 8 10 11 C7 8 7 4 10 2 Z" fill="var(--accent)" />
    <path d="M10 13 C14 10 18 11 19 13 C16 16 12 16 10 13 Z" fill="var(--accent)" />
    <path d="M10 13 C6 10 2 11 1 13 C4 16 8 16 10 13 Z" fill="var(--accent)" />
    <path d="M10 20 C14 17 18 18 19 20 C16 23 12 23 10 20 Z" fill="var(--accent)" />
    <path d="M10 20 C6 17 2 18 1 20 C4 23 8 23 10 20 Z" fill="var(--accent)" />
  </svg>
</div>

<style>
  .wm {
    position: relative;
    display: inline-flex;
    flex-direction: column;
    gap: 6px;
    padding-right: 28px;
  }
  /* the logotype is treated as an image: its size is fixed and not part of the type scale */
  .word {
    display: block;
    font-family: var(--f-display);
    font-weight: 900;
    font-size: 58px;
    line-height: 0.82;
    letter-spacing: -0.01em;
    color: var(--ink);
  }
  .sub {
    font-family: var(--f-mono);
    font-size: 11px;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--field-ink-2);
  }
  .ear {
    position: absolute;
    width: 18px;
    height: 31px;
    right: 0;
    top: 0;
  }
</style>
