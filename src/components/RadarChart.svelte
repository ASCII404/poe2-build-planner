<script lang="ts">
  // The build's profile as a radar chart (see src/lib/radar.ts for the axes).
  import { radarPoints, type RadarAxis } from "../lib/radar";

  interface Props {
    axes: RadarAxis[];
    size?: number;
  }
  let { axes, size = 260 }: Props = $props();

  // Room around the web for the labels.
  const PAD = 62;
  const W = $derived(size + PAD * 2);
  const c = $derived(W / 2);
  const r = $derived(size / 2);
  const rings = [0.25, 0.5, 0.75, 1];
  const shape = $derived(radarPoints(axes.map((a) => Math.max(0.03, a.score)), c, c, r));
  const spokes = $derived(radarPoints(axes.map(() => 1), c, c, r));
  const labels = $derived(radarPoints(axes.map(() => 1), c, c, r + 16));
  const poly = (pts: [number, number][]) => pts.map(([x, y]) => `${x.toFixed(1)},${y.toFixed(1)}`).join(" ");
  // Label baseline offset: above the web at the top, below it at the bottom.
  const dy = (y: number) => (y < c - r * 0.5 ? -14 : y > c + r * 0.5 ? 10 : -2);
  const anchor = (x: number) => (Math.abs(x - c) < 4 ? "middle" : x < c ? "end" : "start");
</script>

<svg class="radar" viewBox="0 0 {W} {W}" width={W} height={W} role="img" aria-label="Build profile">
  {#each rings as k (k)}
    <polygon class="ring" points={poly(radarPoints(axes.map(() => k), c, c, r))} />
  {/each}
  {#each spokes as [x, y], i (i)}
    <line class="spoke" x1={c} y1={c} x2={x} y2={y} />
  {/each}
  <polygon class="shape" points={poly(shape)} />
  {#each shape as [x, y], i (i)}
    <circle class="dot" cx={x} cy={y} r="3"><title>{axes[i].label}: {axes[i].text}</title></circle>
  {/each}
  {#each labels as [x, y], i (axes[i].key)}
    <g>
      <title>{axes[i].hint}</title>
      <text class="label" {x} y={y + dy(y)} text-anchor={anchor(x)}>{axes[i].label}</text>
      <text class="value" {x} y={y + dy(y) + 13} text-anchor={anchor(x)}>{axes[i].text}</text>
    </g>
  {/each}
</svg>

<style>
  .radar { display: block; max-width: 100%; height: auto; overflow: visible; }
  .ring { fill: none; stroke: #3a342a; stroke-width: 1; }
  .spoke { stroke: #3a342a; stroke-width: 1; }
  .shape { fill: rgba(200, 164, 93, 0.25); stroke: var(--accent); stroke-width: 2; stroke-linejoin: round; }
  .dot { fill: var(--accent); }
  .label { fill: var(--text); font-size: 12px; font-weight: 600; cursor: help; }
  .value { fill: var(--muted); font-size: 11px; cursor: help; }
</style>
