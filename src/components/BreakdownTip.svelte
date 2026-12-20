<script lang="ts">
  // A stat's explanation from Path of Building (its calculation steps and the
  // modifiers behind it, with their sources), shown beside the stats sidebar.
  import type { StatBreakdown } from "../lib/engine";

  interface Props {
    title: string;
    data: StatBreakdown | null;
    /** The hovered row's box, in window coordinates. */
    anchor: { left: number; top: number; bottom: number };
    onenter: () => void;
    onleave: () => void;
  }
  let { title, data, anchor, onenter, onleave }: Props = $props();

  let box = $state<HTMLDivElement>();
  let pos = $state({ left: -9999, top: 0 });
  $effect(() => {
    void data;
    if (!box) return;
    const r = box.getBoundingClientRect();
    const margin = 8;
    const left = Math.max(margin, anchor.left - r.width - 10);
    const top = Math.max(margin, Math.min(anchor.top - 12, window.innerHeight - r.height - margin));
    pos = { left, top };
  });
</script>

<div class="bd" bind:this={box} style="left:{pos.left}px;top:{pos.top}px" role="tooltip" onmouseenter={onenter} onmouseleave={onleave}>
  <div class="head">{title}</div>
  {#if !data}
    <p class="muted">Working it out…</p>
  {:else if data.sections.length === 0}
    <p class="muted">Path of Building has no breakdown for this number.</p>
  {:else}
    {#each data.sections as s, i (i)}
      {#if s.title}<h5>{s.title}</h5>{/if}
      {#if s.kind === "text"}
        <div class="lines">
          {#each s.lines as l, j (j)}<div class:sum={l.startsWith("=")} class:sub={l.endsWith(":")}>{l}</div>{/each}
        </div>
      {:else}
        {#if s.label}<div class="tlabel">{s.label}</div>{/if}
        <table>
          <thead><tr>{#each s.columns as c, j (j)}<th>{c}</th>{/each}</tr></thead>
          <tbody>
            {#each s.rows as row, j (j)}
              <tr>{#each row as cell, k (k)}<td class:num={k === 0}>{cell}</td>{/each}</tr>
            {/each}
          </tbody>
        </table>
        {#if s.footer}<div class="footer">{s.footer}</div>{/if}
      {/if}
    {/each}
  {/if}
  <p class="src">From Path of Building's calculations.</p>
</div>

<style>
  .bd {
    position: fixed; z-index: 10000; width: max-content; min-width: 18rem; max-width: min(46rem, 60vw); max-height: 82vh; overflow: auto;
    background: #101013; border: 1px solid var(--accent); border-radius: 6px; padding: 0.6rem 0.8rem;
    color: var(--text); font-size: 0.8rem; line-height: 1.4; box-shadow: 0 8px 24px rgba(0, 0, 0, 0.7);
  }
  .head { color: var(--accent); font-weight: 700; font-size: 0.9rem; margin-bottom: 0.3rem; }
  h5 { margin: 0.7rem 0 0.25rem; font-size: 0.7rem; text-transform: uppercase; letter-spacing: 0.08em; color: var(--accent); border-bottom: 1px solid var(--line); padding-bottom: 0.15rem; }
  .lines { font-variant-numeric: tabular-nums; }
  .lines .sum { font-weight: 600; }
  .lines .sub { color: var(--muted); margin-top: 0.2rem; }
  .tlabel { color: var(--muted); margin: 0.35rem 0 0.15rem; }
  table { border-collapse: collapse; width: 100%; margin-top: 0.2rem; }
  th { text-align: left; color: var(--muted); font-weight: 500; font-size: 0.72rem; padding: 0.1rem 0.5rem 0.15rem 0; border-bottom: 1px solid var(--line); white-space: nowrap; }
  td { padding: 0.12rem 0.5rem 0.12rem 0; vertical-align: top; }
  td.num { white-space: nowrap; font-variant-numeric: tabular-nums; color: #8fb3d9; }
  tr:nth-child(even) td { background: rgba(255, 255, 255, 0.03); }
  .footer { color: var(--muted); white-space: pre-line; margin-top: 0.2rem; }
  .muted { color: var(--muted); margin: 0; }
  .src { color: var(--muted); font-size: 0.7rem; margin: 0.6rem 0 0; }
</style>
