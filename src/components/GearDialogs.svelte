<script lang="ts">
  // The item dialogs both gear tabs open in place: choose from every item
  // that fits a slot (a base type goes on to the crafter), or paste an
  // item's text (in game: hover the item and press Ctrl+C).
  import type { CraftSpec, EquipArgs, ItemChoice } from "../lib/engine";
  import { gearView } from "../lib/gearView.svelte";
  import { slotLabel } from "../lib/overview";
  import ItemCrafter from "./ItemCrafter.svelte";
  import ItemPicker from "./ItemPicker.svelte";

  interface Props {
    busy: boolean;
    onEquip: (args: EquipArgs) => Promise<boolean>;
    searchItems: (query: string, slot?: string, kind?: "unique" | "base") => Promise<{ items: ItemChoice[]; total: number }>;
    stats: Record<string, number>;
  }
  let { busy, onEquip, searchItems, stats }: Props = $props();

  let pasteText = $state("");
  $effect(() => {
    if (gearView.editing?.mode === "paste") pasteText = "";
  });

  async function equipChoice(choice: ItemChoice) {
    const slot = gearView.editing?.slot;
    if (!slot) return;
    if (choice.kind === "base" && choice.base_id && choice.type?.startsWith("Transcendent Limb")) {
      // Limbs have no modifiers to choose (none in game data PoB has), so they go straight in.
      if (await onEquip({ base_id: choice.base_id, slot })) gearView.editing = null;
      return;
    }
    if (choice.kind === "base" && choice.base_id) {
      // Base types open the crafter to pick their modifiers.
      gearView.crafting = { slot, baseId: choice.base_id };
      gearView.editing = null;
      return;
    }
    if (await onEquip({ unique: choice.unique, slot })) gearView.editing = null;
  }

  async function equipPasted() {
    const slot = gearView.editing?.slot;
    if (slot && (await onEquip({ text: pasteText, slot }))) gearView.editing = null;
  }
  const close = () => (gearView.editing = null);
  const crafting = $derived(gearView.crafting as { slot: string; baseId: string; initial?: CraftSpec } | null);
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && gearView.editing?.mode === "paste" && close()} />

{#if crafting}
  <ItemCrafter
    slot={crafting.slot}
    baseId={crafting.baseId}
    initial={crafting.initial}
    {busy}
    {stats}
    onEquip={(text) => onEquip({ text, slot: crafting.slot })}
    onClose={() => (gearView.crafting = null)} />
{/if}

{#if gearView.editing?.mode === "pick"}
  <ItemPicker slot={gearView.editing.slot} {busy} search={searchItems} onPick={equipChoice} onClose={close} />
{:else if gearView.editing?.mode === "paste"}
  <div class="backdrop" role="presentation" onclick={close}></div>
  <div class="paste" role="dialog" aria-label="Paste an item for {slotLabel(gearView.editing.slot)}">
    <header>
      <div class="title">Paste an item <span class="slot">{slotLabel(gearView.editing.slot)}</span></div>
      <button class="close" onclick={close} aria-label="Close">✕</button>
    </header>
    <p class="hint">In game, hover the item and press Ctrl+C, then paste it here. Item text copied from Path of Building works too.</p>
    <!-- svelte-ignore a11y_autofocus -->
    <textarea rows="12" autofocus bind:value={pasteText} placeholder={"Item Class: Helmets\nRarity: Rare\n..."}></textarea>
    <div class="row">
      <button class="primary" onclick={equipPasted} disabled={busy || !pasteText.trim()}>Equip</button>
      <button onclick={close}>Cancel</button>
    </div>
  </div>
{/if}

<style>
  .backdrop { position: fixed; inset: 0; background: rgba(0, 0, 0, 0.55); z-index: 40; }
  .paste {
    position: fixed; z-index: 41; left: 50%; top: 50%; transform: translate(-50%, -50%);
    width: min(560px, 92vw); display: flex; flex-direction: column; gap: 0.5rem; padding: 0.8rem 1rem 1rem;
    background: var(--panel); border: 1px solid var(--line); border-radius: 10px; box-shadow: 0 20px 60px rgba(0, 0, 0, 0.6);
  }
  header { display: flex; align-items: center; }
  .title { font-weight: 600; font-size: 1.05rem; flex: 1; }
  .slot { color: var(--muted); font-weight: 500; margin-left: 0.4rem; }
  .close { background: none; border: 0; color: var(--muted); font-size: 1rem; cursor: pointer; }
  .hint { color: var(--muted); font-size: 0.82rem; margin: 0; }
  textarea {
    width: 100%; box-sizing: border-box; background: var(--bg); color: var(--text); border: 1px solid var(--line);
    border-radius: 6px; padding: 0.4rem 0.5rem; font-family: ui-monospace, "Cascadia Mono", Consolas, monospace; font-size: 0.8rem;
  }
  .row { display: flex; gap: 0.4rem; }
</style>
