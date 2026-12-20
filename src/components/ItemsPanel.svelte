<script lang="ts">
  // Gear slots, laid out like the Build overview's inventory: weapons (with
  // the same weapon set on show), armour, jewellery, flasks and charms, and
  // the slots only some classes get. Every slot is as tall as the tallest
  // one, so the grid stays even as items go in.
  import type { EditorState } from "../lib/engine";
  import { chooseItem, editMods, gearView, pasteItem } from "../lib/gearView.svelte";
  import { SLOT_GROUPS, hasMods, placeholderBase, placeholderIcon, slotLabel, slotWeaponSet, weaponSets, weaponSlot } from "../lib/overview";
  import ItemArt from "./ItemArt.svelte";
  import SlotIcon from "./SlotIcon.svelte";
  import { itemPicture, loadItemArt } from "../lib/itemArt.svelte";
  import { onMount } from "svelte";
  import KeywordText from "./KeywordText.svelte";
  import NotCounted from "./NotCounted.svelte";

  interface Props {
    slots: EditorState["items"]["slots"];
    busy: boolean;
    onUnequip: (slot: string) => void;
  }
  let { slots, busy, onUnequip }: Props = $props();

  onMount(() => {
    void loadItemArt();
  });
  type Entry = EditorState["items"]["slots"][number];
  const bySlot = $derived(new Map(slots.map((s) => [s.slot, s])));
  const sets = $derived(weaponSets((s) => bySlot.get(s)));
  $effect(() => {
    if (!sets.includes(gearView.weaponSet)) gearView.weaponSet = 1;
  });
  const groups = $derived(
    SLOT_GROUPS.map((g) => ({
      title: g.title,
      entries: g.slots
        .map((s) => bySlot.get(weaponSlot(s, gearView.weaponSet)))
        .filter((e): e is Entry => !!e && (!e.locked || !!e.item)),
    })).filter((g) => g.entries.length),
  );

  // Every slot gets the height of the tallest slot's content.
  let contentH = $state(0);
  const heights = new Map<Element, number>();
  const observer = new ResizeObserver((list) => {
    for (const r of list) heights.set(r.target, r.contentRect.height);
    contentH = Math.max(0, ...heights.values());
  });
  function measure(el: HTMLElement) {
    observer.observe(el);
    return { destroy: () => { observer.unobserve(el); heights.delete(el); contentH = Math.max(0, ...heights.values()); } };
  }

  const rarityClass = (r?: string) => (r ? r.toLowerCase() : "");
</script>

