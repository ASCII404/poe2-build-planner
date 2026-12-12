<script lang="ts">
  // Text with game keywords underlined; hovering one shows the game's
  // explanation of it in the app's floating tooltip.
  import { splitKeywords } from "../lib/keywords";
  import { glossary, loadKeywords } from "../lib/keywordStore.svelte";
  import { hideTip, showTip } from "../lib/tooltip.svelte";

  let { text }: { text: string } = $props();
  loadKeywords();
  const parts = $derived(splitKeywords(text, glossary()));
  const show = (e: Event, term: string) => showTip(e.currentTarget as HTMLElement, term, glossary()?.terms[term] ?? "");
</script>

{#each parts as p, i (i)}{#if p.term}<span class="kw" role="note" onmouseenter={(e) => show(e, p.term!)} onmouseleave={hideTip}>{p.text}</span>{:else}{p.text}{/if}{/each}

<style>
  .kw { text-decoration: underline dotted; text-underline-offset: 3px; cursor: help; }
</style>
