<script lang="ts">
  // An item's in-game picture, scaled to fit the given box. Shows nothing
  // when there's no art for it (no art export yet, or an unknown base).
  import { onMount } from "svelte";
  import { itemPicture, loadItemArt } from "../lib/itemArt.svelte";

  interface Props {
    item?: { name?: string; base?: string; rarity?: string };
    maxW: number;
    maxH: number;
  }
  let { item, maxW, maxH }: Props = $props();

  onMount(() => {
    void loadItemArt();
  });
  const pic = $derived(itemPicture(item, maxW, maxH));
</script>

{#if pic}
  <span class="pic" style="{pic.style};width:{pic.width}px;height:{pic.height}px" aria-hidden="true"></span>
{/if}

<style>
  .pic { display: block; flex: none; filter: drop-shadow(0 2px 4px rgba(0, 0, 0, 0.7)); }
</style>
