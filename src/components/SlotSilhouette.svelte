<script lang="ts">
  // A faint outline of what goes in an empty gear slot (a helmet, a ring,
  // boots...), like the game's empty inventory. Drawn here, not game art.
  import { slotKind } from "../lib/overview";

  interface Props {
    slot: string;
    /** Box to fit in, in px. */
    width: number;
    height: number;
  }
  let { slot, width, height }: Props = $props();

  // Outlines on a 100 × 100 box (tall pieces are drawn taller and the box is
  // fitted with preserveAspectRatio).
  const SHAPES: Record<string, { box: string; d: string }> = {
    weapon: {
      box: "0 0 100 200",
      d: "M50 8 L60 30 L60 140 L50 152 L40 140 L40 30 Z M22 140 L78 140 L78 150 L22 150 Z M44 150 L56 150 L56 182 L44 182 Z M50 182 m-8 0 a8 8 0 1 0 16 0 a8 8 0 1 0 -16 0",
    },
    offhand: {
      box: "0 0 100 200",
      d: "M50 18 C68 26 84 26 90 22 L90 92 C90 140 70 166 50 182 C30 166 10 140 10 92 L10 22 C16 26 32 26 50 18 Z M50 40 L50 160 M24 80 L76 80",
    },
    helmet: {
      box: "0 0 100 100",
      d: "M14 74 C14 36 30 14 50 14 C70 14 86 36 86 74 L86 86 L62 86 L62 58 L38 58 L38 86 L14 86 Z M50 14 L50 58",
    },
    body: {
      box: "0 0 100 150",
      d: "M34 10 L50 22 L66 10 L90 22 L96 66 L80 70 L78 52 L76 138 L24 138 L22 52 L20 70 L4 66 L10 22 Z M50 22 L50 138 M24 96 L76 96",
    },
    gloves: {
      box: "0 0 100 100",
      d: "M26 92 L26 46 C26 40 32 40 32 46 L32 20 C32 13 40 13 40 20 L40 42 L40 14 C40 7 48 7 48 14 L48 42 L48 16 C48 9 56 9 56 16 L56 44 L56 24 C56 17 64 17 64 24 L64 60 L74 48 C79 42 86 47 82 54 L66 84 L66 92 Z M26 80 L66 80",
    },
    boots: {
      box: "0 0 100 100",
      d: "M30 10 L60 10 L60 58 L86 70 C94 74 94 90 84 90 L22 90 C20 90 20 86 22 82 L30 58 Z M30 26 L60 26",
    },
    amulet: {
      box: "0 0 100 100",
      d: "M20 10 C20 46 34 56 50 60 C66 56 80 46 80 10 M50 60 L62 74 L50 92 L38 74 Z",
    },
    ring: {
      box: "0 0 100 100",
      d: "M50 30 m-30 30 a30 30 0 1 0 60 0 a30 30 0 1 0 -60 0 M50 38 m-22 22 a22 22 0 1 0 44 0 a22 22 0 1 0 -44 0 M40 30 L50 14 L60 30",
    },
    belt: {
      box: "0 0 200 100",
      d: "M8 36 L192 36 L192 64 L8 64 Z M84 28 L116 28 L116 72 L84 72 Z M100 36 L100 64 M40 36 L40 64 M160 36 L160 64",
    },
    flask: {
      box: "0 0 100 150",
      d: "M40 10 L60 10 L60 20 L56 20 L56 52 C78 60 88 80 88 102 C88 126 70 142 50 142 C30 142 12 126 12 102 C12 80 22 60 44 52 L44 20 L40 20 Z M14 96 L86 96",
    },
    charm: {
      box: "0 0 100 100",
      d: "M50 8 L50 24 M50 24 C70 24 84 40 84 58 C84 78 68 92 50 92 C32 92 16 78 16 58 C16 40 30 24 50 24 Z M50 40 L60 56 L50 74 L40 56 Z",
    },
    jewel: {
      box: "0 0 100 100",
      d: "M50 12 L84 36 L72 84 L28 84 L16 36 Z M16 36 L84 36 M50 12 L38 36 L50 84 L62 36 Z",
    },
  };
  const shape = $derived(SHAPES[slotKind(slot)]);
</script>

{#if shape}
  <svg class="silhouette" viewBox={shape.box} {width} {height} preserveAspectRatio="xMidYMid meet" aria-hidden="true">
    <path d={shape.d} />
  </svg>
{/if}

<style>
  .silhouette { display: block; flex: none; pointer-events: none; }
  path { fill: rgba(200, 164, 93, 0.04); stroke: currentColor; stroke-width: 3; stroke-linejoin: round; stroke-linecap: round; vector-effect: non-scaling-stroke; }
</style>
