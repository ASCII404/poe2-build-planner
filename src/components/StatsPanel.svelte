<script lang="ts">
  // Always-visible stats: headline tiles plus PoB's full sidebar. After each
  // change, the tiles show how much each stat moved.
  import { editor, type CalcResult, type SidebarLine, type StatBreakdown } from "../lib/engine";
  import { breakdownQuery, keyStats, sidebarSections, statDeltas } from "../lib/stats";
  import BreakdownTip from "./BreakdownTip.svelte";

  interface Props {
    result: CalcResult | null;
    previous: CalcResult | null;
  }
  let { result, previous }: Props = $props();

  const headline = $derived(result ? keyStats(result.stats) : []);
  const deltas = $derived(result && previous ? statDeltas(previous.stats, result.stats) : {});
  const sections = $derived(result ? sidebarSections(result.sidebar) : []);
  const negative = (v?: string) => !!v && /^-\d/.test(v.trim());

  // Hovering a stat shows where it comes from (PoB's breakdown). Answers are
  // kept until the build changes.
  let cache = new Map<string, StatBreakdown>();
  $effect(() => { void result; cache = new Map(); hover = null; });
  let hover = $state<{ title: string; key: string; anchor: { left: number; top: number; bottom: number } } | null>(null);
  let data = $state.raw<StatBreakdown | null>(null);
  let hideTimer: ReturnType<typeof setTimeout> | undefined;
  let showTimer: ReturnType<typeof setTimeout> | undefined;

  function show(e: MouseEvent, title: string, q: { line?: number; stat?: string } | null) {
    if (!q || !result) return;
    clearTimeout(hideTimer);
    clearTimeout(showTimer);
    const el = e.currentTarget as HTMLElement;
    const key = JSON.stringify(q);
    showTimer = setTimeout(() => {
      const r = el.getBoundingClientRect();
      hover = { title, key, anchor: { left: r.left, top: r.top, bottom: r.bottom } };
      const cached = cache.get(key);
      data = cached ?? null;
      if (!cached) {
        const forResult = result;
        editor.statBreakdown(q).then((d) => {
          if (forResult !== result) return;
          cache.set(key, d);
          if (hover?.key === key) data = d;
        }).catch(() => { if (hover?.key === key) data = { sections: [] }; });
      }
    }, 180);
  }
  function leave() {
    clearTimeout(showTimer);
    hideTimer = setTimeout(() => (hover = null), 150);
  }
  const keep = () => clearTimeout(hideTimer);
  const rowQuery = (l: SidebarLine) => (l.stat === "TotalDPS" || l.stat === "CombinedDPS" ? { stat: "dps" } : l.line ? { line: l.line } : null);
</script>

<aside class="stats">
  {#if result}
    <div class="tiles">
      {#each headline as s (s.key)}
        {@const q = breakdownQuery(s.key, result.sidebar)}
        <div class="tile" class:explain={!!q} data-tone={s.tone} role="note" onmouseenter={(e) => show(e, s.label, q)} onmouseleave={leave}>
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
      {#each sections as section, i (i)}
        <section>
          <h4>{section.title}</h4>
          <dl>
            {#each section.lines as line, j (j)}
              {@const q = rowQuery(line)}
              <div class="row" class:explain={!!q} role="note" onmouseenter={(e) => show(e, line.label ?? "", q)} onmouseleave={leave}>
                <dt>{line.label}</dt>
                <dd class:neg={section.title === "Resistances" && negative(line.value)}>{line.value ?? ""}</dd>
              </div>
            {/each}
          </dl>
        </section>
      {/each}
    </div>
    {#if hover}
      <BreakdownTip title={hover.title} {data} anchor={hover.anchor} onenter={keep} onleave={leave} />
    {/if}
  {:else}
    <p class="empty">Stats appear here once a build is open.</p>
  {/if}
</aside>

<style>
  .stats { height: 100%; overflow: auto; padding: 0.9rem; border-left: 1px solid var(--line); background: var(--panel); }
  .tiles { display: grid; grid-template-columns: 1fr 1fr; gap: 0.4rem; margin-bottom: 1rem; }
  .tile { background: var(--panel-2); border-radius: 6px; padding: 0.45rem 0.6rem; }
  .tile .value { font-size: 1.25rem; font-weight: 600; font-variant-numeric: tabular-nums; }
  .tile .label { color: #d4d1da; font-size: 0.8rem; display: flex; gap: 0.35rem; align-items: baseline; flex-wrap: wrap; }
  .tile[data-tone="good"] .value { color: var(--good); }
  .tile[data-tone="bad"] .value { color: var(--bad); }
  .delta { font-weight: 600; }
  .delta.up { color: var(--good); }
  .delta.down { color: var(--bad); }
  section { margin-bottom: 0.9rem; }
  h4 {
    margin: 0 0 0.3rem; padding-bottom: 0.2rem; border-bottom: 1px solid var(--line);
    font-size: 0.72rem; font-weight: 700; text-transform: uppercase; letter-spacing: 0.08em; color: var(--accent);
  }
  dl { margin: 0; font-size: 0.9rem; }
  .row { display: flex; align-items: baseline; gap: 0.75rem; padding: 0.18rem 0.35rem; border-radius: 4px; }
  .row:nth-child(even) { background: rgba(255, 255, 255, 0.03); }
  .row:hover { background: rgba(94, 16, 108, 0.35); }
  dt { flex: 1; min-width: 0; color: #d4d1da; }
  dd { margin: 0; text-align: right; font-weight: 600; color: var(--text); font-variant-numeric: tabular-nums; white-space: nowrap; }
  dd.neg { color: var(--bad); }
  .empty { color: var(--muted); }
  .explain { cursor: help; }
  .row.explain dt { text-decoration: underline dotted rgba(242, 203, 167, 0.35); text-underline-offset: 3px; }
</style>
