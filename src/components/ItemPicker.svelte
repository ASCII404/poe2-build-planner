<script lang="ts">
  // Every item that fits a slot: all uniques and all base types PoB knows,
  // with their pictures. Like PoB's unique and craft lists in one place.
  import { onMount } from "svelte";
  import type { ItemChoice } from "../lib/engine";
  import ItemArt from "./ItemArt.svelte";
  import { slotLabel } from "../lib/overview";

  interface Props {
    slot: string;
    busy: boolean;
    search: (query: string, slot: string, kind?: "unique" | "base") => Promise<{ items: ItemChoice[]; total: number }>;
    onPick: (choice: ItemChoice) => void;
    onClose: () => void;
  }
  let { slot, busy, search, onPick, onClose }: Props = $props();

  let query = $state("");
  let kind = $state<"all" | "unique" | "base">("all");
  let items = $state<ItemChoice[]>([]);
  let total = $state(0);
  let loading = $state(true);
  let timer: ReturnType<typeof setTimeout> | undefined;
  let seq = 0;
  let input: HTMLInputElement;

  function run(delay = 150) {
    clearTimeout(timer);
    timer = setTimeout(async () => {
      const mine = ++seq;
      loading = true;
      const r = await search(query, slot, kind === "all" ? undefined : kind);
      if (mine !== seq) return;
      items = r.items;
      total = r.total;
      loading = false;
    }, delay);
  }

  onMount(() => {
    run(0);
    input.focus();
  });

  const uniques = $derived(items.filter((i) => i.kind === "unique"));
  const bases = $derived(items.filter((i) => i.kind === "base"));
  const onKey = (e: KeyboardEvent) => {
    if (e.key === "Escape") onClose();
  };
</script>

<svelte:window onkeydown={onKey} />

<div class="backdrop" role="presentation" onclick={onClose}></div>
<div class="picker" role="dialog" aria-label="Choose an item for {slotLabel(slot)}">
  <header>
    <div class="title">Choose an item <span class="slot">{slotLabel(slot)}</span></div>
    <button class="close" onclick={onClose} aria-label="Close">✕</button>
  </header>
  <div class="controls">
    <input bind:this={input} bind:value={query} oninput={() => run()} placeholder="Search by name or type, e.g. quill, circlet, focus" spellcheck="false" />
    <div class="kinds">
      {#each [["all", "All"], ["unique", "Uniques"], ["base", "Base types"]] as [k, label] (k)}
        <button class:on={kind === k} onclick={() => { kind = k as typeof kind; run(0); }}>{label}</button>
      {/each}
    </div>
  </div>
  <div class="count">
    {#if loading}Searching…{:else}{total} item{total === 1 ? "" : "s"} fit this slot{total > items.length ? `, showing the first ${items.length}` : ""}{/if}
  </div>

  <div class="list">
    {#if !loading && items.length === 0}
      <p class="none">Nothing matches "{query}" for this slot.</p>
    {/if}
    {#if uniques.length}
      <h4>Uniques</h4>
      <div class="grid">
        {#each uniques as it (it.unique)}
          <button class="card unique" onclick={() => onPick(it)} disabled={busy}>
            <div class="art"><ItemArt item={{ name: it.name.split(",")[0], base: it.base, rarity: "UNIQUE" }} maxW={56} maxH={84} /></div>
            <div class="text">
              <div class="name">{it.name.split(",")[0]}</div>
              <div class="sub">{it.base}{#if it.level}{` · Lv ${it.level}`}{/if}</div>
            </div>
          </button>
        {/each}
      </div>
    {/if}
    {#if bases.length}
      <h4>Base types <span>{bases.every((b) => b.type?.startsWith("Transcendent Limb")) ? "(they have no modifiers: pick one to equip it)" : "(pick one to choose its modifiers)"}</span></h4>
      <div class="grid">
        {#each bases as it (it.base_id)}
          <button class="card" onclick={() => onPick(it)} disabled={busy}>
            <div class="art"><ItemArt item={{ name: it.base, base: it.base, rarity: "NORMAL" }} maxW={56} maxH={84} /></div>
            <div class="text">
              <div class="name">{it.name}</div>
              <div class="sub">{it.type}{#if it.level}{` · Lv ${it.level}`}{/if}</div>
              {#if it.implicit}<div class="imp">{it.implicit}</div>{/if}
            </div>
          </button>
        {/each}
      </div>
    {/if}
  </div>
</div>

<style>
  .backdrop { position: fixed; inset: 0; background: rgba(0, 0, 0, 0.55); z-index: 40; }
  .picker {
    position: fixed; z-index: 41; left: 50%; top: 50%; transform: translate(-50%, -50%);
    width: min(980px, 92vw); height: min(720px, 86vh); display: flex; flex-direction: column;
    background: var(--panel); border: 1px solid var(--line); border-radius: 10px; box-shadow: 0 20px 60px rgba(0, 0, 0, 0.6);
  }
  header { display: flex; align-items: center; padding: 0.8rem 1rem 0.4rem; }
  .title { font-weight: 600; font-size: 1.05rem; flex: 1; }
  .slot { color: var(--muted); font-weight: 500; margin-left: 0.4rem; }
  .close { background: none; border: 0; color: var(--muted); font-size: 1rem; cursor: pointer; }
  .controls { display: flex; gap: 0.6rem; padding: 0.3rem 1rem; }
  .controls input {
    flex: 1; background: var(--bg); color: var(--text); border: 1px solid var(--line); border-radius: 6px;
    padding: 0.45rem 0.6rem; font: inherit;
  }
  .controls input:focus { border-color: var(--accent); outline: 0; }
  .kinds { display: flex; gap: 0.25rem; }
  .kinds button { padding: 0.3rem 0.7rem; font-size: 0.82rem; }
  .kinds button.on { border-color: var(--accent); color: var(--accent); }
  .count { color: var(--muted); font-size: 0.78rem; padding: 0.3rem 1rem 0.5rem; }
  .list { flex: 1; overflow: auto; padding: 0 1rem 1rem; }
  h4 { margin: 0.6rem 0 0.4rem; font-size: 0.72rem; text-transform: uppercase; letter-spacing: 0.08em; color: var(--muted); }
  h4 span { text-transform: none; letter-spacing: 0; font-weight: 400; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(260px, 1fr)); gap: 0.4rem; }
  .card {
    display: flex; gap: 0.6rem; align-items: center; text-align: left; min-height: 4.4rem;
    background: var(--bg); border: 1px solid var(--line); border-radius: 6px; padding: 0.4rem 0.6rem;
    color: var(--text); font: inherit; cursor: pointer;
  }
  .card:hover { border-color: var(--accent); background: var(--panel-2); }
  .art { width: 56px; display: flex; justify-content: center; flex: none; }
  .text { min-width: 0; }
  .name { font-weight: 600; font-size: 0.88rem; }
  .card.unique .name { color: #c07a3c; }
  .sub { color: var(--muted); font-size: 0.75rem; }
  .imp { color: #9db0d8; font-size: 0.72rem; margin-top: 0.1rem; }
  .none { color: var(--muted); }
</style>
