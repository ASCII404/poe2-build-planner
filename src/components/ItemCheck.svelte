<script lang="ts">
  // The small always-on-top item check window: shows what the copied item
  // does for the build in each slot it fits.
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import {
    VERDICT_TEXT,
    distinctSlots,
    formatDelta,
    hideItemCheck,
    keyStats,
    lastItemCheck,
    verdict,
    type CheckResult,
  } from "../lib/itemCheck";

  let check = $state.raw<CheckResult | null>(null);
  let open = $state<Record<string, boolean>>({});

  onMount(() => {
    lastItemCheck().then((c) => { if (c.at) check = c; });
    const un = listen<CheckResult>("item-check", (e) => {
      check = e.payload;
      open = {};
    });
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && hideItemCheck();
    window.addEventListener("keydown", onKey);
    return () => {
      un.then((f) => f());
      window.removeEventListener("keydown", onKey);
    };
  });

  const item = $derived(check?.result ?? null);
  const slots = $derived(
    item ? distinctSlots(item.slots).map((s) => ({ s, stats: keyStats(s, item.stats) })).map((x) => ({ ...x, v: verdict(x.stats) })) : [],
  );
</script>

<div class="check">
  <header data-tauri-drag-region>
    <span class="title" data-tauri-drag-region>Item check</span>
    <button class="close" onclick={() => hideItemCheck()} title="Close (Esc, or press the hotkey again)">×</button>
  </header>
  <div class="body">
    {#if check?.error}
      <p class="err">{check.error}</p>
      <p class="muted">Hover an item in the game, press Ctrl+C, then the hotkey.</p>
    {:else if item}
      <div class="name {item.rarity?.toLowerCase()}">{item.name}</div>
      {#if item.base && item.base !== item.name}<div class="muted">{item.base}{item.level_req ? ` · level ${item.level_req}` : ""}</div>{/if}
      {#if !slots.length}
        <p class="muted">Your build has no gear slot for this item.</p>
      {/if}
      {#each slots as { s, stats, v } (s.slot)}
        <section class="slot {v}">
          <div class="slot-head">
            <span class="verdict">{VERDICT_TEXT[v]}</span>
            <span class="muted">{s.slot}{s.current ? ` · instead of ${s.current}` : " (empty now)"}</span>
          </div>
          {#if stats.length}
            <table>
              <tbody>
                {#each stats as st (st.key)}
                  <tr class:up={st.delta > 0} class:down={st.delta < 0}><td>{st.label}</td><td>{formatDelta(st)}</td></tr>
                {/each}
              </tbody>
            </table>
          {/if}
          {#if s.changes.length}
            <button class="link" onclick={() => (open[s.slot] = !open[s.slot])}>{open[s.slot] ? "Hide" : "Every change"} ({s.changes.length})</button>
            {#if open[s.slot]}<ul>{#each s.changes as c, i (i)}<li>{c}</li>{/each}</ul>{/if}
          {/if}
        </section>
      {/each}
      <details>
        <summary>Item text</summary>
        <ul class="lines">{#each item.lines as l, i (i)}<li class={l.kind}>{l.text}</li>{/each}</ul>
      </details>
    {:else}
      <p class="muted">Hover an item in the game, press Ctrl+C, then the hotkey.</p>
    {/if}
  </div>
  <footer>Calculated by Path of Building against the build open in the planner.</footer>
</div>

<style>
  :global(html), :global(body) { background: transparent; }
  .check { display: flex; flex-direction: column; height: 100vh; background: var(--bg); border: 1px solid var(--accent); box-sizing: border-box; color: var(--text); font-size: 13px; }
  header { display: flex; align-items: center; padding: 0.3rem 0.4rem 0.3rem 0.7rem; background: var(--panel-2); border-bottom: 1px solid var(--line); cursor: move; user-select: none; }
  .title { flex: 1; color: var(--accent); font-weight: 600; letter-spacing: 0.04em; }
  .close { padding: 0 0.5rem; font-size: 1.1rem; line-height: 1.3; }
  .body { flex: 1; overflow: auto; padding: 0.6rem 0.7rem; }
  .name { font-size: 1.05rem; font-weight: 700; }
  .name.unique { color: #c07a3c; }
  .name.rare { color: #d9c55a; }
  .name.magic { color: #8888ff; }
  .muted { color: var(--muted); }
  .err { color: var(--bad); }
  section.slot { margin-top: 0.6rem; border: 1px solid var(--line); border-left-width: 4px; border-radius: 6px; padding: 0.45rem 0.55rem; background: var(--panel); }
  section.upgrade { border-left-color: var(--good); }
  section.downgrade { border-left-color: var(--bad); }
  section.trade-off { border-left-color: var(--accent); }
  .slot-head { display: flex; gap: 0.5rem; align-items: baseline; flex-wrap: wrap; }
  .verdict { font-weight: 700; }
  .upgrade .verdict { color: var(--good); }
  .downgrade .verdict { color: var(--bad); }
  .trade-off .verdict { color: var(--accent); }
  table { width: 100%; border-collapse: collapse; margin-top: 0.3rem; }
  td { padding: 0.05rem 0; }
  td:last-child { text-align: right; font-variant-numeric: tabular-nums; }
  tr.up td:last-child { color: var(--good); }
  tr.down td:last-child { color: var(--bad); }
  button.link { margin-top: 0.3rem; font-size: 0.8rem; }
  ul { list-style: none; margin: 0.3rem 0 0; padding: 0; font-size: 0.78rem; color: var(--muted); }
  details { margin-top: 0.7rem; color: var(--muted); }
  ul.lines li { color: #9db0d8; }
  ul.lines li.implicit, ul.lines li.rune, ul.lines li.enchant { color: #b9a3e0; }
  footer { padding: 0.3rem 0.7rem; font-size: 0.7rem; color: var(--muted); border-top: 1px solid var(--line); }
</style>
