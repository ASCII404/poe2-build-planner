<script lang="ts">
  // Skill groups laid out like Path of Building's Skills tab: the list of
  // groups on the left, the selected group's gems on the right. Every change
  // is sent to the engine, which recalculates.
  import { hideTip, showTip } from "../lib/tooltip.svelte";
  import { COUNT_TIP } from "../lib/skillDamage";
  import { editor, type GemInfo, type SkillGroup } from "../lib/engine";
  import { gemColor } from "../lib/gems";
  import GemPicker from "./GemPicker.svelte";
  import GemIcon from "./GemIcon.svelte";
  import GemDetails from "./GemDetails.svelte";

  interface Props {
    groups: SkillGroup[];
    mainGroup: number;
    gems: GemInfo[];
    busy: boolean;
    /** The build's stats, to show gem impact as a share of DPS. */
    stats: Record<string, number>;
    onChange: (groups: SkillGroup[], mainGroup: number) => void;
  }
  let { groups, mainGroup, gems, busy, stats, onChange }: Props = $props();

  // Groups granted by items or passives are shown but can't be edited here.
  const editable = $derived(groups.filter((g) => !g.source));
  const granted = $derived(groups.filter((g) => g.source));
  const activeGems = $derived(gems.filter((g) => !g.support));
  const supportGems = $derived(gems.filter((g) => g.support));
  const colorOf = $derived(new Map(gems.map((g) => [g.name, g.color])));
  const iconOf = $derived(new Map(gems.map((g) => [g.name, g.icon])));

  // Selected editable group (index into `editable`).
  let sel = $state(0);
  const group = $derived(editable[Math.min(sel, editable.length - 1)]);
  const selIndex = $derived(Math.min(sel, editable.length - 1));
  // Selected gem of that group, shown in the details card.
  let selGem = $state(0);
  const gemIndex = $derived(group ? Math.min(selGem, group.gems.length - 1) : 0);
  const shownGem = $derived(group?.gems[gemIndex]);

  // Supports that work with the selected group's skill, from the engine.
  let fits = $state<Set<string> | null>(null);
  const fitKey = $derived(group ? `${group.index}:${group.gems.map((g) => g.name).join("|")}` : "");
  $effect(() => {
    const key = fitKey;
    const index = group?.index;
    if (!key || !index) {
      fits = null;
      return;
    }
    let stale = false;
    editor
      .supportFit(index)
      .then((r) => { if (!stale) fits = r.names.length ? new Set(r.names) : null; })
      .catch(() => { if (!stale) fits = null; });
    return () => { stale = true; };
  });

  const clone = (): SkillGroup[] =>
    editable.map((g) => ({ label: g.label, enabled: g.enabled, full_dps: g.full_dps, gems: g.gems.map((x) => ({ ...x })) }));

  // Index among all groups (what PoB calls the main socket group).
  const pobIndex = (g: SkillGroup) => g.index ?? 0;
  const isMain = (g: SkillGroup) => pobIndex(g) === mainGroup;

  function commit(next: SkillGroup[], main = mainGroup) {
    // Editable groups come first in the engine's list; keep main in range.
    onChange(next, Math.min(Math.max(1, main), Math.max(1, next.length + granted.length)));
  }

  function addGroup(name: string) {
    const next = clone();
    next.push({ enabled: true, gems: [{ name, level: 20, quality: 0, enabled: true }] });
    sel = next.length - 1;
    // The first skill becomes the main skill; later ones keep the current main.
    commit(next, editable.length === 0 ? 1 : mainGroup);
  }

  function removeGroup(i: number) {
    const next = clone();
    next.splice(i, 1);
    sel = Math.max(0, Math.min(sel, next.length - 1));
    commit(next, mainGroup > i + 1 ? mainGroup - 1 : mainGroup);
  }

  function addSupport(i: number, name: string) {
    const next = clone();
    next[i].gems.push({ name, level: 1, quality: 0, enabled: true, support: true });
    commit(next);
  }

  function removeGem(i: number, j: number) {
    const next = clone();
    next[i].gems.splice(j, 1);
    if (next[i].gems.length === 0) {
      removeGroup(i);
      return;
    }
    commit(next);
  }

  function setGem(i: number, j: number, field: "level" | "quality" | "enabled", value: number | boolean) {
    const next = clone();
    (next[i].gems[j] as unknown as Record<string, number | boolean>)[field] = value;
    commit(next);
  }

  function toggleGroup(i: number) {
    const next = clone();
    next[i].enabled = !next[i].enabled;
    commit(next);
  }

  function toggleFullDps(i: number) {
    const next = clone();
    next[i].full_dps = !next[i].full_dps;
    commit(next);
  }

  const num = (e: Event, fallback: number, min: number, max: number) => {
    const v = parseInt((e.currentTarget as HTMLInputElement).value, 10);
    return Number.isFinite(v) ? Math.min(max, Math.max(min, v)) : fallback;
  };
  const title = (g: SkillGroup) => g.label || g.display || g.gems[0]?.name || "Empty group";
  const supportCount = (g: SkillGroup) => g.gems.filter((x) => x.support).length;
  // A skill gem has 2 support sockets when cut; Jeweller's Orbs raise it to
  // 3, 4 and at most 5 (a corrupted gem can reach 6 with a Vaal Orb).
  const MAX_SUPPORTS = 5;
