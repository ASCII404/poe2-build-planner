<script lang="ts">
  // Gear slots. Put an item in by choosing from every item that fits the
  // slot (uniques and base types), or by pasting its text (in game: hover
  // the item and press Ctrl+C, then paste here).
  import type { EditorState, EquipArgs, ItemChoice } from "../lib/engine";
  import SlotSilhouette from "./SlotSilhouette.svelte";
  import ItemArt from "./ItemArt.svelte";
  import ItemPicker from "./ItemPicker.svelte";
  import ItemCrafter from "./ItemCrafter.svelte";
  import KeywordText from "./KeywordText.svelte";
  import NotCounted from "./NotCounted.svelte";
  import type { CraftSpec } from "../lib/engine";

  interface Props {
    slots: EditorState["items"]["slots"];
    busy: boolean;
    onEquip: (args: EquipArgs) => Promise<boolean>;
    onUnequip: (slot: string) => void;
    searchItems: (query: string, slot?: string, kind?: "unique" | "base") => Promise<{ items: ItemChoice[]; total: number }>;
    stats: Record<string, number>;
  }
  let { slots, busy, onEquip, onUnequip, searchItems, stats }: Props = $props();

  // The crafter, open on a base type (new item) or an item made there before.
  let crafting = $state<{ slot: string; baseId: string; initial?: CraftSpec } | null>(null);

  // The slot being edited, and how.
  let editing = $state<{ slot: string; mode: "paste" | "pick" } | null>(null);
  let pasteText = $state("");

  function open(slot: string, mode: "paste" | "pick") {
    editing = { slot, mode };
    pasteText = "";
  }

  async function equipPasted() {
    if (!editing) return;
    if (await onEquip({ text: pasteText, slot: editing.slot })) editing = null;
  }

  async function equipChoice(choice: ItemChoice) {
    if (!editing) return;
    if (choice.kind === "base" && choice.base_id) {
      // Base types open the crafter to pick their modifiers.
      crafting = { slot: editing.slot, baseId: choice.base_id };
      editing = null;
      return;
    }
    const args: EquipArgs = { unique: choice.unique };
    if (await onEquip({ ...args, slot: editing.slot })) editing = null;
  }

  const rarityClass = (r?: string) => (r ? r.toLowerCase() : "");
</script>

{#if crafting}
  <ItemCrafter
    slot={crafting.slot}
    baseId={crafting.baseId}
    initial={crafting.initial}
    {busy}
    {stats}
    onEquip={(text) => onEquip({ text, slot: crafting!.slot })}
    onClose={() => (crafting = null)} />
{/if}

{#if editing?.mode === "pick"}
  <ItemPicker slot={editing.slot} {busy} search={searchItems} onPick={equipChoice} onClose={() => (editing = null)} />
{/if}

<div class="items">
  <p class="hint">
    Use <b>Choose item…</b> to pick from every unique and base type that fits a slot; a base type opens the crafter, where you
    choose its modifiers and see what each one does for your build. To add your own item from the game,
    hover it in game and press Ctrl+C, then use <b>Paste item</b>. Item text copied from Path of Building works too.
  </p>
  <div class="grid">
    {#each slots as s (s.slot)}
      <div class="slot">
        <div class="slot-head">
          <span class="slot-name">{s.slot}</span>
          <span class="spacer"></span>
          <button class="small" onclick={() => open(s.slot, "paste")} disabled={busy}>Paste item</button>
          <button class="small" onclick={() => open(s.slot, "pick")} disabled={busy}>Choose item…</button>
          {#if s.item?.craft}
            <button class="small" onclick={() => (crafting = { slot: s.slot, baseId: s.item!.craft!.base_id, initial: s.item!.craft })} disabled={busy}>
              {s.item.rarity === "NORMAL" ? "Add mods" : "Edit mods"}
            </button>
          {/if}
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
                  <li class={l.kind}><KeywordText text={l.text} />{#if l.unsupported}<NotCounted />{/if}</li>
                {/each}
              </ul>
            </div>
          </div>
        {:else}
          <div class="empty"><SlotSilhouette slot={s.slot} width={64} height={72} /><span>Empty</span></div>
        {/if}

        {#if editing?.slot === s.slot && editing.mode === "paste"}
          <div class="editor">
            {#if editing.mode === "paste"}
              <!-- svelte-ignore a11y_autofocus -->
              <textarea rows="7" autofocus bind:value={pasteText} placeholder={"Item Class: Helmets\nRarity: Rare\n..."}></textarea>
              <div class="row">
                <button class="primary small" onclick={equipPasted} disabled={busy || !pasteText.trim()}>Equip</button>
                <button class="small" onclick={() => (editing = null)}>Cancel</button>
              </div>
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
  .slot-head { display: flex; align-items: center; gap: 0.35rem; margin-bottom: 0.4rem; flex-wrap: wrap; row-gap: 0.3rem; }
  .slot-name { white-space: nowrap; color: var(--muted); font-size: 0.75rem; text-transform: uppercase; letter-spacing: 0.05em; font-weight: 600; }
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
  .empty { display: flex; align-items: center; gap: 0.7rem; color: var(--muted); font-size: 0.85rem; }
  .empty :global(.silhouette) { color: #5a5040; }
  .editor { margin-top: 0.6rem; border-top: 1px solid var(--line); padding-top: 0.6rem; }
  textarea {
    width: 100%; background: var(--bg); color: var(--text); border: 1px solid var(--line);
    border-radius: 6px; padding: 0.4rem 0.5rem; font: inherit; font-size: 0.8rem;
  }
  textarea { font-family: ui-monospace, "Cascadia Mono", Consolas, monospace; }
  .row { display: flex; gap: 0.4rem; margin-top: 0.4rem; }
  button.small { padding: 0.15rem 0.5rem; font-size: 0.78rem; white-space: nowrap; }
</style>
