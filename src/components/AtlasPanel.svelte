<script lang="ts">
  import { ATLAS_STORAGE_KEY } from "../lib/atlasStore";
  // The Atlas passive tree: plan which Atlas passives to take. The data is
  // copied from the player's own game install (npm run extract-atlas, then
  // scripts/convert-atlas.py). Allocation is kept in this browser's storage.
  import { onMount } from "svelte";
  import type { TreeNode } from "../lib/engine";
  import { loadAtlas, neighbours, pathTo, pointsByTree, withoutNode, type AtlasData, type AtlasNode } from "../lib/atlas";
  import { prepareTree, searchNodes, type PreparedTree } from "../lib/tree";
  import { atlasSheets, TreeArt, atlasFrameName, atlasIconNames } from "../lib/treeArt";
  import TreeView from "./TreeView.svelte";
  import DevNote from "./DevNote.svelte";

  const STORAGE_KEY = ATLAS_STORAGE_KEY;
  // Points the core Atlas tree needs to be filled in 1.0 (patch notes).
  const CORE_POINTS = 75;

  let data = $state.raw<AtlasData | null>(null);
  let tree = $state.raw<PreparedTree | null>(null);
  let art = $state.raw<TreeArt | null>(null);
  let missing = $state(false);
  let allocated = $state.raw(new Set<number>());
  let hover = $state<{ node: AtlasNode; x: number; y: number } | null>(null);
  let search = $state("");

  const adj = $derived(data ? neighbours(data) : new Map<number, number[]>());
  const roots = $derived(data?.roots ?? []);
  const shown = $derived(new Set([...allocated, ...roots]));
  const pathSet = $derived(new Set(hover && !shown.has(hover.node.id) ? pathTo(hover.node.id, allocated, roots, adj) : []));
  const points = $derived(data ? pointsByTree(data, allocated) : new Map<string, number>());
  const highlight = $derived(tree ? searchNodes(tree.main, search) : new Set<number>());

  // The search's matches as a list: passives with the same name and tree are
  // one row (with a count), and picking a row again moves to the next one.
  interface Match { key: string; name: string; tree: string; stat: string; nodes: AtlasNode[]; taken: number }
  const matches = $derived.by(() => {
    if (!data || !highlight.size) return [] as Match[];
    const rows = new Map<string, Match>();
    for (const n of data.nodes) {
      if (!highlight.has(n.id) || roots.includes(n.id)) continue;
      const name = n.name || n.skill_id;
      const key = `${name}\u0000${n.subtree ?? ""}`;
      let row = rows.get(key);
      if (!row) {
        row = { key, name, tree: n.subtree ?? "Core", stat: n.stats[0] ?? "", nodes: [], taken: 0 };
        rows.set(key, row);
      }
      row.nodes.push(n);
      if (allocated.has(n.id)) row.taken += 1;
    }
    const rank = (t: string) => (t === "Notable" || t === "Keystone" ? 0 : 1);
    return [...rows.values()].sort((a, b) => rank(a.nodes[0].type) - rank(b.nodes[0].type) || a.name.localeCompare(b.name));
  });
  let listOpen = $state(false);
  let active = $state(0);
  let nextOf = new Map<string, number>();
  let view = $state<ReturnType<typeof TreeView>>();
  let focused = $state<number | null>(null);

  $effect(() => {
    void search;
    active = 0;
    nextOf = new Map();
    focused = null;
  });

  function pick(row: Match) {
    const i = (nextOf.get(row.key) ?? 0) % row.nodes.length;
    nextOf.set(row.key, i + 1);
    view?.focusOn(row.nodes[i]);
    focused = row.nodes[i].id;
    // Close the list so it doesn't cover the passive; typing, a click in the
    // box or the arrow keys open it again.
    listOpen = false;
  }

  function onSearchKey(e: KeyboardEvent) {
    if (e.key === "Escape") {
      listOpen = false;
    } else if (e.key === "ArrowDown" && matches.length) {
      e.preventDefault();
      listOpen = true;
      active = (active + 1) % matches.length;
    } else if (e.key === "ArrowUp" && matches.length) {
      e.preventDefault();
      active = (active - 1 + matches.length) % matches.length;
    } else if (e.key === "Enter" && matches[active]) {
      pick(matches[active]);
    }
  }

  onMount(async () => {
    const loaded = await loadAtlas();
    if (!loaded) {
      missing = true;
      return;
    }
    data = loaded;
    tree = prepareTree(loaded);
    try {
      const saved = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "[]") as number[];
      const ids = new Set(loaded.nodes.map((n) => n.id));
      allocated = new Set(saved.filter((id) => ids.has(id)));
    } catch {
      allocated = new Set();
    }
    const a = new TreeArt(atlasSheets());
    if (await a.init()) art = a;
  });

  function save(next: Set<number>) {
    allocated = next;
    localStorage.setItem(STORAGE_KEY, JSON.stringify([...next]));
  }

  function toggle(n: TreeNode) {
    if (!data || roots.includes(n.id)) return;
    if (allocated.has(n.id)) {
      save(withoutNode(n.id, allocated, roots, adj));
    } else {
      const path = pathTo(n.id, allocated, roots, adj);
      if (path.length) save(new Set([...allocated, ...path]));
    }
  }

  function reset() {
    if (confirm("Remove every Atlas passive you've taken?")) save(new Set());
  }

  const onHover = (n: TreeNode | null, x: number, y: number) => (hover = n ? { node: n as AtlasNode, x, y } : null);
