<script lang="ts">
  // A guide loaded from an in-game .build file (for example one from a
  // build site): level stages for skills, passives in the order to take
  // them, and the guide's gear, equipped from its uniques and gear notes.
  import type { BuildPlan } from "../lib/engine";
  import { noteLines, slotName, stageFor, stageLabel, stageLevel, stepBreakdown } from "../lib/plan";

  interface Props {
    plan: BuildPlan;
    busy: boolean;
    onStage: (level: number) => void;
    onSteps: (steps: number | undefined) => void;
  }
  let { plan, busy, onStage, onSteps }: Props = $props();

  const current = $derived(stageFor(plan.stages, plan.level));
  // Steps are numbered by their place in the file (unmatched entries leave gaps).
  const lastStep = $derived(plan.steps.length ? plan.steps[plan.steps.length - 1].step : 0);
  const allTaken = $derived(plan.steps_taken >= lastStep);
</script>

<div class="plan">
  <section class="head">
    <h2>{plan.name}</h2>
    {#if plan.author}<div class="muted">by {plan.author}</div>{/if}
    {#if plan.link}<div class="muted link" title="Guide link from the file">{plan.link}</div>{/if}
    {#if plan.unresolved.length}
      <div class="warn">
        Couldn't match {plan.unresolved.length} entr{plan.unresolved.length === 1 ? "y" : "ies"} with Path of Building's data:
        {plan.unresolved.join(", ")}
      </div>
    {/if}
  </section>

  {#if plan.stages.length > 1}
    <section>
      <h3>Skills by level</h3>
      <div class="stages">
        {#each plan.stages as stage (stage.from)}
          <button class:active={stage === current} disabled={busy} onclick={() => onStage(stageLevel(stage))}>
            {stageLabel(stage)}
          </button>
        {/each}
      </div>
      <p class="muted">Picking a stage loads its skills and sets your level to the start of it.</p>
    </section>
  {/if}

  <div class="columns">
    <section class="steps">
      <h3>
        Passives in order
        <span class="muted" title={`The guide's ${plan.steps.length} steps: ${stepBreakdown(plan.steps)}. Steps aren't all passive points: quest rewards give points, ascendancy passives use their own 8, and a weapon set passive is listed once per set.`}>
          Step {Math.min(plan.steps_taken, lastStep)} of {lastStep}
        </span>
        {#if !allTaken}<button class="small" disabled={busy} onclick={() => onSteps(undefined)}>Take all</button>{/if}
      </h3>
      <p class="muted breakdown">{stepBreakdown(plan.steps)}</p>
      <ol>
        {#each plan.steps as step (step.step)}
          <li class:taken={step.step <= plan.steps_taken} class:quest={step.quest}>
            <button class="step" disabled={busy} onclick={() => onSteps(step.step)} title="Take the passives up to this step">
              <span class="num">{step.step}</span>
              <span class="name">{step.name}</span>
            </button>
            {#each noteLines(step.note) as line, i (i)}<div class="note">{line}</div>{/each}
          </li>
        {/each}
      </ol>
    </section>

    <section class="notes">
      {#if plan.description}
        <h3>Guide notes</h3>
        <pre>{plan.description}</pre>
      {/if}
      {#if plan.items.length}
        <h3>Gear</h3>
        <p class="muted">
          Uniques are equipped by name. For other slots the guide only names a base and its stat priorities, so a
          "Guide Recommended" rare is made from them (best tier for item level 82, middle roll). Change it in Items with
          "Edit mods".
        </p>
        {#each plan.items as item, i (i)}
          <div class="item">
            <div class="slot">
              {item.equipped ?? slotName(item.slot)}{item.unique ? ` · ${item.unique}` : item.base ? ` · ${item.base}` : ""}
              {#if item.kind === "unique"}<span class="tag ok">equipped</span>{/if}
              {#if item.kind === "recommended"}<span class="tag ok">recommended craft equipped</span>{/if}
            </div>
            {#if item.problem}<div class="warn">Not equipped: {item.problem}</div>{/if}
            {#if item.missed?.length}
              <div class="muted small-text">Not added (trade filters or not on this base): {item.missed.join(" · ")}</div>
            {/if}
            {#if item.note}<pre>{item.note}</pre>{/if}
          </div>
        {/each}
      {/if}
    </section>
  </div>
</div>

<style>
  .plan { flex: 1; overflow: auto; padding: 0.8rem 1rem; display: flex; flex-direction: column; gap: 0.8rem; }
  h2 { margin: 0; font-size: 1.1rem; color: var(--accent); }
  h3 { margin: 0 0 0.4rem; font-size: 0.9rem; display: flex; gap: 0.6rem; align-items: center; }
  .muted { color: var(--muted); font-size: 0.85rem; }
  .breakdown { margin: 0 0 0.4rem; }
  .link { word-break: break-all; }
  .warn { margin-top: 0.4rem; color: var(--bad); font-size: 0.85rem; }
  .stages { display: flex; gap: 0.4rem; flex-wrap: wrap; }
  .stages button.active { border-color: var(--accent); color: var(--accent); }
  .columns { display: grid; grid-template-columns: minmax(260px, 1fr) minmax(260px, 1fr); gap: 1rem; min-height: 0; }
  ol { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 0.2rem; }
  li { padding: 0.25rem 0.4rem; border-radius: 6px; opacity: 0.6; }
  li.taken { opacity: 1; background: rgba(255, 255, 255, 0.03); }
  li.quest .name { color: var(--muted); font-style: italic; }
  .step { display: flex; gap: 0.5rem; align-items: baseline; background: none; border: none; padding: 0; color: var(--text); text-align: left; cursor: pointer; font: inherit; }
  .num { color: var(--muted); min-width: 2rem; text-align: right; font-variant-numeric: tabular-nums; }
  .note { margin-left: 2.5rem; color: var(--muted); font-size: 0.8rem; }
  .small { padding: 0.15rem 0.5rem; font-size: 0.8rem; }
  pre { white-space: pre-wrap; font: inherit; font-size: 0.82rem; color: var(--text); margin: 0 0 0.6rem; }
  .item { margin-bottom: 0.5rem; }
  .slot { font-weight: 600; font-size: 0.85rem; display: flex; gap: 0.5rem; align-items: center; flex-wrap: wrap; }
  .tag { font-size: 0.7rem; font-weight: 500; padding: 0.05rem 0.4rem; border-radius: 999px; border: 1px solid var(--border, #444); }
  .tag.ok { color: var(--good, #7c6); border-color: currentColor; }
  .small-text { font-size: 0.78rem; margin: 0.15rem 0; }
</style>
