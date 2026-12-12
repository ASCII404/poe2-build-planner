<script lang="ts">
  // Gear slots. Put an item in by pasting its text (in game: hover the item
  // and press Ctrl+C, then paste here) or by picking a unique.
  import type { EditorState, UniqueInfo } from "../lib/engine";
  import ItemArt from "./ItemArt.svelte";

  interface Props {
    slots: EditorState["items"]["slots"];
    busy: boolean;
    onEquip: (args: { text?: string; unique?: string; slot?: string }) => Promise<boolean>;
    onUnequip: (slot: string) => void;
    searchUniques: (query: string, slot?: string) => Promise<UniqueInfo[]>;
  }
  let { slots, busy, onEquip, onUnequip, searchUniques }: Props = $props();

  // The slot being edited, and how.
  let editing = $state<{ slot: string; mode: "paste" | "unique" } | null>(null);
  let pasteText = $state("");
  let query = $state("");
  let results = $state<UniqueInfo[]>([]);
  let searchTimer: ReturnType<typeof setTimeout> | undefined;

  function open(slot: string, mode: "paste" | "unique") {
    editing = { slot, mode };
    pasteText = "";
    query = "";
    results = [];
    if (mode === "unique") runSearch();
  }

  function runSearch() {
    clearTimeout(searchTimer);
    const slot = editing?.slot;
    searchTimer = setTimeout(async () => {
      results = await searchUniques(query, slot);
    }, 150);
  }

  async function equipPasted() {
    if (!editing) return;
    if (await onEquip({ text: pasteText, slot: editing.slot })) editing = null;
  }

  async function equipUnique(name: string) {
    if (!editing) return;
    if (await onEquip({ unique: name, slot: editing.slot })) editing = null;
  }

  const rarityClass = (r?: string) => (r ? r.toLowerCase() : "");
</script>

<div class="items">
  <p class="hint">
    To add an item from the game, hover it in game and press Ctrl+C, then use <b>Paste item</b> on a slot.
    You can also paste item text copied from Path of Building.
  </p>
  <div class="grid">
    {#each slots as s (s.slot)}
      <div class="slot">
        <div class="slot-head">
          <span class="slot-name">{s.slot}</span>
          <span class="spacer"></span>
          <button class="small" onclick={() => open(s.slot, "paste")} disabled={busy}>Paste item</button>
          <button class="small" onclick={() => open(s.slot, "unique")} disabled={busy}>Unique…</button>
          {#if s.item}
            <button class="small" onclick={() => onUnequip(s.slot)} disabled={busy}>Remove</button>
          {/if}
        </div>
        {#if s.item}
          <div class="item-body">
            <ItemArt item={s.item} maxW={64} maxH={110} />
            <div class="item-text">
              <div class="item-name {rarityClass(s.item.rarity)}">{s.item.name}</div>
              {#if s.item.base && s.item.base !== s.item.name}<div class="base">{s.item.base}</div>{/if}
              <ul>
                {#each s.item.lines as l, i (i)}
                  <li class={l.kind}>{l.text}</li>
                {/each}
              </ul>
            </div>
          </div>
        {:else}
          <div class="empty">Empty</div>
        {/if}

        {#if editing?.slot === s.slot}
          <div class="editor">
            {#if editing.mode === "paste"}
              <!-- svelte-ignore a11y_autofocus -->
              <textarea rows="7" autofocus bind:value={pasteText} placeholder={"Item Class: Helmets\nRarity: Rare\n..."}></textarea>
              <div class="row">
                <button class="primary small" onclick={equipPasted} disabled={busy || !pasteText.trim()}>Equip</button>
                <button class="small" onclick={() => (editing = null)}>Cancel</button>
              </div>
            {:else}
              <!-- svelte-ignore a11y_autofocus -->
              <input placeholder="Search uniques" bind:value={query} oninput={runSearch} autofocus />
              <ul class="results">
                {#each results as r (r.name)}
                  <li><button class="link" onclick={() => equipUnique(r.name)} disabled={busy}>{r.name}</button></li>
                {:else}
                  <li class="empty">No uniques found for this slot.</li>
                {/each}
              </ul>
              <button class="small" onclick={() => (editing = null)}>Close</button>
            {/if}
          </div>
        {/if}
      </div>
    {/each}
  </div>
</div>

<style>
  .items { padding: 1rem; overflow: auto; height: 100%; }
  .hint { color: var(--muted); font-size: 0.85rem; margin: 0 0 1rem; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(280px, 1fr)); gap: 0.75rem; }
  .slot { background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 0.7rem 0.8rem; }
  .slot-head { display: flex; align-items: center; gap: 0.35rem; margin-bottom: 0.4rem; }
  .slot-name { color: var(--muted); font-size: 0.75rem; text-transform: uppercase; letter-spacing: 0.05em; font-weight: 600; }
  .spacer { flex: 1; }
  .item-name { font-weight: 600; }
  .item-body { display: flex; gap: 0.7rem; align-items: flex-start; }
  .item-text { min-width: 0; flex: 1; }
  .item-name.unique { color: #c07a3c; }
  .item-name.rare { color: #d9c55a; }
  .item-name.magic { color: #8888ff; }
  .base { color: var(--muted); font-size: 0.85rem; }
  ul { list-style: none; margin: 0.4rem 0 0; padding: 0; font-size: 0.82rem; color: #9db0d8; }
  li.implicit, li.enchant, li.rune { color: #b9a3e0; }
  .empty { color: var(--muted); font-size: 0.85rem; }
  .editor { margin-top: 0.6rem; border-top: 1px solid var(--line); padding-top: 0.6rem; }
  textarea, input {
    width: 100%; background: var(--bg); color: var(--text); border: 1px solid var(--line);
    border-radius: 6px; padding: 0.4rem 0.5rem; font: inherit; font-size: 0.8rem;
  }
  textarea { font-family: ui-monospace, "Cascadia Mono", Consolas, monospace; }
  .row { display: flex; gap: 0.4rem; margin-top: 0.4rem; }
  .results { max-height: 220px; overflow: auto; margin: 0.4rem 0; }
  .results li { padding: 0.1rem 0; }
  button.small { padding: 0.15rem 0.5rem; font-size: 0.78rem; }
  button.link { color: #c07a3c; text-decoration: none; text-align: left; }
</style>
