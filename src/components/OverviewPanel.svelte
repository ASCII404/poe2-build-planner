<script lang="ts">
  // Build overview: the gear laid out like the in-game inventory. Each slot
  // shows what its item does for the build (PoB's calculation of the build
  // with and without it); picking one shows its mods, those changes, and the
  // allocated passives that boost it. Underneath, each skill's damage with
  // the whole build behind it, and the combined damage of the build's combo.
  import { hideTip, showTip } from "../lib/tooltip.svelte";
  import { editor, type EditorResult, type ItemImpact, type SkillDamage } from "../lib/engine";
  import { gemColor } from "../lib/gems";
  import {
    BELT_ART, BELT_SLOTS, INVENTORY_H, PANEL_H, PANEL_SLOTS, PANEL_W, SET_TAB, SIDE_SLOTS,
    hasMods, impactList, inventoryScale, rarityClass, slotLabel, slotShown, slotWeaponSet, weaponSets, weaponSlot, type Box,
  } from "../lib/overview";
  import { chooseItem, editMods, gearView, pasteItem } from "../lib/gearView.svelte";
  import { hasInventoryArt, inventoryPicture, loadInventoryArt } from "../lib/inventoryArt.svelte";
  import { onMount } from "svelte";
  import { gameDataStatus } from "../lib/gameData";
  import { describeBuild } from "../lib/stats";
  import { COUNT_TIP, buildLabel, comboTotal, formatNumber, skillDps, skillLines } from "../lib/skillDamage";
  import GemIcon from "./GemIcon.svelte";
  import ItemArt from "./ItemArt.svelte";
  import KeywordText from "./KeywordText.svelte";
  import NotCounted from "./NotCounted.svelte";
  import { itemPicture } from "../lib/itemArt.svelte";

  // The inventory's scale (screen px per px of the game's 4K panel art),
  // sized from the space the gear has so it fills big windows the way the
  // game's inventory does.
  let gearW = $state(0);
  let viewH = $state(0);
  let gearTop = $state(0);
  let leftEl = $state<HTMLElement>();
  let gearEl = $state<HTMLElement>();
  $effect(() => {
    void viewH; void gearW;
    if (leftEl && gearEl) gearTop = gearEl.getBoundingClientRect().top - leftEl.getBoundingClientRect().top + leftEl.scrollTop;
  });
  // Leave a little room under the flasks so the Skills heading still peeks in.
  const K = $derived(inventoryScale(gearW, viewH - gearTop - 56));
  const pos = (b: Box) => `left:${b.x * K}px;top:${b.y * K}px;width:${b.w * K}px;height:${b.h * K}px`;
  onMount(() => { void loadInventoryArt(); });
  const art = $derived(hasInventoryArt());
  // The weapon set shown (the game's I / II / III tabs), the same one the
  // Items tab shows. Only the first counts in the stats.
  const weaponSet = $derived(gearView.weaponSet);

  interface Props {
    result: EditorResult;
    /** Only fetch while the tab is visible. */
    active: boolean;
    onUnequip: (slot: string) => void;
    /** Count a skill group in the build's combined damage, or stop counting it. */
    onFullDps: (group: number, on: boolean) => void;
    busy: boolean;
  }
  let { result, active, onUnequip, onFullDps, busy }: Props = $props();

  const slotEntries = $derived(new Map(result.editor.items.slots.map((s) => [s.slot, s])));
  const slots = $derived(new Map(result.editor.items.slots.map((s) => [s.slot, s.item])));
  const sets = $derived(weaponSets((s) => slotEntries.get(s)));
  // The panel's slots for the weapon set shown, and the extra ones this build has.
  const panelSlots = $derived(
    PANEL_SLOTS.map((p) => ({ ...p, slot: weaponSlot(p.slot, weaponSet) }))
      .filter((p) => slotShown(slotEntries.get(p.slot), !p.frame && slotWeaponSet(p.slot) < 3)),
  );
  const sideSlots = $derived(SIDE_SLOTS.filter((p) => slotShown(slotEntries.get(p.slot), false)));
  const charmSlots = $derived(result.editor.items.charm_slots);
  const pickSet = (n: number) => {
    gearView.weaponSet = n;
  };
  // Follow the weapon set (here or in the Items tab) with the slot picked.
  $effect(() => {
    const n = gearView.weaponSet;
    if (slotWeaponSet(selected)) selected = weaponSlot(selected.replace(/ (Swap|Set 3)$/, ""), n);
  });
  let impacts = $state.raw<Map<string, ItemImpact>>(new Map());
  let loading = $state(false);
  let failed = $state("");
  let selected = $state("");
  // The item panel on the right: open while a slot is picked, and by its
  // button at any time.
  let panelOpen = $state(false);
  /**
   * Pick a slot: show its item on the right; an empty slot opens the item
   * list for it right away. Picking the picked slot again lets it go and
   * closes the panel.
   */
  function pickSlot(slot: string) {
    if (selected === slot) {
      selected = "";
      panelOpen = false;
      return;
    }
    selected = slot;
    panelOpen = true;
    if (!slots.get(slot)) chooseItem(slot);
  }

  // Recalculate when the build changes while the tab is open.
  $effect(() => {
    if (!active) return;
    void result;
    let stale = false;
    loading = true;
    editor
      .itemImpact()
      .then((r) => {
        if (stale) return;
        impacts = new Map(r.items.map((i) => [i.slot, i]));
        failed = "";
      })
      .catch((e) => { if (!stale) failed = String(e); })
      .finally(() => { if (!stale) loading = false; });
    return () => { stale = true; };
  });

  // Every skill calculated as the main skill, and the combo's total.
  let damage = $state.raw<Map<number, SkillDamage>>(new Map());
  let fullDps = $state(0);
  let damageLoading = $state(false);
  $effect(() => {
    if (!active) return;
    void result;
    let stale = false;
    damageLoading = true;
    editor
      .skillDamage()
      .then((r) => {
        if (stale) return;
        damage = new Map(r.skills.map((s) => [s.group, s]));
        fullDps = r.full_dps;
      })
      .catch(() => { if (!stale) damage = new Map(); })
      .finally(() => { if (!stale) damageLoading = false; });
    return () => { stale = true; };
  });
  const label = $derived(buildLabel(result.editor.skills.groups, result.editor.skills.main_group, result.build));
  const combo = $derived(comboTotal([...damage.values()], fullDps));
  const comboCount = $derived(result.editor.skills.groups.filter((g) => g.enabled && g.full_dps).length);

  const item = $derived(slots.get(selected));
  const impact = $derived(impacts.get(selected));
  const changes = $derived(impact ? impactList(impact.deltas, result.stats) : []);
  const equippedCount = $derived([...slots.values()].filter(Boolean).length);
  const skillGroups = $derived(result.editor.skills.groups.filter((g) => g.gems.length));
  const defenceText = (d?: ItemImpact["defences"]) =>
    [
      d?.armour ? `${d.armour} Armour` : "",
      d?.evasion ? `${d.evasion} Evasion` : "",
      d?.energy_shield ? `${d.energy_shield} Energy Shield` : "",
      d?.ward ? `${d.ward} Ward` : "",
    ].filter(Boolean).join(" · ");