<div class="items" style="--slot-h:{contentH}px">
  <p class="hint">
    Use <b>Choose item</b> to pick from every unique and base type that fits a slot; a base type opens the crafter, where you
    choose its modifiers and see what each one does for your build. To add your own item from the game,
    hover it in game and press Ctrl+C, then use <b>Paste item</b>. Item text copied from Path of Building works too.
  </p>

  {#each groups as g (g.title)}
    <section>
      <div class="group-head">
        <h3>{g.title}</h3>
        {#if g.title === "Weapons"}
          <div class="sets" role="tablist" aria-label="Weapon set">
            {#each sets as n (n)}
              <button role="tab" aria-selected={gearView.weaponSet === n} class:on={gearView.weaponSet === n} onclick={() => (gearView.weaponSet = n)}
                title={n === 1 ? "Weapon set I (counted in the stats)" : `Weapon set ${"I".repeat(n)} (not counted in the stats)`}>
                Set {"I".repeat(n)}
              </button>
            {/each}
          </div>
          {#if gearView.weaponSet > 1}<span class="muted note">Only weapon set I is counted in the stats.</span>{/if}
        {/if}
      </div>
      <div class="grid">
        {#each g.entries as s (s.slot)}
          {@const ph = placeholderBase(s.slot)}
          <div class="slot" class:filled={!!s.item}>
            <div class="content" use:measure>
              <div class="slot-head">
                <span class="slot-name">{slotLabel(s.slot).replace(/ \(weapon set I+\)$/, "")}</span>
                <span class="spacer"></span>
                <button class="small" onclick={() => chooseItem(s.slot)} disabled={busy}>Choose item</button>
                <button class="small" onclick={() => pasteItem(s.slot)} disabled={busy}>Paste item</button>
                {#if s.item?.craft && hasMods(s.slot)}
                  <button class="small" onclick={() => editMods(s.slot, s.item!.craft!)} disabled={busy}>
                    {s.item.rarity === "NORMAL" ? "Add mods" : "Edit mods"}
                  </button>
                {/if}
                {#if s.item}
                  <button class="small" onclick={() => onUnequip(s.slot)} disabled={busy}>Remove</button>
                {/if}
              </div>
              {#if s.item}
                <div class="item-body">
                  <div class="art"><ItemArt item={s.item} maxW={64} maxH={110} /></div>
                  <div class="item-text">
                    <div class="item-name {rarityClass(s.item.rarity)}">{s.item.name}</div>
                    {#if s.item.base && s.item.base !== s.item.name}<div class="base">{s.item.base}</div>{/if}
                    <ul>
                      {#each s.item.lines as l, i (i)}
                        <li class={l.kind}><KeywordText text={l.text} />{#if l.unsupported}<NotCounted />{:else if l.extension}<NotCounted kind={l.extension} />{/if}</li>
                      {/each}
                    </ul>
                  </div>
                </div>
              {:else}
                <button class="item-body empty" onclick={() => chooseItem(s.slot)} disabled={busy} title="Choose an item for this slot">
                  <div class="art ghost">
                    {#if ph && itemPicture({ name: ph, base: ph, rarity: "NORMAL" }, 64, 110)}
                      <ItemArt item={{ name: ph, base: ph, rarity: "NORMAL" }} maxW={64} maxH={110} />
                    {:else if placeholderIcon(s.slot)}
                      <span class="outline"><SlotIcon kind={placeholderIcon(s.slot)!} /></span>
                    {/if}
                  </div>
                  <span>Empty</span>
                </button>
              {/if}
            </div>
          </div>
        {/each}
      </div>
    </section>
  {/each}
</div>

<style>
  .items { padding: 1rem 1.2rem; overflow: auto; height: 100%; box-sizing: border-box; }
  .hint { color: var(--muted); font-size: 0.85rem; margin: 0 0 0.6rem; max-width: 70rem; }
  section { margin-bottom: 0.9rem; }
  .group-head { display: flex; align-items: center; gap: 0.6rem; margin: 0 0 0.45rem; flex-wrap: wrap; }
  h3 { font-size: 0.72rem; text-transform: uppercase; letter-spacing: 0.08em; color: var(--muted); margin: 0; font-weight: 600; }
  .sets { display: flex; }
  .sets button { position: relative; border-radius: 0; padding: 0.12rem 0.6rem; font-size: 0.75rem; margin-left: -1px; }
  .sets button:first-child { border-radius: 6px 0 0 6px; margin-left: 0; }
  .sets button:last-child { border-radius: 0 6px 6px 0; }
  .sets button.on { color: var(--accent); border-color: var(--accent); z-index: 1; }
  .note { font-size: 0.75rem; }
  .muted { color: var(--muted); }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(300px, 100%), 1fr)); gap: 0.75rem; }
  .slot {
    background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 0.7rem 0.8rem;
    min-height: var(--slot-h); box-sizing: content-box;
  }
  .slot:not(.filled) { border-style: dashed; }
  .slot-head { display: flex; align-items: center; gap: 0.35rem; margin-bottom: 0.4rem; flex-wrap: wrap; row-gap: 0.3rem; }
  .slot-name { white-space: nowrap; color: var(--muted); font-size: 0.75rem; text-transform: uppercase; letter-spacing: 0.05em; font-weight: 600; }
  .spacer { flex: 1; }
  .item-body { display: flex; gap: 0.7rem; align-items: flex-start; }
  .art { width: 64px; min-height: 64px; flex: none; display: flex; justify-content: center; }
  .item-text { min-width: 0; flex: 1; }
  .item-name { font-weight: 600; }
  .item-name.unique { color: #c07a3c; }
  .item-name.rare { color: #d9c55a; }
  .item-name.magic { color: #8888ff; }
  .base { color: var(--muted); font-size: 0.85rem; }
  ul { list-style: none; margin: 0.4rem 0 0; padding: 0; font-size: 0.82rem; color: #9db0d8; }
  li.implicit, li.enchant, li.rune { color: #b9a3e0; }
  button.empty {
    width: 100%; align-items: center; background: none; border: 0; padding: 0; cursor: pointer;
    color: var(--muted); font: inherit; font-size: 0.85rem; text-align: left;
  }
  button.empty:hover:not(:disabled) { color: var(--text); }
  .ghost { opacity: 0.22; filter: grayscale(1); }
  .outline { color: #d8cbb8; display: flex; }
  button.empty:hover:not(:disabled) .ghost { opacity: 0.4; }
  button.small { padding: 0.15rem 0.5rem; font-size: 0.78rem; white-space: nowrap; }
</style>
