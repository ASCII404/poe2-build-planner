<script lang="ts">
  // Text with game keywords underlined; hovering one shows the game's
  // explanation of it.
  import { splitKeywords } from "../lib/keywords";
  import { glossary, loadKeywords } from "../lib/keywordStore.svelte";

  let { text }: { text: string } = $props();
  loadKeywords();
  const parts = $derived(splitKeywords(text, glossary()));
</script>

{#each parts as p, i (i)}{#if p.term}<span class="kw" tabindex="-1">{p.text}<span class="tip"><b>{p.term}</b>{glossary()?.terms[p.term]}</span></span>{:else}{p.text}{/if}{/each}

<style>
  .kw { position: relative; text-decoration: underline dotted; text-underline-offset: 3px; cursor: help; }
  .tip {
    display: none; position: absolute; left: 0; top: calc(100% + 4px); z-index: 50; width: 20rem;
    background: #0e0d0b; border: 1px solid var(--accent); border-radius: 6px; padding: 0.5rem 0.65rem;
    color: var(--text); font-size: 0.8rem; font-style: normal; line-height: 1.35; white-space: pre-line;
    max-height: 16rem; overflow: auto; text-transform: none; letter-spacing: 0; font-weight: 400;
    box-shadow: 0 6px 18px rgba(0, 0, 0, 0.6);
  }
  .tip b { display: block; color: var(--accent); margin-bottom: 0.2rem; }
  .kw:hover .tip, .kw:focus .tip { display: block; }
</style>