</script>

<div class="overview" class:closed={!panelOpen}>
  <div class="left" bind:this={leftEl} bind:clientHeight={viewH}>
    <div class="sizer" bind:clientWidth={gearW}></div>
    <div class="stage" style="width:{PANEL_W * K}px">
    <div class="title">
      <h2>{label || describeBuild(result.build)}</h2>
      {#if label}<p class="who">{describeBuild(result.build)}</p>{/if}
      <p>{equippedCount ? `${equippedCount} items equipped. Pick one to see what it does for the build, or an empty slot to choose an item for it.` : "No gear yet. Pick a slot to choose an item for it."}
        {#if loading}<span class="muted"> Calculating…</span>{/if}</p>
      {#if !art && gameDataStatus()?.imported}
        <p class="hint">Press <b>Game data</b> to import again and see this as the game's own inventory panel.</p>
      {/if}
    </div>

    <div class="inv" class:drawn={!art} bind:this={gearEl} style="width:{PANEL_W * K}px;height:{INVENTORY_H * K}px;--k:{K}">
      {#if art}
        <img class="art" src={inventoryPicture("panel")} alt="" style={pos({ x: 0, y: 0, w: PANEL_W, h: PANEL_H })} />
        <img class="art" src={inventoryPicture("flask-life")} alt="" style={pos(BELT_ART.life)} />
        <img class="art" src={inventoryPicture("charms")} alt="" style={pos(BELT_ART.charms)} />
        <img class="art" src={inventoryPicture("flask-mana")} alt="" style={pos(BELT_ART.mana)} />
      {:else}
        <div class="drawn-panel" style={pos({ x: 0, y: 0, w: PANEL_W, h: PANEL_H })}></div>
      {/if}

      {#each sets as n (n)}
        {@const pic = inventoryPicture(`set${n}-${weaponSet === n ? "on" : "off"}`)}
        <button class="settab" class:on={weaponSet === n} style={pos({ ...SET_TAB, x: SET_TAB.x + (n - 1) * (SET_TAB.w + 4) })}
          onclick={() => pickSet(n)} title={n === 1 ? "Weapon set I (counted in the stats)" : `Weapon set ${"I".repeat(n)} (not counted in the stats)`}>
          {#if pic}<img src={pic} alt={"I".repeat(n)} />{:else}{"I".repeat(n)}{/if}
        </button>
      {/each}

      {#each panelSlots as s (s.slot)}
        {#if s.frame}
          {@const pic = inventoryPicture(s.frame)}
          {#if pic}<img class="art" src={pic} alt="" style={pos({ x: s.x - 8, y: s.y - 10, w: 122, h: 122 })} />{/if}
        {/if}
        {@render slotButton(s.slot, s.label, s, !!s.frame)}
      {/each}

      {#each BELT_SLOTS as s (s.slot)}
        {@const blocked = s.charm !== undefined && charmSlots !== undefined && s.charm >= charmSlots && !slots.get(s.slot)}
        {#if blocked}
          {@const pic = inventoryPicture("charm-blocked")}
          {#if pic}<img class="art blocked" src={pic} alt="" style={pos({ x: s.x + (s.w - 78) / 2, y: s.y + (s.h - 78) / 2, w: 78, h: 78 })} />{/if}
        {/if}
        {@render slotButton(s.slot, blocked ? `${s.label} (your belt has ${charmSlots} charm slot${charmSlots === 1 ? "" : "s"})` : s.label, s, !art)}
      {/each}

      {#each sideSlots as s (s.slot)}
        {@const pic = inventoryPicture("square")}
        {#if pic}<img class="art" src={pic} alt="" style={pos(s)} />{/if}
        {@render slotButton(s.slot, s.label, s, true)}
      {/each}
    </div>
    </div>

    {#snippet slotButton(slot: string, label: string, b: Box, showLabel: boolean)}
      {@const it = slots.get(slot)}
      {@const imp = impacts.get(slot)}
      {@const top = imp ? impactList(imp.deltas, result.stats)[0] : undefined}
      <button
        class="slot {rarityClass(it?.rarity)}"
        class:empty={!it}
        class:noart={!!it && !itemPicture(it, 10, 10)}
        class:selected={selected === slot}
        style={pos(b)}
        onclick={() => pickSlot(slot)}
        title={it ? `${it.name}\n${it.base}` : `${label}: empty, click to choose an item`}
      >
        {#if it}
          <ItemArt item={it} maxW={b.w * K - 6} maxH={b.h * K - 6} />
          <span class="iname">{it.name}</span>
          {#if top}<span class="badge" class:bad={!top.good}>{top.label} {top.text}</span>{/if}
        {:else if showLabel || !art}
          <span class="slabel">{label}</span>
        {/if}
      </button>
    {/snippet}


    <h3>Skills and damage {#if damageLoading}<span class="muted calc">Calculating…</span>{/if}</h3>
    {#if skillGroups.length === 0}
      <p class="muted">No skills yet.</p>
    {:else}
      <div class="combo" class:none={combo === undefined}>
        {#if combo !== undefined}
          <span class="combo-label">Combined damage of your {comboCount === 1 ? "build's skill" : `${comboCount} combo skills`}</span>
          <b>{formatNumber(combo)} DPS</b>
        {:else}
          <span class="combo-label">Tick <b>Count in build damage</b> on the skills your build is about to see them added up and named in the build's title.</span>
        {/if}
      </div>
    {/if}
    <div class="skills">
      {#each skillGroups as g (g.index)}
        {@const d = g.index ? damage.get(g.index) : undefined}
        {@const dps = d ? skillDps(d) : 0}
        <div class="skill" class:main={g.index === result.editor.skills.main_group} class:incombo={g.full_dps} class:off={!g.enabled}>
          <div class="sname" style="color: {gemColor(g.gems[0]?.color)}">
            <GemIcon icon={g.gems[0]?.icon} name={g.gems[0]?.name} color={g.gems[0]?.color} size={34} />
            {#if g.index === result.editor.skills.main_group}<span class="star" title="Main skill">★</span>{/if}
            {d?.name ?? g.gems[0]?.name}
            <span class="lvl">{g.gems[0]?.level}/{g.gems[0]?.quality}</span>
          </div>
          {#if d && dps > 0}
            <div class="dps"><b>{formatNumber(dps)}</b> DPS{#if d.minion}<span class="muted">{" · "}{d.minion}</span>{/if}{#if d.part}<span class="muted">{" · "}{d.part}</span>{/if}</div>
            <div class="slines">
              {#each skillLines(d) as l (l.label)}<span>{l.label}</span><b>{l.value}</b>{/each}
            </div>
          {:else if d}
            <div class="nodmg">No damage of its own (a buff, aura or utility skill).</div>
          {:else if !g.enabled}
            <div class="nodmg">Disabled.</div>
          {/if}
          <div class="supports">
            {#each g.gems.slice(1) as s, i (i)}
              <span class="chip" class:off={!s.enabled} style="--c: {gemColor(s.color)}">{s.name}</span>
            {/each}
          </div>
          {#if g.index && g.enabled}
            <label class="count" onmouseenter={(e) => showTip(e.currentTarget as HTMLElement, "Count in build damage", COUNT_TIP)} onmouseleave={hideTip}>
              <input type="checkbox" checked={!!g.full_dps} disabled={busy}
                onchange={(e) => onFullDps(g.index!, (e.currentTarget as HTMLInputElement).checked)} />
              Count in build damage
            </label>
          {/if}
        </div>
      {/each}
    </div>
  </div>

  <button class="panel-toggle" onclick={() => (panelOpen = !panelOpen)} aria-expanded={panelOpen}
    title={panelOpen ? "Close the item panel" : "Open the item panel"}>{panelOpen ? "›" : "‹"}</button>

  {#if panelOpen}
  <aside class="right">
    {#if !selected}
      <p class="muted">Pick a slot in the inventory to see its item here, or an empty slot to choose an item for it.</p>
    {:else}
    <div class="slot-head">
      <div class="slot-title">{slotLabel(selected)}</div>
      <button class="close" onclick={() => pickSlot(selected)} title="Let go of this slot" aria-label="Let go of this slot">✕</button>
    </div>
    <div class="actions">
      <button class="small" onclick={() => chooseItem(selected)} disabled={busy}>{item ? "Change item" : "Choose item"}</button>
      <button class="small" onclick={() => pasteItem(selected)} disabled={busy}>Paste item</button>
      {#if item?.craft && hasMods(selected)}
        <button class="small" onclick={() => editMods(selected, item.craft!)} disabled={busy}>{item.rarity === "NORMAL" ? "Add mods" : "Edit mods"}</button>
      {/if}
      {#if item}<button class="small" onclick={() => onUnequip(selected)} disabled={busy}>Remove</button>{/if}
    </div>
    {#if item}
      <div class="card {rarityClass(item.rarity)}">
        <div class="card-art"><ItemArt {item} maxW={180} maxH={200} /></div>
        <div class="card-head">
          <div class="cname">{item.name}</div>
          {#if item.name !== item.base}<div class="cbase">{item.base}</div>{/if}
        </div>
        {#if defenceText(impact?.defences)}<div class="def">{defenceText(impact?.defences)}</div>{/if}
        <div class="mods">
          {#each item.lines as l, i (i)}
            <div class="mod {l.kind}"><KeywordText text={l.text} />{#if l.unsupported}<NotCounted />{:else if l.extension}<NotCounted kind={l.extension} />{/if}</div>
          {/each}
        </div>
      </div>

      <h3>What it does for your build</h3>
      {#if slotWeaponSet(selected) > 1}
        <p class="muted">Only weapon set I is counted in the stats.</p>
      {:else if changes.length}
        <div class="changes">
          {#each changes as c (c.key)}
            <div class="change" class:bad={!c.good}><span>{c.label}</span><b>{c.text}</b></div>
          {/each}
        </div>
        {#if impact && impact.changes.length}
          <details>
            <summary>All changes Path of Building reports</summary>
            {#each impact.changes as line, i (i)}<div class="pobline">{line}</div>{/each}
          </details>
        {/if}
      {:else if loading}
        <p class="muted">Calculating…</p>
      {:else}
        <p class="muted">Taking it off wouldn't change any of the main stats.</p>
      {/if}

      <h3>Passives that boost it</h3>
      {#if impact?.tree.length}
        <p class="hint">Allocated passives that name this kind of item or scale its defences.</p>
        <div class="nodes">
          {#each impact.tree as n (n.id)}
            <div class="node {n.type.toLowerCase()}">
              <div class="nname">{n.name}</div>
              {#each n.lines as line, i (i)}<div class="nline">{line}</div>{/each}
            </div>
          {/each}
        </div>
      {:else}
        <p class="muted">None of your passives target this item.</p>
      {/if}
    {:else}
      <p class="muted">Nothing equipped here.</p>
    {/if}
    {/if}
    {#if failed}<p class="error">{failed}</p>{/if}
  </aside>
  {/if}
</div>

<style>
  .overview { flex: 1; display: grid; grid-template-columns: minmax(0, 1fr) auto 24rem; height: 100%; min-height: 0; }
  .overview.closed { grid-template-columns: minmax(0, 1fr) auto; }
  .left { padding: 1.1rem 1.4rem; overflow: auto; }
  /* The inventory and its title, centred in the space the panel leaves. */
  .stage { margin: 0 auto; max-width: 100%; }
  .panel-toggle {
    align-self: center; width: 1.1rem; height: 4rem; padding: 0; border-radius: 6px 0 0 6px; border-right: 0;
    background: var(--panel); color: var(--muted); font-size: 1rem; cursor: pointer;
  }
  .panel-toggle:hover { color: var(--accent); }
  .slot-head { display: flex; align-items: center; margin-bottom: 0.4rem; }
  .slot-head .slot-title { flex: 1; margin: 0; }
  .close { background: none; border: 0; color: var(--muted); cursor: pointer; padding: 0.1rem 0.3rem; }
  .close:hover { color: var(--text); }
  .actions { display: flex; flex-wrap: wrap; gap: 0.3rem; margin-bottom: 0.7rem; }
  button.small { padding: 0.15rem 0.5rem; font-size: 0.78rem; white-space: nowrap; }
  .right { border-left: 1px solid var(--line); background: var(--panel); padding: 1.1rem; overflow: auto; }
  .title h2 { margin: 0; font-size: 1.15rem; }
  .title p { margin: 0.3rem 0 1rem; color: var(--muted); font-size: 0.85rem; }
  .muted { color: var(--muted); }
  h3 { font-size: 0.72rem; text-transform: uppercase; letter-spacing: 0.08em; color: var(--muted); margin: 1.3rem 0 0.5rem; font-weight: 600; }

  /* The game's inventory panel, with the slots laid over its painted ones. */
  .sizer { height: 0; }
  .inv { position: relative; font-size: clamp(10px, calc(var(--k) * 20px), 15px); }
  .inv > * { position: absolute; }
  .art { pointer-events: none; user-select: none; }
  .art.blocked { opacity: 0.9; }
  .drawn-panel {
    border-radius: 10px; background: radial-gradient(ellipse at center, #222023 0%, #111012 100%);
    border: 1px solid #343135; box-shadow: inset 0 0 40px rgba(0, 0, 0, 0.6);
  }
  .settab { padding: 0; border: 0; background: none; cursor: pointer; color: #c8b48a; font: inherit; font-weight: 700; }
  .settab img { display: block; width: 100%; height: 100%; }
  .drawn .settab { background: #1a191b; border: 1px solid #343135; border-radius: 4px 4px 0 0; }
  .drawn .settab.on { border-color: var(--accent); color: var(--accent); }
  .slot {
    display: flex; flex-direction: column; justify-content: center; align-items: center;
    padding: 0; min-width: 0; text-align: center; cursor: pointer;
    background: transparent; border: 0; border-radius: 2px; color: var(--text); font: inherit;
    transition: box-shadow 0.12s, background 0.12s;
  }
  .slot:hover { background: rgba(255, 230, 180, 0.06); box-shadow: inset 0 0 0 1px rgba(200, 160, 100, 0.55); }
  .slot.selected { box-shadow: inset 0 0 0 2px var(--accent), 0 0 14px rgba(240, 160, 48, 0.45); }
  .slot.unique { background: radial-gradient(ellipse at center, rgba(175, 96, 37, 0.22), transparent 75%); }
  .slot.rare { background: radial-gradient(ellipse at center, rgba(255, 255, 119, 0.12), transparent 75%); }
  .slot.magic { background: radial-gradient(ellipse at center, rgba(136, 136, 255, 0.16), transparent 75%); }
  .drawn .slot { background-color: rgba(0, 0, 0, 0.35); border: 1px dashed #343135; }
  .drawn .slot:not(.empty) { border-style: solid; border-color: #3d4a5c; }
  .slot :global(.pic) { position: absolute; inset: 0; margin: auto; }
  .iname {
    position: absolute; left: 0; right: 0; bottom: 0; padding: 0.1em 0.2em; font-weight: 600;
    font-size: 0.95em; line-height: 1.1; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
    background: linear-gradient(0deg, rgba(0, 0, 0, 0.85), rgba(0, 0, 0, 0)); opacity: 0; transition: opacity 0.12s;
  }
  .slot:hover .iname, .slot.selected .iname { opacity: 1; }
  .slot:hover, .slot.selected { z-index: 1; }
  .slot.noart .iname { position: static; opacity: 1; white-space: normal; background: none; font-size: 1.05em; }
  .slabel { font-size: 0.95em; color: #9a8a78; text-shadow: 0 1px 2px #000; padding: 0 0.2em; }
  .badge {
    position: absolute; top: 3px; right: 3px; z-index: 2; font-size: 0.85em; padding: 0.05em 0.3em; border-radius: 3px;
    background: rgba(18, 32, 14, 0.88); color: var(--good); white-space: nowrap;
  }
  .badge.bad { background: rgba(40, 14, 10, 0.88); color: var(--bad); }
  .unique .iname, .card.unique .cname { color: #c07a3c; }
  .rare .iname, .card.rare .cname { color: #d9c55a; }
  .magic .iname, .card.magic .cname { color: #8888ff; }

  .skills { display: grid; grid-template-columns: repeat(auto-fill, minmax(16rem, 1fr)); gap: 0.5rem; }
  .skill { background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 0.55rem 0.7rem; }
  .skill.main { border-color: var(--accent); }
  .skill.incombo { box-shadow: inset 3px 0 0 var(--accent); }
  .who { margin: 0.15rem 0 0 !important; }
  .calc { text-transform: none; letter-spacing: 0; font-weight: 400; margin-left: 0.4rem; }
  .combo {
    display: flex; align-items: baseline; justify-content: space-between; gap: 1rem; margin-bottom: 0.6rem;
    padding: 0.55rem 0.8rem; border-radius: 8px; border: 1px solid var(--accent); background: var(--selected);
  }
  .combo > b { font-size: 1.2rem; color: var(--accent); white-space: nowrap; }
  .combo.none { border-color: var(--line); background: var(--panel); }
  .combo-label { color: var(--muted); font-size: 0.85rem; }
  .combo-label b { color: var(--text); font-weight: 600; }
  .dps { margin-top: 0.35rem; font-size: 0.85rem; color: var(--muted); }
  .dps > b { font-size: 1.15rem; color: var(--text); }
  .slines { display: grid; grid-template-columns: 1fr auto; gap: 0.05rem 0.8rem; margin-top: 0.25rem; font-size: 0.78rem; color: var(--muted); }
  .slines b { color: var(--text); font-weight: 500; text-align: right; }
  .nodmg { margin-top: 0.3rem; font-size: 0.78rem; color: var(--muted); }
  .count { display: flex; align-items: center; gap: 0.35rem; margin-top: 0.45rem; text-transform: none; letter-spacing: 0; font-weight: 400; font-size: 0.78rem; color: var(--muted); cursor: pointer; }
  .skill.off { opacity: 0.5; }
  .sname { font-weight: 600; display: flex; gap: 0.45rem; align-items: center; }
  .star { color: var(--accent); }
  .lvl { margin-left: auto; color: var(--muted); font-size: 0.72rem; font-weight: 400; }
  .supports { display: flex; flex-wrap: wrap; gap: 0.25rem; margin-top: 0.35rem; }
  .chip { font-size: 0.7rem; padding: 0.08rem 0.4rem; border-radius: 10px; border: 1px solid var(--c); color: var(--c); }
  .chip.off { opacity: 0.4; }

  .slot-title { font-size: 0.72rem; text-transform: uppercase; letter-spacing: 0.08em; color: var(--muted); margin-bottom: 0.5rem; }
  .card { background: #0e0d0f; border: 1px solid #343135; border-radius: 6px; overflow: hidden; text-align: center; }
  .card-art { display: flex; justify-content: center; padding: 0.8rem 0 0.4rem; background: radial-gradient(ellipse at center, #222023 0%, #0e0d0f 70%); }
  .card-head { padding: 0.5rem; background: linear-gradient(180deg, #222023, #151416); border-bottom: 1px solid #343135; }
  .cname { font-weight: 600; }
  .cbase { color: var(--text); font-size: 0.85rem; }
  .def { padding: 0.4rem; color: #99938f; font-size: 0.82rem; border-bottom: 1px solid #222023; }
  .mods { padding: 0.5rem; display: flex; flex-direction: column; gap: 0.15rem; }
  .mod { color: #8888ff; font-size: 0.82rem; }
  .mod.implicit, .mod.enchant, .mod.rune { color: #b4b4ff; }
  .changes { display: flex; flex-direction: column; gap: 0.2rem; }
  .change { display: flex; justify-content: space-between; padding: 0.3rem 0.55rem; border-radius: 5px; background: rgba(127, 191, 106, 0.08); }
  .change b { color: var(--good); }
  .change.bad { background: rgba(224, 108, 90, 0.08); }
  .change.bad b { color: var(--bad); }
  details { margin-top: 0.5rem; font-size: 0.8rem; color: var(--muted); }
  summary { cursor: pointer; }
  .pobline { padding: 0.1rem 0 0.1rem 0.6rem; }
  .hint { color: var(--muted); font-size: 0.78rem; margin: 0 0 0.4rem; }
  .nodes { display: flex; flex-direction: column; gap: 0.35rem; }
  .node { border: 1px solid var(--line); border-radius: 6px; padding: 0.4rem 0.55rem; background: var(--bg); }
  .node.notable { border-color: #80500f; }
  .node.keystone { border-color: var(--accent); }
  .nname { font-weight: 600; font-size: 0.85rem; }
  .nline { color: #8fb3d9; font-size: 0.78rem; }
  .error { color: var(--bad); font-size: 0.8rem; }
</style>
