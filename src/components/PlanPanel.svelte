<script lang="ts">
  // A guide loaded from an in-game .build file (for example one from a
  // build site): level stages for skills, passives in the order to take
  // them, and the guide's gear, equipped from its uniques and gear notes.
  import type { BuildPlan } from "../lib/engine";
  import { noteLines, passiveHighlights, slotName, stageFor, stageLevel, stageSteps, stageTitle, stepBreakdown } from "../lib/plan";

  interface Props {
    plan: BuildPlan;
    busy: boolean;
    onStage: (level: number) => void;
    onSteps: (steps: number | undefined) => void;
    /** Pick another .build file; it replaces this guide. */
    onLoadAnother: () => void;
  }
  let { plan, busy, onStage, onSteps, onLoadAnother }: Props = $props();

  const current = $derived(stageFor(plan.stages, plan.level));
  // The stage's own steps: a guide can take some passives at some levels
  // only (and respec them later), so the others aren't allocated now.
  const steps = $derived(stageSteps(plan.steps));
  const staged = $derived(steps.length < plan.steps.length);
  // Steps are numbered by their place in the file (unmatched entries leave gaps).
  const lastStep = $derived(steps.length ? steps[steps.length - 1].step : 0);
  const allTaken = $derived(plan.steps_taken >= lastStep);
  const takenCount = $derived(steps.filter((s) => s.step <= plan.steps_taken).length);
  const highlights = $derived(passiveHighlights(steps));
  const stepKind = (s: BuildPlan["steps"][number]) =>
    s.ascendancy ? "Ascendancy" : s.weapon_set ? `Weapon set ${s.weapon_set}` : "";
</script>

