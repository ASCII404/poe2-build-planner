<script lang="ts">
  // The app's single floating tooltip (see lib/tooltip.svelte.ts).
  import { placeTip, tooltip } from "../lib/tooltip.svelte";

  let box = $state<HTMLDivElement | undefined>();
  let pos = $state({ left: -9999, top: -9999 });
  $effect(() => {
    const tip = tooltip.tip;
    if (!tip || !box) return;
    const r = box.getBoundingClientRect();
    pos = placeTip(tip.anchor, r.width, r.height, { width: window.innerWidth, height: window.innerHeight });
  });
</script>

{#if tooltip.tip}
  <div class="tip" bind:this={box} style="left:{pos.left}px;top:{pos.top}px" role="tooltip">
    <b>{tooltip.tip.title}</b>{tooltip.tip.text}
  </div>
{/if}

<style>
  .tip {
    position: fixed; z-index: 10000; width: 22rem; max-height: 60vh; overflow: hidden; pointer-events: none;
    background: #170b1d; border: 1px solid var(--accent); border-radius: 6px; padding: 0.55rem 0.7rem;
    color: var(--text); font-size: 0.8rem; font-style: normal; font-weight: 400; line-height: 1.4;
    white-space: pre-line; text-transform: none; letter-spacing: 0; box-shadow: 0 8px 24px rgba(0, 0, 0, 0.7);
  }
  b { display: block; color: var(--accent); margin-bottom: 0.25rem; }
</style>