</script>

<div class="skills">
  <div class="new">
    <span class="new-label">Add a skill</span>
    <div class="new-picker">
      <GemPicker gems={activeGems} placeholder="Search skill gems: Fireball, ctf, :minion…" disabled={busy} onPick={addGroup} />
    </div>
  </div>
  <aside class="groups">

    {#if editable.length === 0}
      <p class="empty">No skills yet. Search for your main skill above, then add its supports.</p>
    {/if}

    {#each editable as g, i (i)}
      {@const first = g.gems[0]}
      <div class="group-row" class:selected={i === selIndex} class:off={!g.enabled}>
        <button class="row-pick" onclick={() => { sel = i; selGem = 0; }}>
          <GemIcon icon={first?.icon ?? iconOf.get(first?.name ?? '')} name={first?.name} color={first?.color ?? colorOf.get(first?.name ?? '')} size={30} />
          <span class="gname">{title(g)}</span>
          <span class="links" title="Support gems">{#each { length: supportCount(g) } as _}<i></i>{/each}</span>
        </button>
        <button
          class="star-btn"
          class:on={isMain(g)}
          title={isMain(g) ? "Main skill: the stats show its damage" : "Make this the main skill"}
          onclick={() => { if (!isMain(g)) commit(clone(), pobIndex(g)); }}
          disabled={busy}>★</button>
      </div>
    {/each}

    {#if granted.length}
      <div class="section">From items and passives</div>
      {#each granted as g (g.index)}
        <div class="group-row granted">
          <GemIcon icon={g.gems[0]?.icon} name={g.gems[0]?.name} color={g.gems[0]?.color} size={30} />
          <span class="gname">{g.display || g.gems.map((x) => x.name).join(", ")}</span>
          <button
            class="star-btn"
            class:on={isMain(g)}
            title="Make this the main skill"
            onclick={() => commit(clone(), pobIndex(g))}
            disabled={busy}>★</button>
        </div>
      {/each}
    {/if}
  </aside>

  <section class="detail">
    {#if group}
      <header class="head">
        <GemIcon icon={group.gems[0]?.icon ?? iconOf.get(group.gems[0]?.name ?? "")} name={group.gems[0]?.name} color={group.gems[0]?.color} size={44} />
        <h2>{title(group)}</h2>
        <span class="spacer"></span>
        <button class="main-btn" class:on={isMain(group)} onclick={() => commit(clone(), pobIndex(group))} disabled={busy || isMain(group)}>
          {isMain(group) ? "★ Main skill" : "☆ Make main skill"}
        </button>
        <label class="count" onmouseenter={(e) => showTip(e.currentTarget as HTMLElement, "Count in build damage", COUNT_TIP)} onmouseleave={hideTip}>
          <input type="checkbox" checked={!!group.full_dps} disabled={busy} onchange={() => toggleFullDps(selIndex)} />
          Count in build damage
        </label>
        <button onclick={() => toggleGroup(selIndex)} disabled={busy}>{group.enabled ? "Disable" : "Enable"}</button>
        <button class="danger" onclick={() => removeGroup(selIndex)} disabled={busy}>Remove</button>
      </header>
      <p class="sub">
        {isMain(group) ? "The stats panel shows this skill's damage." : "Make it the main skill to see its damage in the stats panel. Build overview shows every skill's damage."}
      </p>

      <div class="gem-list">
        <div class="gem-head"><span></span><span>Gem</span><span>Level</span><span>Quality</span><span>On</span><span></span></div>
        {#each group.gems as gem, j (j)}
          <div class="gem-row" class:support={gem.support} class:disabled={!gem.enabled} class:bad={gem.error} class:picked={j === gemIndex}>
            <GemIcon icon={gem.icon ?? iconOf.get(gem.name)} name={gem.name} color={gem.color ?? colorOf.get(gem.name)} support={gem.support} size={28} />
            <button class="gem-name" onclick={() => (selGem = j)} title="Show what this gem does">
              <span style="color: {gemColor(gem.color ?? colorOf.get(gem.name))}">{gem.name}</span>
              {#if gem.error}<span class="err">{gem.error}</span>{/if}
            </button>
            {#if gem.support}
              <!-- PoE2 support gems have no level or quality (tiers are separate gems). -->
              <span class="na" title="Support gems have no level in Path of Exile 2">–</span>
              <span class="na" title="Support gems can't have quality in Path of Exile 2">–</span>
            {:else}
              <input type="number" min="1" max="40" value={gem.level} aria-label="Gem level"
                onchange={(e) => setGem(selIndex, j, "level", num(e, gem.level, 1, 40))} disabled={busy} />
              <input type="number" min="0" max="23" value={gem.quality} aria-label="Gem quality"
                onchange={(e) => setGem(selIndex, j, "quality", num(e, gem.quality, 0, 23))} disabled={busy} />
            {/if}
            <label class="switch" title={gem.enabled ? "Turn this gem off" : "Turn this gem on"}>
              <input type="checkbox" checked={gem.enabled}
                onchange={(e) => setGem(selIndex, j, "enabled", (e.currentTarget as HTMLInputElement).checked)} disabled={busy} />
              <span></span>
            </label>
            <button class="x" onclick={() => removeGem(selIndex, j)} disabled={busy} aria-label="Remove gem">✕</button>
          </div>
        {/each}
      </div>

      <div class="add-support">
        {#if supportCount(group) < MAX_SUPPORTS}
          <GemPicker gems={supportGems} {fits} placeholder="Add a support gem" disabled={busy} onPick={(n) => addSupport(selIndex, n)} />
        {/if}
        <p class="sockets" class:full={supportCount(group) >= MAX_SUPPORTS} class:over={supportCount(group) > MAX_SUPPORTS}>
          {supportCount(group)} / {MAX_SUPPORTS} support sockets.
          {#if supportCount(group) > MAX_SUPPORTS}
            That's more than a skill gem can have (only a corrupted gem can reach 6). Remove one.
          {:else if supportCount(group) === MAX_SUPPORTS}
            That's the most a skill gem can have.
          {:else}
            Skill gems start with 2; Jeweller's Orbs raise that to 3, 4 or 5.
          {/if}
        </p>
      </div>

      {#if shownGem && group.index}
        <GemDetails
          group={group.index}
          gem={gemIndex + 1}
          icon={shownGem.icon ?? iconOf.get(shownGem.name)}
          color={shownGem.color ?? colorOf.get(shownGem.name)}
          stamp={[groups, mainGroup]}
          isMainSkill={isMain(group) && gemIndex === 0 && !shownGem.support}
          {stats} />
      {/if}
    {:else}
      <div class="blank">
        <p>Pick a skill on the left to see and edit its gems.</p>
        <p class="tip">Search tips: type initials like <b>ctf</b> for Cold to Fire, or filter by tag with <b>:fire</b>, <b>:minion</b>, <b>:-attack</b>.</p>
      </div>
    {/if}
  </section>
</div>

<style>
  .skills { flex: 1; display: grid; grid-template-columns: 19rem minmax(0, 1fr); grid-template-rows: auto minmax(0, 1fr); height: 100%; min-height: 0; }
  .new {
    grid-column: 1 / -1; display: flex; align-items: center; gap: 0.8rem;
    padding: 0.7rem 1rem; border-bottom: 1px solid var(--line); background: var(--panel); position: relative; z-index: 5;
  }
  .new-label { color: var(--muted); font-size: 0.8rem; white-space: nowrap; }
  .new-picker { flex: 1; max-width: 46rem; }
  .groups { border-right: 1px solid var(--line); padding: 0.9rem; overflow: auto; background: var(--panel); }
  .empty { color: var(--muted); font-size: 0.85rem; }
  .section { font-size: 0.68rem; text-transform: uppercase; letter-spacing: 0.08em; color: var(--muted); margin: 1rem 0 0.35rem; }
  .group-row {
    display: flex; align-items: center; gap: 0.55rem; width: 100%; text-align: left;
    background: none; border: 1px solid transparent; border-radius: 6px; color: var(--text);
    padding: 0.45rem 0.55rem; font: inherit; cursor: pointer; margin-bottom: 0.15rem;
  }
  .group-row:hover { background: var(--panel-2); }
  .group-row.selected { background: var(--selected); border-color: var(--accent); }
  .group-row.off { opacity: 0.5; }
  .group-row.granted { cursor: default; }
  .row-pick {
    display: flex; align-items: center; gap: 0.55rem; flex: 1; min-width: 0; text-align: left;
    background: none; border: 0; padding: 0; color: inherit; font: inherit; cursor: pointer;
  }
  .gname { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .links { display: flex; gap: 2px; }
  .links i { width: 5px; height: 5px; border-radius: 50%; background: #8fb3d9; display: block; }
  .count { display: flex; align-items: center; gap: 0.3rem; text-transform: none; letter-spacing: 0; font-weight: 400; font-size: 0.82rem; color: var(--muted); cursor: pointer; white-space: nowrap; }
  .star-btn { background: none; border: 0; color: var(--muted); font-size: 1rem; cursor: pointer; padding: 0 0.2rem; }
  .star-btn:hover:not(:disabled) { color: var(--accent); }
  .star-btn.on { color: var(--accent); }

  .detail { padding: 1.1rem 1.4rem; overflow: auto; }
  .head { display: flex; align-items: center; gap: 0.6rem; }
  .head h2 { margin: 0; font-size: 1.2rem; font-weight: 600; }
  .spacer { flex: 1; }
  .main-btn.on { color: var(--accent); border-color: var(--accent); opacity: 1; }
  .danger:hover { color: var(--bad); border-color: var(--bad); }
  .sub { color: var(--muted); font-size: 0.85rem; margin: 0.35rem 0 1rem; }

  .gem-list { border: 1px solid var(--line); border-radius: 8px; overflow: hidden; }
  .gem-head, .gem-row {
    display: grid; grid-template-columns: 28px minmax(0, 1fr) 4.2rem 4.2rem 3rem 2rem;
    align-items: center; gap: 0.6rem; padding: 0.45rem 0.8rem;
  }
  .gem-head { font-size: 0.7rem; text-transform: uppercase; letter-spacing: 0.06em; color: var(--muted); background: var(--panel); }
  .gem-row { border-top: 1px solid var(--line); }
  .gem-row:first-of-type { background: rgba(107, 63, 10, 0.22); }
  .gem-row.support .gem-name { padding-left: 0.6rem; }
  .gem-row.disabled { opacity: 0.45; }
  .gem-row .na { text-align: center; color: var(--muted); }
  .gem-name {
    display: flex; flex-direction: column; min-width: 0; align-items: flex-start; text-align: left;
    background: none; border: 0; padding: 0; font: inherit; color: inherit; cursor: pointer;
  }
  .gem-name:hover span:first-child { text-decoration: underline; }
  .gem-row.picked { box-shadow: inset 3px 0 0 var(--accent); }
  .err { color: var(--bad); font-size: 0.75rem; }
  .gem-row input[type="number"] {
    width: 100%; background: var(--bg); color: var(--text);
    border: 1px solid var(--line); border-radius: 4px; padding: 0.2rem 0.3rem; font: inherit; text-align: center;
  }
  .x { background: none; border: 0; color: var(--muted); cursor: pointer; font-size: 0.9rem; }
  .x:hover { color: var(--bad); }
  .switch { position: relative; display: inline-block; width: 2rem; height: 1.1rem; }
  .switch input { opacity: 0; width: 0; height: 0; }
  .switch span { position: absolute; inset: 0; background: var(--line); border-radius: 1rem; cursor: pointer; transition: background 0.15s; }
  .switch span::before {
    content: ""; position: absolute; width: 0.8rem; height: 0.8rem; left: 0.15rem; top: 0.15rem;
    background: var(--text); border-radius: 50%; transition: transform 0.15s;
  }
  .switch input:checked + span { background: var(--accent); }
  .switch input:checked + span::before { transform: translateX(0.9rem); }
  .add-support { margin-top: 0.8rem; max-width: 46rem; }
  .sockets { color: var(--muted); font-size: 0.8rem; margin: 0.4rem 0 0; }
  .sockets.full { color: var(--accent); }
  .sockets.over { color: var(--bad); }
  .blank { color: var(--muted); padding-top: 2rem; }
  .tip b { color: var(--text); }
</style>
