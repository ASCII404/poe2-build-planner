<script lang="ts">
  // Always-visible stats: headline tiles plus PoB's full sidebar. After each
  // change, the tiles show how much each stat moved.
  import type { CalcResult } from "../lib/engine";
  import { keyStats, sidebarGroups, statDeltas } from "../lib/stats";

  interface Props {
    result: CalcResult | null;
    previous: CalcResult | null;
  }
  let { result, previous }: Props = $props();

  const headline = $derived(result ? keyStats(result.stats) : []);
  const deltas = $derived(result && previous ? statDeltas(previous.stats, result.stats) : {});
  const groups = $derived(result ? sidebarGroups(result.sidebar) : []);
</script>

<aside class="stats">
  {#if result}
    <div class="tiles">
      {#each headline as s (s.key)}
        <div class="tile" data-tone={s.tone}>
          <div class="value">{s.value}</div>
          <div class="label">
            {s.label}
            {#if deltas[s.key]}
              <span class="delta" class:up={deltas[s.key].good} class:down={!deltas[s.key].good}>{deltas[s.key].text}</span>
            {/if}
          </div>
        </div>
      {/each}
    </div>
    <div class="sidebar">
      {#each groups as group, i (i)}
        <dl>
          {#each group as line, j (j)}
            <dt>{line.label}</dt>
            <dd>{line.value ?? ""}</dd>
          {/each}
        </dl>
      {/each}
    </div>
  {:else}
    <p class="empty">Stats appear here once a build is open.</p>
  {/if}
</aside>

<style>
  .stats { height: 100%; overflow: auto; padding: 0.9rem; border-left: 1px solid var(--line); background: var(--panel); }
  .tiles { display: grid; grid-template-columns: 1fr 1fr; gap: 0.4rem; margin-bottom: 1rem; }
  .tile { background: var(--panel-2); border-radius: 6px; padding: 0.45rem 0.6rem; }
  .tile .value { font-size: 1.1rem; font-weight: 600; font-variant-numeric: tabular-nums; }
  .tile .label { color: var(--muted); font-size: 0.75rem; display: flex; gap: 0.35rem; align-items: baseline; flex-wrap: wrap; }
  .tile[data-tone="good"] .value { color: var(--good); }
  .tile[data-tone="bad"] .value { color: var(--bad); }
  .delta { font-weight: 600; }
  .delta.up { color: var(--good); }
  .delta.down { color: var(--bad); }
  dl { display: grid; grid-template-columns: 1fr auto; gap: 0.1rem 0.75rem; margin: 0 0 0.7rem; font-size: 0.8rem; }
  dt { color: var(--muted); }
  dd { margin: 0; text-align: right; font-variant-numeric: tabular-nums; }
  .empty { color: var(--muted); }
</style>
