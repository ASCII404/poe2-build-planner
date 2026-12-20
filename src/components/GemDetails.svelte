<script lang="ts">
  // Everything about one gem, as Path of Building describes it: its stats at
  // its level, its description (keywords explained on hover), and what it
  // changes in the build (the build with it against without it).
  import { editor, type GemDetails } from "../lib/engine";
  import { gemColor } from "../lib/gems";
  import { impactList } from "../lib/overview";
  import GemIcon from "./GemIcon.svelte";
  import KeywordText from "./KeywordText.svelte";
  import NotCounted from "./NotCounted.svelte";

  interface Props {
    group: number;
    gem: number;
    icon?: string;
    color?: number;
    /** Changes whenever the build does, so the details are fetched again. */
    stamp: unknown;
    stats: Record<string, number>;
    /** The main skill's own gem: its damage is the stats panel's, not a change. */
    isMainSkill?: boolean;
  }
  let { group, gem, icon, color, stamp, stats, isMainSkill = false }: Props = $props();
  const DPS_KEYS = new Set(["CombinedDPS", "TotalDPS", "TotalDotDPS", "AverageHit", "Speed", "CritChance", "HitChance"]);

  let info = $state<GemDetails | null>(null);
  let error = $state("");
  $effect(() => {
    void stamp;
    let stale = false;
    error = "";
    editor
      .gemDetails({ group, gem })
      .then((r) => { if (!stale) info = r; })
      .catch((e) => { if (!stale) { info = null; error = String(e); } });
    return () => { stale = true; };
  });

  // Group the tooltip lines into blocks between separators.
  const blocks = $derived.by(() => {
    const out: { text?: string; kind: string }[][] = [[]];
    for (const l of info?.lines ?? []) {
      if (l.kind === "separator") { if (out[out.length - 1].length) out.push([]); }
      else out[out.length - 1].push(l);
    }
    return out.filter((b) => b.length);
  });
  // DPS change as a % of the build without the gem: stats are "with" when the
  // gem is on, "without" when it's off.
  const impact = $derived.by(() => {
    if (!info?.deltas) return [];
    const withStats = info.enabled ? stats : Object.fromEntries(Object.entries(info.deltas).map(([k, d]) => [k, (stats[k] ?? 0) + d]));
    const list = impactList(info.deltas, { ...stats, ...withStats });
    return isMainSkill ? list.filter((c) => !DPS_KEYS.has(c.key)) : list;
  });
</script>

<div class="gem-details">
  {#if info}
    <div class="gd-head">
      <GemIcon {icon} name={info.name} {color} support={info.support} size={40} />
      <div>
        <h3 style="color: {gemColor(color)}">{info.name}</h3>
        <div class="type">{info.type}{#if info.tags} · {info.tags}{/if}</div>
      </div>
    </div>
    <div class="cols">
      <div class="tooltip">
        {#each blocks as block, i (i)}
          <div class="block">
            {#each block as l, j (j)}
              {#if l.kind === "muted" && l.text === info.tags}
                <!-- tags already shown -->
              {:else}
                <div class="line {l.kind}"><KeywordText text={l.text ?? ""} />{#if l.kind === "unsupported"}<NotCounted />{/if}</div>
              {/if}
            {/each}
          </div>
        {/each}
      </div>
      <div class="impact">
        <h4>What it does for your build</h4>
        {#if isMainSkill}<p class="note">This is your main skill: the stats panel shows its damage.</p>{/if}
        {#if impact.length}
          {#if !info.enabled}<p class="note">This gem is off. Turned on, it would give:</p>{/if}
          {#each impact as c (c.key)}
            <div class="chg" class:good={c.good} class:bad={!c.good}><span>{c.label}</span><b>{c.text}</b></div>
          {/each}
          {#if info.changes?.length}
            <details open>
              <summary>All changes Path of Building reports</summary>
              {#each info.changes as line, i (i)}<div class="pobline">{line}</div>{/each}
            </details>
          {/if}
        {:else if info.changes?.length && !isMainSkill}
          {#each info.changes as line, i (i)}<div class="pobline">{line}</div>{/each}
        {:else}
          <p class="note">{#if !isMainSkill}No change to the stats shown. {info.support ? "It may not support this skill, or its effect isn't modelled by Path of Building." : "Make it the main skill to see its damage."}{/if}</p>
        {/if}
      </div>
    </div>
  {:else if error}
    <p class="err">{error}</p>
  {:else}
    <p class="note">Loading gem details…</p>
  {/if}
</div>

<style>
  .gem-details { margin-top: 1.1rem; border: 1px solid var(--line); border-radius: 8px; padding: 0.9rem 1rem; background: var(--panel); }
  .gd-head { display: flex; align-items: center; gap: 0.7rem; margin-bottom: 0.7rem; }
  h3 { margin: 0; font-size: 1.05rem; text-transform: none; letter-spacing: 0; }
  .type { color: var(--muted); font-size: 0.8rem; }
  .cols { display: grid; grid-template-columns: minmax(0, 1.3fr) minmax(0, 1fr); gap: 1.2rem; }
  .block { padding: 0.45rem 0; border-top: 1px solid var(--line); }
  .block:first-child { border-top: 0; padding-top: 0; }
  .line { font-size: 0.86rem; line-height: 1.45; }
  .line.info { color: #9fc5c2; }
  .line.muted { color: var(--muted); }
  .line.description { color: #d8c99c; font-style: italic; }
  .line.stat { color: #a9a9ff; }
  .line.title { color: var(--accent); font-weight: 600; }
  .line.unsupported { color: #a9a9ff; opacity: 0.75; }
  .line.warning { color: var(--bad); }
  h4 { margin: 0 0 0.5rem; font-size: 0.72rem; text-transform: uppercase; letter-spacing: 0.07em; color: var(--muted); }
  .chg { display: flex; justify-content: space-between; font-size: 0.86rem; padding: 0.15rem 0; }
  .chg.good b { color: var(--good, #7db87a); }
  .chg.bad b { color: var(--bad); }
  .note { color: var(--muted); font-size: 0.83rem; }
  .err { color: var(--bad); }
  details { margin-top: 0.6rem; font-size: 0.8rem; color: var(--muted); }
  .pobline { font-size: 0.8rem; color: var(--muted); padding: 0.1rem 0; }
</style>
