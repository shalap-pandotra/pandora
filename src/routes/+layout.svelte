<script>
// Wraps every window: the library, readers and editors.
import { onMount } from 'svelte';
import { blockMenus, fullTextOnHover } from '../lib/pagePolish.js';

let { children } = $props();

onMount(() => {
  const undo = [blockMenus(document), fullTextOnHover(document)];
  return () => undo.forEach((fn) => fn());
});
</script>

{@render children()}
