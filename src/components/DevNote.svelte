<script lang="ts">
  // A developer note: shown in the dev build only (see src/lib/flavour.svelte.ts).
  // Players never see it. Use `block` for a paragraph, the default for an inline note.
  import type { Snippet } from "svelte";
  import { devInfo } from "../lib/flavour.svelte";

  let { block = false, children }: { block?: boolean; children: Snippet } = $props();
</script>

{#if devInfo.show}
  {#if block}
    <div class="dev-note block" title="Developer note: only the dev build shows this">{@render children()}</div>
  {:else}
    <span class="dev-note" title="Developer note: only the dev build shows this">{@render children()}</span>
  {/if}
{/if}

<style>
  .dev-note {
    color: #b9a3e3; font-size: 0.8em; border: 1px dashed #5b4a7a; border-radius: 4px; padding: 0 0.3rem;
  }
  .dev-note.block { display: block; margin: 0.5rem 0; padding: 0.4rem 0.6rem; }
</style>
