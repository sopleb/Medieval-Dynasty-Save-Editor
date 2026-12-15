<script lang="ts">
  import '@fontsource/big-shoulders-display/800';
  import '@fontsource/big-shoulders-display/900';
  import '@fontsource/ibm-plex-sans/400';
  import '@fontsource/ibm-plex-sans/500';
  import '@fontsource/ibm-plex-sans/600';
  import '@fontsource/ibm-plex-mono/400';
  import '@fontsource/ibm-plex-mono/500';
  import '$lib/styles/global.css';

  let { children } = $props();
</script>

{@render children()}