</script>

<div class="atlas">
  {#if missing}
    <div class="placeholder">
      <h2>Atlas tree</h2>
      <p>GGG doesn't publish the PoE2 Atlas tree, so it's read from your own game install.</p>
      <p>Press <b>Game data</b> at the top and import from your Path of Exile 2 folder. The app only reads the game's files.</p>
      <DevNote block>
        From a source checkout you can also run <code>npm run extract-atlas -- "&lt;your Path of Exile 2 folder&gt;"</code>, then
        <code>python3 scripts/convert-atlas.py atlas-export</code>.
      </DevNote>
    </div>
  {:else if tree && data}
    <div class="tools">
      <div class="search">
        <input
          placeholder="Search Atlas passives (e.g. breach, rarity)"
          bind:value={search}
          onfocus={() => (listOpen = true)}
          onclick={() => (listOpen = true)}
          oninput={() => (listOpen = true)}
          onblur={() => (listOpen = false)}
          onkeydown={onSearchKey}
          role="combobox"
          aria-expanded={listOpen && matches.length > 0}
          aria-controls="atlas-matches"
        />
        {#if listOpen && search.trim().length >= 2}
          <ul class="matches" id="atlas-matches" role="listbox">
            {#each matches as row, i (row.key)}
              <li role="option" aria-selected={i === active}>
                <button
                  class:active={i === active}
                  onmousedown={(e) => e.preventDefault()}
                  onclick={() => { active = i; pick(row); }}
                  title={row.nodes.length > 1 ? "Click again to go to the next one" : "Show it on the tree"}
                >
                  <span class="m-name">{row.name}{#if row.nodes.length > 1}<span class="m-count"> ×{row.nodes.length}</span>{/if}</span>
                  <span class="m-tree">{row.tree}{row.taken ? ` · ${row.taken} taken` : ""}</span>
                  {#if row.stat && row.stat !== row.name}<span class="m-stat">{row.stat}</span>{/if}
                </button>
              </li>
            {:else}
              <li class="m-none">No Atlas passive matches “{search.trim()}”</li>
            {/each}
          </ul>
        {/if}
      </div>
      {#if search.trim().length >= 2}<span class="muted">{highlight.size} found</span>{/if}
      <span class="spacer"></span>
      <span class="points">
        Core <b>{points.get("Core") ?? 0} / {CORE_POINTS}</b>
        {#each data.subtrees as s (s.id)}
          {#if (points.get(s.id) ?? 0) > 0}· {s.id} <b>{points.get(s.id)}</b>{/if}
        {/each}
      </span>
      <button onclick={reset} disabled={allocated.size === 0}>Reset</button>
    </div>
    <div class="area">
      <TreeView
        bind:this={view}
        nodes={tree.main}
        edges={tree.mainEdges}
        allocated={shown}
        {highlight}
        focus={focused}
        path={pathSet}
        {art}
        frameFor={atlasFrameName}
        iconFor={atlasIconNames}
        fitKey="atlas"
        onToggle={toggle}
        {onHover}
      />
      <div class="legend">Click a passive to take or remove it · each league tree has its own points</div>
    </div>
  {:else}
    <p class="muted pad">Loading the Atlas tree…</p>
  {/if}
</div>

{#if hover}
  <div class="tooltip" style="left: {Math.min(hover.x + 16, innerWidth - 340)}px; top: {Math.min(hover.y + 16, innerHeight - 200)}px">
    <div class="tt-name">{hover.node.name || (roots.includes(hover.node.id) ? "Start" : hover.node.skill_id)}</div>
    <div class="tt-type">{hover.node.type}{hover.node.subtree ? ` · ${hover.node.subtree} tree` : " · Core tree"}</div>
    {#each hover.node.stats as line, i (i)}<div class="tt-stat">{line}</div>{/each}
    {#if pathSet.size > 1}<div class="tt-note">Takes {pathSet.size} points</div>{/if}
  </div>
{/if}

<style>
  .atlas { flex: 1; display: flex; flex-direction: column; min-height: 0; position: relative; }
  /* The tree fills the whole tab; its toolbar floats on top of it. */
  .tools {
    position: absolute; top: 0; left: 0; right: 0; z-index: 2;
    display: flex; gap: 0.5rem; align-items: center; padding: 0.5rem 1rem; pointer-events: none;
  }
  .tools > * { pointer-events: auto; }
  .tools .spacer { pointer-events: none; }
  .tools .muted, .tools .points { background: rgba(17, 16, 18, 0.8); padding: 0.15rem 0.45rem; border-radius: 4px; }
  .tools input { width: 280px; background: var(--bg); color: var(--text); border: 1px solid var(--line); border-radius: 6px; padding: 0.3rem 0.5rem; font: inherit; }
  .spacer { flex: 1; }
  .search { position: relative; }
  .matches {
    position: absolute; top: calc(100% + 4px); left: 0; width: 360px; max-height: min(60vh, 420px); overflow-y: auto;
    margin: 0; padding: 0.25rem; list-style: none; z-index: 3;
    background: rgba(17, 16, 18, 0.97); border: 1px solid var(--line); border-radius: 6px;
  }
  .matches button {
    display: flex; flex-direction: column; align-items: flex-start; gap: 0.05rem; width: 100%; text-align: left;
    background: none; border: 0; border-radius: 4px; padding: 0.35rem 0.5rem; color: var(--text); font: inherit; cursor: pointer;
  }
  .matches button:hover, .matches button.active { background: var(--panel); }
  .m-name { font-size: 0.85rem; }
  .m-count, .m-tree { color: var(--muted); font-size: 0.75rem; }
  .m-stat { color: #9db0d8; font-size: 0.75rem; }
  .m-none { color: var(--muted); font-size: 0.82rem; padding: 0.4rem 0.5rem; }
  .points { color: var(--muted); font-size: 0.85rem; }
  .points b { color: var(--text); }
  .area { position: absolute; inset: 0; }
  .legend { position: absolute; left: 0.8rem; bottom: 0.6rem; color: var(--muted); font-size: 0.75rem; pointer-events: none; }
  .muted { color: var(--muted); font-size: 0.85rem; }
  .pad { padding: 1rem; }
  .placeholder { margin: auto; max-width: 560px; text-align: center; color: var(--muted); }
  .placeholder h2 { color: var(--text); }
  .placeholder code { color: var(--accent); }
  .tooltip {
    position: fixed; z-index: 10; width: 320px; pointer-events: none;
    background: rgba(17, 16, 18, 0.96); border: 1px solid var(--accent); border-radius: 6px; padding: 0.6rem 0.75rem; font-size: 0.82rem;
  }
  .tt-name { font-weight: 600; color: var(--text); }
  .tt-type { color: var(--muted); font-size: 0.75rem; margin-bottom: 0.3rem; }
  .tt-stat { color: #9db0d8; }
  .tt-note { color: var(--muted); margin-top: 0.35rem; font-size: 0.78rem; }
</style>
