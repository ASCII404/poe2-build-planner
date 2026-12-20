<script lang="ts">
  // Make an item from a base type with the mods you want, like Path of
  // Building's crafter: prefixes and suffixes from the real mod pool for the
  // base, a tier for each (the best one the item level allows by default)
  // and where the roll sits in that tier's range. Shows what the item and
  // each mod change in the build before you equip it.
  import { onMount } from "svelte";
  import { slotLabel } from "../lib/overview";
  import {
    editor,
    type CraftOptions,
    type CraftPreview,
    type CraftSpec,
    type ModSeries,
    type ModTier,
  } from "../lib/engine";
  import { DEFAULT_ITEM_LEVEL, defaultTier, firstRange, rangeForValue, rollText, tiersFor, usedGroups } from "../lib/craft";
  import { impactList } from "../lib/overview";
  import ItemArt from "./ItemArt.svelte";
  import KeywordText from "./KeywordText.svelte";
  import NotCounted from "./NotCounted.svelte";

  type Kind = "prefixes" | "suffixes";

  interface Props {
    slot: string;
    baseId: string;
    /** Settings of an item made here before, to edit it. */
    initial?: CraftSpec;
    busy: boolean;
    stats: Record<string, number>;
    onEquip: (text: string) => Promise<boolean>;
    onClose: () => void;
  }
  let { slot, baseId, initial, busy, stats, onEquip, onClose }: Props = $props();

  let options = $state<CraftOptions | null>(null);
  let loadError = $state("");
  let spec = $state<CraftSpec>({ base_id: "", rarity: "RARE", item_level: DEFAULT_ITEM_LEVEL, prefixes: [], suffixes: [] });
  let preview = $state<CraftPreview | null>(null);
  let previewError = $state("");

  onMount(async () => {
    spec = initial
      ? { ...initial, item_level: initial.item_level ?? DEFAULT_ITEM_LEVEL, prefixes: [...initial.prefixes], suffixes: [...initial.suffixes] }
      : { base_id: baseId, rarity: "RARE", item_level: DEFAULT_ITEM_LEVEL, prefixes: [], suffixes: [] };
    try {
      options = await editor.craftOptions(spec.base_id);
      if (options.magic_only) setRarity("MAGIC");
    } catch (e) {
      loadError = String(e);
    }
  });

  // Which series and tier each mod id belongs to.
  const index = $derived.by(() => {
    const m = new Map<string, { series: ModSeries; tier: ModTier }>();
    for (const list of [options?.prefixes ?? [], options?.suffixes ?? []]) {
      for (const series of list) for (const tier of series.tiers) m.set(tier.mod_id, { series, tier });
    }
    return m;
  });
  const seriesOf = (id: string) => index.get(id)?.series;
  const ilvl = $derived(spec.item_level ?? DEFAULT_ITEM_LEVEL);
  const limit = $derived(spec.rarity === "MAGIC" ? 1 : 3);

  // Preview: recalculated a moment after each change.
  let timer: ReturnType<typeof setTimeout> | undefined;
  let seq = 0;
  $effect(() => {
    const snapshot = JSON.parse(JSON.stringify(spec)) as CraftSpec;
    if (!options) return;
    clearTimeout(timer);
    timer = setTimeout(async () => {
      const mine = ++seq;
      try {
        const r = await editor.craftPreview(snapshot, slot);
        if (mine === seq) { preview = r; previewError = ""; }
      } catch (e) {
        if (mine === seq) previewError = String(e);
      }
    }, 250);
  });

  function setRarity(r: "MAGIC" | "RARE") {
    spec.rarity = r;
    const max = r === "MAGIC" ? 1 : 3;
    spec.prefixes = spec.prefixes.slice(0, max);
    spec.suffixes = spec.suffixes.slice(0, max);
  }

  // Series that can still be added to this list (or swapped in at `at`).
  function choices(kind: Kind, at?: number): ModSeries[] {
    const list = (kind === "prefixes" ? options?.prefixes : options?.suffixes) ?? [];
    const used = usedGroups(spec, seriesOf, at === undefined ? undefined : { kind, index: at });
    return list.filter((s) => (!s.group || !used.has(s.group)) && tiersFor(s, ilvl).length > 0);
  }

  function addMod(kind: Kind, key: string) {
    const series = choices(kind).find((s) => s.key === key);
    if (!series) return;
    spec[kind] = [...spec[kind], { mod_id: defaultTier(series, ilvl).mod_id, range: 0.5 }];
  }

  function changeSeries(kind: Kind, i: number, key: string) {
    const series = choices(kind, i).find((s) => s.key === key);
    if (!series) return;
    spec[kind][i] = { mod_id: defaultTier(series, ilvl).mod_id, range: spec[kind][i].range };
  }

  function setTier(kind: Kind, i: number, modId: string) {
    spec[kind][i] = { ...spec[kind][i], mod_id: modId };
  }

  function setRange(kind: Kind, i: number, range: number) {
    spec[kind][i] = { ...spec[kind][i], range: Math.max(0, Math.min(1, range)) };
  }

  function removeMod(kind: Kind, i: number) {
    spec[kind] = spec[kind].filter((_, j) => j !== i);
  }

  function setItemLevel(e: Event) {
    const v = parseInt((e.currentTarget as HTMLInputElement).value, 10);
    if (!Number.isFinite(v)) return;
    spec.item_level = Math.max(1, Math.min(100, v));
  }

  // What the whole item changes against what the slot holds now. The stats
  // after equipping are the current ones plus the changes.
  const after = $derived(
    preview?.deltas ? { ...stats, ...Object.fromEntries(Object.entries(preview.deltas).map(([k, d]) => [k, (stats[k] ?? 0) + d])) } : stats,
  );
  const itemImpact = $derived(preview?.deltas ? impactList(preview.deltas, after) : []);
  const modImpact = (kind: Kind, i: number) => {
    const m = preview?.mods.find((x) => x.kind === kind && x.index === i + 1);
    return m?.deltas ? impactList(m.deltas, after) : [];
  };

  let saving = $state(false);
  async function equip() {
    if (!preview) return;
    saving = true;
    const ok = await onEquip(preview.text);
    saving = false;
    if (ok) onClose();
  }

  // Escape closes the crafter, but not while a list or field has focus
  // (Escape there just closes the list).
  const onKey = (e: KeyboardEvent) => {
    const t = e.target as HTMLElement | null;
    if (e.key === "Escape" && !(t && ["SELECT", "INPUT"].includes(t.tagName))) onClose();
  };
  const pct = (r: number) => Math.round(r * 100);