<div class="plan">
  <div class="head">
    <div class="title">
      <h2>{plan.name}</h2>
      <p class="sub">
        {#if plan.author}by {plan.author}{/if}{#if plan.author && plan.link} · {/if}{#if plan.link}<span class="link" title="Guide link from the file">{plan.link}</span>{/if}
        {#if !plan.author && !plan.link}{plan.snapshot ? "A character loaded from a .build file." : "A guide loaded from a .build file."}{/if}
      </p>
    </div>
    <span class="loaded">{plan.snapshot ? "Build loaded" : "Guide loaded"}</span>
    <button onclick={onLoadAnother} disabled={busy} title="Open another .build file. It replaces this guide and the build it set up.">Load another guide…</button>
  </div>

  {#if plan.unresolved.length}
    <div class="warn">
      Couldn't match {plan.unresolved.length} entr{plan.unresolved.length === 1 ? "y" : "ies"} with Path of Building's data:
      {plan.unresolved.join(", ")}
    </div>
  {/if}

  {#if plan.stages.length > 1}
    <div class="stages" role="group" aria-label="Skills by level">
      {#each plan.stages as stage (stage.from)}
        <button
          class:active={stage === current}
          disabled={busy}
          onclick={() => onStage(stageLevel(stage))}
          title="Acts are named from the area level of each act's last quest; your level may run a little ahead or behind"
        >
          {stageTitle(stage, plan.acts)}
        </button>
      {/each}
    </div>
  {/if}

  {#if plan.snapshot}
    <section class="stage-banner">
      <div class="stage-text">
        <div class="eyebrow">Character snapshot · Level {plan.character_level ?? plan.level}</div>
        <div>
          This file is one finished character, not a levelling guide: it lists the passives and skills the character has, in no particular
          order, with no levels to take them at. All of them are loaded. The level is worked out from the passives spent.
        </div>
      </div>
    </section>

    <div class="columns">
      <section class="card">
        <h3>Passive tree</h3>
        <p class="hint">{stepBreakdown(steps)}</p>
        {#each [["Keystones", highlights.keystones], ["Ascendancy", highlights.ascendancy], ["Notables", highlights.notables]] as [label, names] (label)}
          {#if names.length}
            <div class="eyebrow muted group-label">{label} · {names.length}</div>
            <div class="chips">
              {#each names as name (name)}<span class="chip">{name}</span>{/each}
            </div>
          {/if}
        {/each}
        <p class="hint">See them on the tree in the Tree tab. Quest rewards are in Configuration.</p>
      </section>

      <section class="card">
        <h3>Gear and skills</h3>
        <p class="hint">
          The file has no gear, no gem levels and no character level: build sites' .build exports carry only the passive tree and the skill
          gems with their supports. The skills are in the Skills tab at gem level 20.
        </p>
      </section>
    </div>
  {:else}
  <section class="stage-banner">
    <div class="stage-text">
      <div class="eyebrow">{current ? stageTitle(current, plan.acts) : `Level ${plan.level}`} · Skills and passives</div>
      <div>
        {#if plan.stages.length > 1}Picking a stage loads the build as the guide has it at those levels: its passives, skills and gear, and the stats and damage that come with them. Take fewer passives by clicking a step.{:else}Take the guide's passives in order, then check the gear it recommends.{/if}
      </div>
    </div>
    <div class="stage-side">
      <span class="count" title={`${staged ? "This stage's" : "The guide's"} ${steps.length} steps: ${stepBreakdown(steps)}. Steps aren't all passive points: quest rewards give points, ascendancy passives use their own 8, and a weapon set passive is listed once per set.`}>
        {takenCount} / {steps.length} steps taken
      </span>
      {#if !allTaken}<button class="small" disabled={busy} onclick={() => onSteps(undefined)}>Take all</button>{/if}
    </div>
  </section>

  <div class="columns">
    <section class="card">
      <h3>Passive steps</h3>
      <p class="hint">Allocation order · {stepBreakdown(steps)}{#if staged} at these levels · greyed steps are for other levels{/if}</p>
      <ol>
        {#each plan.steps as step (step.step)}
          {@const taken = !step.other_stage && step.step <= plan.steps_taken}
          <li>
            <button
              class="step"
              class:taken
              class:quest={step.quest}
              class:other={step.other_stage}
              disabled={busy || step.other_stage}
              onclick={() => onSteps(step.step)}
              title={[step.name, ...noteLines(step.note), stepKind(step) || "", taken ? "Taken" : "",
                step.other_stage ? "The guide takes this passive at other levels" : "Click to take the passives up to this step"].filter(Boolean).join("\n")}
            >
              <span class="num">{step.step}</span>
              <span class="step-text">
                <span class="name">{step.name}</span>
                {#if noteLines(step.note).length || stepKind(step)}
                  <span class="note">{[...noteLines(step.note), stepKind(step) || ""].filter(Boolean).join(" · ")}</span>
                {/if}
              </span>
            </button>
          </li>
        {/each}
      </ol>
    </section>

    <section class="card">
      <h3>Gear and skills</h3>
      <p class="hint">
        Uniques are equipped by name. For other slots the guide names a base and its stat priorities, so a "Guide Recommended" rare is
        made from them (best tier for item level 82, middle roll). Change it in Items with "Edit mods".
      </p>
      {#if plan.description}
        <div class="gear">
          <div class="eyebrow muted">Guide notes</div>
          <pre>{plan.description}</pre>
        </div>
      {/if}
      {#each plan.items as item, i (i)}
        <div class="gear">
          <div class="eyebrow muted">
            {item.equipped ?? slotName(item.slot)}
            {#if item.kind === "unique"}<span class="tag ok">equipped</span>{/if}
            {#if item.kind === "recommended"}<span class="tag ok">recommended craft equipped</span>{/if}
          </div>
          <div class="gear-name" class:unique={!!item.unique} class:rare={!item.unique}>{item.unique ?? item.base ?? slotName(item.slot)}</div>
          {#if item.problem}<div class="warn">Not equipped: {item.problem}</div>{/if}
          {#if item.missed?.length}
            <div class="note">Not added (trade filters or not on this base): {item.missed.join(" · ")}</div>
          {/if}
          {#if item.note}<pre>{item.note}</pre>{/if}
        </div>
      {:else}
        {#if !plan.description}<p class="hint">This guide doesn't list any gear.</p>{/if}
      {/each}
    </section>
  </div>
  {/if}
</div>

<style>
  .plan { flex: 1; overflow: auto; padding: 1.3rem 1.3rem 1.5rem; display: flex; flex-direction: column; gap: 0.9rem; }
  .head { display: flex; align-items: flex-start; gap: 1rem; }
  .title { flex: 1; min-width: 0; }
  h2 { margin: 0; font-size: 1.35rem; font-weight: 600; color: var(--text); }
  .sub { margin: 0.25rem 0 0; color: var(--muted); font-size: 0.88rem; }
  .link { word-break: break-all; }
  .loaded { flex: none; padding: 0.4rem 0.8rem; border-radius: 6px; background: var(--panel-2); border: 1px solid var(--line); font-weight: 600; font-size: 0.9rem; }
  .warn { color: var(--bad); font-size: 0.85rem; }
  .stages { display: flex; gap: 0.45rem; flex-wrap: wrap; }
  .stages button { font-weight: 600; font-size: 0.9rem; padding: 0.4rem 0.7rem; }
  .stages button.active { background: var(--deep); border-color: var(--accent); color: #eae6e3; opacity: 1; }
  .stage-banner {
    display: flex; align-items: center; gap: 1rem; padding: 0.7rem 0.85rem; border-radius: 6px;
    background: linear-gradient(90deg, rgba(107, 63, 10, 0.35), var(--panel)); border: 1px solid var(--edge); font-size: 0.92rem;
  }
  .stage-text { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 0.2rem; }
  .eyebrow { font-size: 0.72rem; font-weight: 700; text-transform: uppercase; letter-spacing: 0.08em; color: var(--muted); display: flex; gap: 0.5rem; align-items: center; }
  .eyebrow.muted { color: var(--muted); }
  .stage-side { display: flex; align-items: center; gap: 0.6rem; flex: none; }
  .count { color: var(--accent); font-weight: 600; font-size: 0.82rem; }
  .columns { display: grid; grid-template-columns: minmax(280px, 1fr) minmax(260px, 0.68fr); gap: 1rem; align-items: start; }
  @media (max-width: 1100px) { .columns { grid-template-columns: 1fr; } }
  .card { background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 0.8rem 0.8rem 0.9rem; min-width: 0; }
  h3 { margin: 0; font-size: 1.1rem; font-weight: 600; color: var(--text); text-transform: none; letter-spacing: 0; }
  .hint { color: var(--muted); font-size: 0.82rem; margin: 0.35rem 0 0.7rem; }
  /* Steps flow in as many columns as fit, one line each, so long guides need little scrolling. */
  ol { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: repeat(auto-fill, minmax(13.5rem, 1fr)); gap: 0.25rem; }
  .step {
    width: 100%; height: 100%; display: flex; align-items: center; gap: 0.45rem; text-align: left; padding: 0.22rem 0.4rem;
    background: var(--bg); border: 1px solid transparent; border-radius: 4px; color: var(--text); font: inherit; cursor: pointer;
  }
  .step:hover:not(:disabled) { border-color: var(--line); }
  .step.taken { background: var(--panel-2); }
  .num {
    flex: none; min-width: 1.6rem; height: 1.35rem; padding: 0 0.15rem; box-sizing: border-box; display: grid; place-items: center; border-radius: 4px;
    border: 1px solid var(--line); color: var(--muted); font-size: 0.78rem; font-weight: 600; font-variant-numeric: tabular-nums;
  }
  .taken .num { border-color: var(--accent); color: var(--accent); }
  .step-text { flex: 1; min-width: 0; display: flex; flex-direction: column; }
  .name, .step-text .note { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .name { font-weight: 600; font-size: 0.85rem; line-height: 1.25; }
  .step-text .note { font-size: 0.74rem; line-height: 1.2; }
  .quest .name { color: var(--muted); font-style: italic; }
  .note { color: var(--muted); font-size: 0.82rem; }
  .step.other { opacity: 0.45; cursor: default; }
  .gear { background: var(--bg); border: 1px solid var(--line); border-radius: 4px; padding: 0.55rem 0.6rem; margin-top: 0.5rem; }
  .gear-name { font-weight: 600; font-size: 0.95rem; margin-top: 0.2rem; }
  .gear-name.unique { color: #c07a3c; }
  .gear-name.rare { color: #d9c55a; }
  .small { padding: 0.15rem 0.55rem; font-size: 0.8rem; }
  pre { white-space: pre-wrap; font: inherit; font-size: 0.85rem; color: var(--text); margin: 0.25rem 0 0; }
  .tag { font-size: 0.68rem; font-weight: 500; padding: 0.02rem 0.4rem; border-radius: 999px; border: 1px solid currentColor; text-transform: none; letter-spacing: 0; }
  .tag.ok { color: var(--good); }
  .group-label { margin-top: 0.7rem; }
  .chips { display: flex; flex-wrap: wrap; gap: 0.35rem; margin-top: 0.35rem; }
  .chip { padding: 0.2rem 0.55rem; border-radius: 4px; background: var(--bg); border: 1px solid var(--line); font-size: 0.85rem; }
</style>
