<script lang="ts">
  // Build overview: the gear laid out like the in-game inventory. Each slot
  // shows what its item does for the build (PoB's calculation of the build
  // with and without it); picking one shows its mods, those changes, and the
  // allocated passives that boost it. Underneath, each skill's damage with
  // the whole build behind it, and the combined damage of the build's combo.
  import { editor, type EditorResult, type ItemImpact, type SkillDamage } from "../lib/engine";
  import { gemColor } from "../lib/gems";
  import { BELT_SLOTS, DOLL_SLOTS, dollUnit, impactList, rarityClass } from "../lib/overview";
  import { describeBuild } from "../lib/stats";
  import { buildLabel, comboTotal, formatNumber, skillDps, skillLines } from "../lib/skillDamage";
  import { buildProfile } from "../lib/radar";
  import RadarChart from "./RadarChart.svelte";
  import GemIcon from "./GemIcon.svelte";
  import ItemArt from "./ItemArt.svelte";
  import SlotSilhouette from "./SlotSilhouette.svelte";
  import KeywordText from "./KeywordText.svelte";
  import NotCounted from "./NotCounted.svelte";
  import { itemPicture } from "../lib/itemArt.svelte";

  // One inventory grid unit in px (--u in the styles), sized from the space
  // the gear has so it fills big windows the way the game's inventory does.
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
  // The build's profile sits beside the gear when there's room, else under it.
  const RADAR_W = 390;
  const radarSide = $derived(gearW >= 820);
  const UNIT = $derived(dollUnit(radarSide ? gearW - RADAR_W - 16 : gearW, viewH - gearTop - 56));

  interface Props {
    result: EditorResult;
    /** Only fetch while the tab is visible. */
    active: boolean;
    onGoToItems: () => void;
    /** Count a skill group in the build's combined damage, or stop counting it. */
    onFullDps: (group: number, on: boolean) => void;
    busy: boolean;
  }
  let { result, active, onGoToItems, onFullDps, busy }: Props = $props();

  const slots = $derived(new Map(result.editor.items.slots.map((s) => [s.slot, s.item])));
  let impacts = $state.raw<Map<string, ItemImpact>>(new Map());
  let loading = $state(false);
  let failed = $state("");
  let selected = $state("Body Armour");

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
  const profile = $derived(buildProfile(result.stats, combo));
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
  const shortName = (slot: string) => slot.replace(/ (\d)$/, " $1");
</script>