</script>

<svelte:window onkeydown={onKey} />

<div class="backdrop" role="presentation" onclick={onClose}></div>
<div class="crafter" role="dialog" aria-label="Craft an item for {slotLabel(slot)}">
  <header>
    <div class="title">Craft an item <span class="slot">{slotLabel(slot)}</span></div>
    <button class="close" onclick={onClose} aria-label="Close">✕</button>
  </header>

  {#if loadError}
    <p class="err pad">{loadError}</p>
  {:else if !options}
    <p class="muted pad">Loading the mod pool…</p>
  {:else}
    <div class="body">
      <div class="left">
        <div class="settings">
          <div class="base">
            <ItemArt item={{ name: options.base, base: options.base, rarity: "NORMAL" }} maxW={48} maxH={72} />
            <div>
              <div class="base-name">{options.base}</div>
              <div class="muted small">{options.type}{#if options.implicit} · {options.implicit}{/if}</div>
            </div>
          </div>
          <div class="row">
            <div class="seg">
              <button class:on={spec.rarity === "MAGIC"} onclick={() => setRarity("MAGIC")}>Magic</button>
              <button class:on={spec.rarity === "RARE"} onclick={() => setRarity("RARE")} disabled={options.magic_only}
                title={options.magic_only ? "Flasks and charms can only be magic" : undefined}>Rare</button>
            </div>
            {#if spec.rarity === "RARE"}
              <input class="name" bind:value={spec.title} placeholder="Item name (optional)" spellcheck="false" />
            {/if}
            <label class="ilvl" title="Mods need an item level at least as high as theirs. Higher item levels allow better tiers.">
              Item level <input type="number" min="1" max="100" value={ilvl} onchange={setItemLevel} />
            </label>
          </div>
        </div>

        {#each [["prefixes", "Prefixes"], ["suffixes", "Suffixes"]] as [kindRaw, heading] (kindRaw)}
          {@const kind = kindRaw as Kind}
          <section>
            <h4>{heading} <span>{spec[kind].length} / {limit}</span></h4>
            {#each spec[kind] as affix, i (i + affix.mod_id)}
              {@const found = index.get(affix.mod_id)}
              {#if found}
                {@const tiers = found.series.tiers}
                {@const range = firstRange(found.tier)}
                {@const impact = modImpact(kind, i)}
                <div class="mod">
                  <div class="mod-top">
                    <select value={found.series.key} onchange={(e) => changeSeries(kind, i, (e.currentTarget as HTMLSelectElement).value)} aria-label="Modifier">
                      {#each choices(kind, i) as s (s.key)}<option value={s.key}>{s.label}</option>{/each}
                    </select>
                    <select class="tier" value={affix.mod_id} onchange={(e) => setTier(kind, i, (e.currentTarget as HTMLSelectElement).value)} aria-label="Tier">
                      {#each tiers as t (t.mod_id)}
                        <option value={t.mod_id} disabled={t.level > ilvl}>T{t.tier} · {t.affix} · iLvl {t.level}</option>
                      {/each}
                    </select>
                    <button class="x" onclick={() => removeMod(kind, i)} aria-label="Remove modifier">✕</button>
                  </div>
                  <div class="roll">
                    <div class="rolled">{#each found.tier.lines as line, k (k)}<div><KeywordText text={rollText(line, affix.range)} /></div>{/each}</div>
                    {#if range}
                      <input type="range" min="0" max="100" value={pct(affix.range)} aria-label="Roll"
                        oninput={(e) => setRange(kind, i, Number((e.currentTarget as HTMLInputElement).value) / 100)} />
                      <input class="val" type="number" step="any" min={range[0]} max={range[1]} aria-label="Value"
                        value={rollText(`(${range[0]}-${range[1]})`, affix.range)}
                        onchange={(e) => setRange(kind, i, rangeForValue(found.tier, Number((e.currentTarget as HTMLInputElement).value)))} />
                      <span class="muted small">{range[0]}–{range[1]}</span>
                    {/if}
                  </div>
                  {#if impact.length}
                    <div class="chips">
                      {#each impact.slice(0, 6) as c (c.key)}<span class="chip" class:good={c.good} class:bad={!c.good}>{c.label} <b>{c.text}</b></span>{/each}
                    </div>
                  {/if}
                </div>
              {/if}
            {/each}
            {#if spec[kind].length < limit}
              <select class="add" value="" onchange={(e) => { addMod(kind, (e.currentTarget as HTMLSelectElement).value); (e.currentTarget as HTMLSelectElement).value = ""; }}>
                <option value="" disabled>+ Add a {kind === "prefixes" ? "prefix" : "suffix"}…</option>
                {#each choices(kind) as s (s.key)}<option value={s.key}>{s.label}</option>{/each}
              </select>
            {/if}
          </section>
        {/each}
      </div>

      <aside class="right">
        <h4>Result</h4>
        {#if preview}
          <div class="card">
            <div class="iname {spec.rarity.toLowerCase()}">{preview.name}</div>
            {#if preview.name !== options.base}<div class="muted small">{options.base}</div>{/if}
            {#if preview.level_req}<div class="muted small">Requires level {preview.level_req}</div>{/if}
            <ul>
              {#each preview.lines as l, i (i)}<li class={l.kind}><KeywordText text={l.text} />{#if l.unsupported}<NotCounted />{:else if l.extension}<NotCounted kind={l.extension} />{/if}</li>{/each}
            </ul>
          </div>
          {#if preview.invalid}<p class="err">{preview.invalid}</p>{/if}
          <h4>Compared to what's in {slotLabel(slot)} now</h4>
          {#if itemImpact.length}
            {#each itemImpact as c (c.key)}
              <div class="chg" class:good={c.good} class:bad={!c.good}><span>{c.label}</span><b>{c.text}</b></div>
            {/each}
            {#if preview.changes?.length}
              <details><summary>All changes Path of Building reports</summary>
                {#each preview.changes as line, i (i)}<div class="pobline">{line}</div>{/each}
              </details>
            {/if}
          {:else}
            <p class="muted small">No change to the stats shown.{#if initial} It matches the item in {slotLabel(slot)} now.{/if}</p>
          {/if}
        {:else if previewError}
          <p class="err">{previewError}</p>
        {:else}
          <p class="muted small">Calculating…</p>
        {/if}
      </aside>
    </div>
    <footer>
      <span class="muted small">Tiers and rolls come from Path of Building's mod data. T1 is the best tier.</span>
      <span class="spacer"></span>
      <button onclick={onClose}>Cancel</button>
      <button class="primary" onclick={equip} disabled={busy || saving || !preview || !!preview.invalid}>Equip in {slotLabel(slot)}</button>
    </footer>
  {/if}
</div>

<style>
  .backdrop { position: fixed; inset: 0; background: rgba(0, 0, 0, 0.55); z-index: 42; }
  .crafter {
    position: fixed; z-index: 43; left: 50%; top: 50%; transform: translate(-50%, -50%);
    width: min(1180px, 95vw); height: min(780px, 90vh); display: flex; flex-direction: column;
    background: var(--panel); border: 1px solid var(--line); border-radius: 10px; box-shadow: 0 20px 60px rgba(0, 0, 0, 0.6);
  }
  header { display: flex; align-items: center; padding: 0.8rem 1rem 0.4rem; }
  .title { font-weight: 600; font-size: 1.05rem; flex: 1; }
  .slot { color: var(--muted); font-weight: 500; margin-left: 0.4rem; }
  .close { background: none; border: 0; color: var(--muted); font-size: 1rem; cursor: pointer; }
  .pad { padding: 1rem; }
  .body { flex: 1; min-height: 0; display: grid; grid-template-columns: minmax(0, 1fr) 21rem; }
  .left { overflow: auto; padding: 0.3rem 1rem 1rem; }
  .right { overflow: auto; padding: 0.3rem 1rem 1rem; border-left: 1px solid var(--line); }
  .settings { display: flex; flex-direction: column; gap: 0.6rem; margin-bottom: 0.4rem; }
  .base { display: flex; gap: 0.7rem; align-items: center; }
  .base-name { font-weight: 600; }
  .row { display: flex; gap: 0.6rem; align-items: center; flex-wrap: wrap; }
  .seg { display: flex; }
  .seg button { border-radius: 0; padding: 0.3rem 0.8rem; font-size: 0.82rem; }
  .seg button:first-child { border-radius: 6px 0 0 6px; }
  .seg button:last-child { border-radius: 0 6px 6px 0; margin-left: -1px; }
  /* The buttons share one edge; the chosen one draws all four sides on top. */
  .seg button { position: relative; }
  .seg button.on { color: var(--accent); border-color: var(--accent); z-index: 1; }
  input, select {
    background: var(--bg); color: var(--text); border: 1px solid var(--line); border-radius: 5px;
    padding: 0.3rem 0.45rem; font: inherit; font-size: 0.84rem;
  }
  .name { flex: 1; min-width: 10rem; }
  .ilvl { color: var(--muted); font-size: 0.8rem; display: flex; align-items: center; gap: 0.35rem; }
  .ilvl input { width: 4rem; }
  section { margin-top: 0.8rem; }
  h4 { margin: 0.5rem 0 0.4rem; font-size: 0.72rem; text-transform: uppercase; letter-spacing: 0.08em; color: var(--muted); }
  h4 span { margin-left: 0.4rem; letter-spacing: 0; }
  .mod { border: 1px solid var(--line); border-radius: 7px; padding: 0.5rem 0.6rem; margin-bottom: 0.45rem; background: var(--bg); }
  .mod-top { display: flex; gap: 0.4rem; align-items: center; }
  .mod-top select:first-child { flex: 1; min-width: 0; }
  .tier { width: 15rem; }
  .x { background: none; border: 0; color: var(--muted); cursor: pointer; }
  .x:hover { color: var(--bad); }
  .roll { display: flex; align-items: center; gap: 0.6rem; margin-top: 0.4rem; flex-wrap: wrap; }
  .rolled { flex: 1; min-width: 14rem; color: #a9a9ff; font-size: 0.88rem; }
  .roll input[type="range"] { width: 9rem; accent-color: var(--accent); padding: 0; }
  .val { width: 4.6rem; text-align: center; }
  .chips { display: flex; flex-wrap: wrap; gap: 0.3rem; margin-top: 0.4rem; }
  .chip { font-size: 0.74rem; border: 1px solid var(--line); border-radius: 999px; padding: 0.05rem 0.5rem; color: var(--muted); }
  .chip.good b { color: var(--good, #7db87a); }
  .chip.bad b { color: var(--bad); }
  .add { width: 100%; color: var(--muted); }
  .card { border: 1px solid var(--line); border-radius: 7px; padding: 0.6rem 0.7rem; background: var(--bg); margin-bottom: 0.6rem; }
  .iname { font-weight: 600; }
  .iname.rare { color: #d9c55a; }
  .iname.magic { color: #8888ff; }
  ul { list-style: none; margin: 0.45rem 0 0; padding: 0; font-size: 0.84rem; color: #9db0d8; }
  li.implicit, li.rune, li.enchant { color: #b9a3e0; }
  .chg { display: flex; justify-content: space-between; font-size: 0.85rem; padding: 0.12rem 0; }
  .chg.good b { color: var(--good, #7db87a); }
  .chg.bad b { color: var(--bad); }
  details { margin-top: 0.5rem; font-size: 0.8rem; color: var(--muted); }
  .pobline { font-size: 0.78rem; color: var(--muted); }
  footer { display: flex; align-items: center; gap: 0.5rem; padding: 0.6rem 1rem; border-top: 1px solid var(--line); }
  .spacer { flex: 1; }
  .muted { color: var(--muted); }
  .small { font-size: 0.78rem; }
  .err { color: var(--bad); font-size: 0.85rem; }
</style>
