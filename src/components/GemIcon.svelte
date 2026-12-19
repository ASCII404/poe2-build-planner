<script lang="ts">
  // A gem's icon: the game's skill art when we have it, otherwise a gem
  // coloured by attribute (diamond for skills, round for supports).
  import { onMount } from "svelte";
  import { gemIconStyle, loadGemArt } from "../lib/gemArt.svelte";
  import { gemColor } from "../lib/gems";

  interface Props {
    icon?: string;
    name?: string;
    color?: number;
    support?: boolean;
    size?: number;
  }
  let { icon, name, color, support = false, size = 28 }: Props = $props();

  onMount(() => {
    void loadGemArt();
  });
  const art = $derived(gemIconStyle(icon, name, size));
</script>

{#if art}
  <span class="art" class:support style="{art};width:{size}px;height:{size}px;--c:{gemColor(color)}" aria-hidden="true"></span>
{:else}
  <span class="fallback" class:support style="--c:{gemColor(color)};--s:{size}px" aria-hidden="true"><i></i></span>
{/if}

<style>
  .art {
    display: inline-block; flex: none; border-radius: 4px;
    box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.8), 0 0 0 2px color-mix(in srgb, var(--c) 55%, #5c1a10);
  }
  .art.support { border-radius: 50%; }
  .fallback { display: inline-grid; place-items: center; flex: none; width: var(--s); height: var(--s); }
  .fallback i {
    width: calc(var(--s) * 0.5); height: calc(var(--s) * 0.5); transform: rotate(45deg); border-radius: 2px;
    background: var(--c); box-shadow: 0 0 6px var(--c);
  }
  .fallback.support i { transform: none; border-radius: 50%; width: calc(var(--s) * 0.45); height: calc(var(--s) * 0.45); }
</style>