<div class="overview">
  <div class="left" bind:this={leftEl} bind:clientHeight={viewH}>
    <div class="title">
      <h2>{label || describeBuild(result.build)}</h2>
      {#if label}<p class="who">{describeBuild(result.build)}</p>{/if}
      <p>{equippedCount ? `${equippedCount} items equipped. Pick one to see what it does for the build.` : "No gear yet."}
        {#if loading}<span class="muted"> Calculating…</span>{/if}</p>
    </div>

    <div class="sizer" bind:clientWidth={gearW}></div>
    <div class="gear-row" class:side={radarSide}>
    <div class="gear" bind:this={gearEl} style="--u: {UNIT}px">
    <div class="doll">
      {#each DOLL_SLOTS as s (s.slot)}
        {@const it = slots.get(s.slot)}
        {@const top = impacts.get(s.slot) ? impactList(impacts.get(s.slot)!.deltas, result.stats)[0] : undefined}
        <button
          class="slot {rarityClass(it?.rarity)}"
          class:empty={!it}
          class:noart={!!it && !itemPicture(it, 10, 10)}
          class:selected={selected === s.slot}
          style="grid-area: {s.area}"
          onclick={() => (selected = s.slot)}
          title={it ? `${it.name}\n${it.base}` : `${s.label}: empty`}
        >
          {#if it}
            <ItemArt item={it} maxW={s.w * UNIT - 8} maxH={s.h * UNIT - 8} />
            <span class="iname">{it.name}</span>
            {#if top}<span class="badge" class:bad={!top.good}>{top.label} {top.text}</span>{/if}
          {:else}
            <SlotSilhouette slot={s.slot} width={Math.round(s.w * UNIT * 0.62)} height={Math.round(s.h * UNIT * 0.62)} />
            <span class="slabel">{s.label}</span>
          {/if}
        </button>
      {/each}
    </div>

    <div class="belt">
      {#each BELT_SLOTS as slot (slot)}
        {@const it = slots.get(slot)}
        <button class="mini {rarityClass(it?.rarity)}" class:empty={!it} class:selected={selected === slot} onclick={() => (selected = slot)} title={it?.name ?? `${slot}: empty`}>
          {#if it}<ItemArt item={it} maxW={Math.round(UNIT * 0.8)} maxH={Math.round(UNIT * 1.05)} />
          {:else}<SlotSilhouette {slot} width={Math.round(UNIT * 0.6)} height={Math.round(UNIT * 0.9)} />{/if}
          <span>{it ? it.name : shortName(slot)}</span>
        </button>
      {/each}
    </div>
    </div>

    <div class="profile">
      <h3>Build profile</h3>
      <RadarChart axes={profile} size={radarSide ? 250 : 220} />
      <p class="hint">Hover a label to see how it's scored.</p>
    </div>
    </div>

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
            <label class="count" title="Adds this skill's damage to the build's combined damage (Path of Building's Full DPS) and names it in the build's title">
              <input type="checkbox" checked={!!g.full_dps} disabled={busy}
                onchange={(e) => onFullDps(g.index!, (e.currentTarget as HTMLInputElement).checked)} />
              Count in build damage
            </label>
          {/if}
        </div>
      {/each}
    </div>
  </div>

  <aside class="right">
    <div class="slot-title">{selected}</div>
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
            <div class="mod {l.kind}"><KeywordText text={l.text} />{#if l.unsupported}<NotCounted />{/if}</div>
          {/each}
        </div>
      </div>

      <h3>What it does for your build</h3>
      {#if selected.startsWith("Weapon") && selected.endsWith("Swap")}
        <p class="muted">Swap weapons aren't counted in the stats.</p>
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
      <button onclick={onGoToItems}>Add an item</button>
    {/if}
    {#if failed}<p class="error">{failed}</p>{/if}
  </aside>
</div>

<style>
  .overview { flex: 1; display: grid; grid-template-columns: minmax(0, 1fr) 24rem; height: 100%; min-height: 0; }
  .left { padding: 1.1rem 1.4rem; overflow: auto; }
  .right { border-left: 1px solid var(--line); background: var(--panel); padding: 1.1rem; overflow: auto; }
  .title h2 { margin: 0; font-size: 1.15rem; }
  .title p { margin: 0.3rem 0 1rem; color: var(--muted); font-size: 0.85rem; }
  .muted { color: var(--muted); }
  h3 { font-size: 0.72rem; text-transform: uppercase; letter-spacing: 0.08em; color: var(--muted); margin: 1.3rem 0 0.5rem; font-weight: 600; }

  /* In-game inventory layout: weapons either side, armour in the middle. */
  .sizer { height: 0; }
  .gear { display: flex; flex-direction: column; width: max-content; font-size: clamp(10px, calc(var(--u) * 0.19), 15px); }
  .doll {
    display: grid; gap: 6px; width: max-content;
    grid-template-columns: repeat(2, var(--u)) calc(var(--u) * 0.9) repeat(2, var(--u)) calc(var(--u) * 0.9) repeat(2, var(--u));
    grid-template-rows: repeat(6, var(--u));
    grid-template-areas:
      "w1 w1 . helm helm . w2 w2"
      "w1 w1 . helm helm amu w2 w2"
      "w1 w1 r1 body body r2 w2 w2"
      "w1 w1 . body body . w2 w2"
      "glo glo . body body . boo boo"
      "glo glo . belt belt . boo boo";
    padding: 16px; border-radius: 10px;
    background: radial-gradient(ellipse at center, #241f18 0%, #14110d 100%);
    border: 1px solid #4a3f2e; box-shadow: inset 0 0 40px rgba(0, 0, 0, 0.6);
  }
  .slot {
    position: relative; display: flex; flex-direction: column; justify-content: center; align-items: center; gap: 0.15rem;
    padding: 0.3rem; min-width: 0; overflow: hidden; text-align: center; cursor: pointer;
    background: linear-gradient(180deg, rgba(30, 40, 60, 0.55), rgba(12, 14, 20, 0.85));
    border: 1px solid #3d4a5c; border-radius: 4px; color: var(--text); font: inherit;
  }
  .slot:hover { border-color: #7a8aa0; }
  .slot.selected { border-color: var(--accent); box-shadow: 0 0 0 1px var(--accent), 0 0 14px rgba(200, 164, 93, 0.35); }
  .slot.empty { background: rgba(0, 0, 0, 0.35); border-style: dashed; border-color: #3a342a; }
  .slot.unique { background: linear-gradient(180deg, rgba(120, 60, 20, 0.35), rgba(20, 12, 6, 0.9)); border-color: #7a4a22; }
  .slot.rare { background: linear-gradient(180deg, rgba(110, 100, 30, 0.3), rgba(18, 16, 6, 0.9)); border-color: #6d6228; }
  .slot.magic { background: linear-gradient(180deg, rgba(50, 50, 130, 0.35), rgba(10, 10, 24, 0.9)); border-color: #3f3f88; }
  .slot :global(.pic) { position: absolute; inset: 0; margin: auto; }
  .iname {
    position: absolute; left: 0; right: 0; bottom: 0; padding: 0.1em 0.2em; font-weight: 600;
    font-size: 0.95em; line-height: 1.1; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
    background: linear-gradient(0deg, rgba(0, 0, 0, 0.85), rgba(0, 0, 0, 0)); opacity: 0; transition: opacity 0.12s;
  }
  .slot:hover .iname, .slot.selected .iname { opacity: 1; }
  .slot.noart .iname { position: static; opacity: 1; white-space: normal; background: none; font-size: 1.05em; }
  .slabel { font-size: 1em; color: #6c6455; }
  .slot.empty :global(.silhouette), .mini.empty :global(.silhouette) { color: #4d4537; }
  .slot.empty :global(.silhouette) { position: absolute; inset: 0; margin: auto; }
  .slot.empty .slabel { position: absolute; left: 0; right: 0; bottom: 0.3em; }
  .badge {
    position: absolute; top: 3px; right: 3px; z-index: 1; font-size: 0.92em; padding: 0.05em 0.3em; border-radius: 3px;
    background: rgba(18, 32, 14, 0.88); color: var(--good); white-space: nowrap;
  }
  .badge.bad { background: rgba(40, 14, 10, 0.88); color: var(--bad); }
  .unique .iname, .card.unique .cname { color: #c07a3c; }
  .rare .iname, .card.rare .cname { color: #d9c55a; }
  .magic .iname, .card.magic .cname { color: #8888ff; }

  /* Flasks and charms: one row as wide as the doll. */
  .belt { display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); gap: 6px; margin-top: 8px; width: 0; min-width: 100%; }
  .mini {
    display: flex; align-items: center; gap: 0.4em; text-align: left; min-width: 0;
    height: calc(var(--u) * 1.2); font: inherit; font-size: 1em; color: var(--text); cursor: pointer;
    background: rgba(0, 0, 0, 0.35); border: 1px solid #3d4a5c; border-radius: 4px; padding: 0.3em; overflow: hidden;
  }
  .mini span { overflow: hidden; text-overflow: ellipsis; display: -webkit-box; -webkit-line-clamp: 3; line-clamp: 3; -webkit-box-orient: vertical; }
  .mini.empty { border-style: dashed; border-color: #3a342a; color: #6c6455; }
  .mini.selected { border-color: var(--accent); }

  .skills { display: grid; grid-template-columns: repeat(auto-fill, minmax(16rem, 1fr)); gap: 0.5rem; }
  .skill { background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 0.55rem 0.7rem; }
  .skill.main { border-color: var(--accent); }
  .gear-row { display: flex; flex-direction: column; gap: 1rem; }
  .gear-row.side { flex-direction: row; align-items: flex-start; }
  .profile { flex: none; }
  .profile h3 { margin-top: 0; }
  .gear-row:not(.side) .profile h3 { margin-top: 0.4rem; }
  .skill.incombo { box-shadow: inset 3px 0 0 var(--accent); }
  .who { margin: 0.15rem 0 0 !important; }
  .calc { text-transform: none; letter-spacing: 0; font-weight: 400; margin-left: 0.4rem; }
  .combo {
    display: flex; align-items: baseline; justify-content: space-between; gap: 1rem; margin-bottom: 0.6rem;
    padding: 0.55rem 0.8rem; border-radius: 8px; border: 1px solid var(--accent); background: rgba(200, 164, 93, 0.08);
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
  .card { background: #0d0b09; border: 1px solid #4a3f2e; border-radius: 6px; overflow: hidden; text-align: center; }
  .card-art { display: flex; justify-content: center; padding: 0.8rem 0 0.4rem; background: radial-gradient(ellipse at center, #241f18 0%, #0d0b09 70%); }
  .card-head { padding: 0.5rem; background: linear-gradient(180deg, #2a2419, #17140f); border-bottom: 1px solid #4a3f2e; }
  .cname { font-weight: 600; }
  .cbase { color: var(--text); font-size: 0.85rem; }
  .def { padding: 0.4rem; color: #c9c2b4; font-size: 0.82rem; border-bottom: 1px solid #2a2419; }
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
  .node.notable { border-color: #6d5a35; }
  .node.keystone { border-color: var(--accent); }
  .nname { font-weight: 600; font-size: 0.85rem; }
  .nline { color: #8fb3d9; font-size: 0.78rem; }
  .error { color: var(--bad); font-size: 0.8rem; }
</style>
