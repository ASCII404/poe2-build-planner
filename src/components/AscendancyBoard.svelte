<script lang="ts">
  // Every ascendancy of the class side by side, each on its own tree. The
  // first passive taken in one picks that ascendancy; the others are locked
  // until the ascendancy is reset.
  import type { TreeNode } from "../lib/engine";
  import type { AscendancyCard } from "../lib/ascendancy";
  import type { TreeArt } from "../lib/treeArt";
  import TreeView from "./TreeView.svelte";

  interface Props {
    cards: AscendancyCard[];
    allocated: Set<number>;
    highlight: Set<number>;
    path: Set<number>;
    art: TreeArt | null;
    busy: boolean;
    pointsUsed: number;
    pointsMax: number;
    onToggle: (node: TreeNode) => void;
    onPick: (id: number) => void;
    onReset: () => void;
    onHover: (node: TreeNode | null, x: number, y: number) => void;
  }

  let { cards, allocated, highlight, path, art, busy, pointsUsed, pointsMax, onToggle, onPick, onReset, onHover }: Props = $props();
</script>

{#if cards.length}
  <div class="board" style="--cols: {cards.length}">
    {#each cards as c (c.name)}
      <div class="card" class:chosen={c.state === "chosen"} class:locked={c.state === "locked"}>
        <div class="card-head">
          <span class="name">{c.name}</span>
          {#if c.state === "chosen"}
            <span class="tag">Chosen · {pointsUsed} / {pointsMax}</span>
          {:else if c.state === "locked"}
            <span class="tag">Locked</span>
          {:else}
            <button class="link" onclick={() => onPick(c.id)} disabled={busy} title="Choose this ascendancy without taking a passive yet">Choose</button>
          {/if}
        </div>
        <div class="card-tree" inert={c.state === "locked"}>
          <TreeView
            nodes={c.nodes}
            edges={c.edges}
            {allocated}
            {highlight}
            {path}
            {art}
            centreArt={c.art}
            fitKey={`asc:${c.name}`}
            {onToggle}
            {onHover}
          />
        </div>
        {#if c.state === "locked"}
          <div class="lock">
            <p>You're building another ascendancy.</p>
            <button onclick={onReset} disabled={busy}>Reset ascendancy</button>
          </div>
        {/if}
      </div>
    {/each}
  </div>
{:else}
  <p class="muted pad">This class has no ascendancies in Path of Building yet.</p>
{/if}

<style>
  .board {
    position: absolute;
    inset: 0;
    display: grid;
    grid-template-columns: repeat(var(--cols), minmax(0, 1fr));
    gap: 0.5rem;
    padding: 3.2rem 0.5rem 0.5rem;
  }
  .card {
    position: relative;
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    border: 1px solid var(--line);
    border-radius: 8px;
    overflow: hidden;
    background: #0f0f12;
  }
  .card.chosen { border-color: var(--accent); }
  .card-head {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.35rem 0.6rem;
    background: var(--panel);
    border-bottom: 1px solid var(--line);
  }
  .name { font-weight: 600; }
  .chosen .name { color: var(--accent); }
  .tag { margin-left: auto; color: var(--muted); font-size: 0.8rem; }
  .chosen .tag { color: var(--accent); }
  .card-head .link { margin-left: auto; }
  .card-tree { flex: 1; position: relative; min-height: 0; }
  .locked .card-tree { filter: grayscale(1) brightness(0.45); }
  .lock {
    position: absolute;
    inset: 2.2rem 0 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 0.5rem;
    text-align: center;
    pointer-events: none;
  }
  .lock p { margin: 0; color: var(--text); text-shadow: 0 1px 3px #000; }
  .lock button { pointer-events: auto; }
  .muted { color: var(--muted); font-size: 0.85rem; }
  .pad { padding: 1rem; }
</style>
