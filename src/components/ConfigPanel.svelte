<script lang="ts">
  // Path of Building's configuration options. For now the Quest Rewards
  // section: a tick for each quest that gives a fixed reward, and a choice
  // for quests where you pick one of several rewards.
  import { editor, type ConfigOption } from "../lib/engine";

  interface Props {
    busy: boolean;
    /** Changes whenever the build does, so the options are read again. */
    stamp: unknown;
    onSet: (values: Record<string, boolean | string>) => void;
  }
  let { busy, stamp, onSet }: Props = $props();

  let options = $state<ConfigOption[]>([]);
  // Newer PoB2 (Beta): PoE2 1.0's quest rewards are free passives on the tree.
  let questPassives = $state(false);
  let error = $state("");
  $effect(() => {
    void stamp;
    let stale = false;
    editor
      .configOptions("Quest Rewards")
      .then((r) => { if (!stale) { options = r.options; questPassives = r.quest_passives === true; error = ""; } })
      .catch((e) => { if (!stale) error = String(e); });
    return () => { stale = true; };
  });

  // "Act 4: Halls Of The Dead" with the quest giver from the tooltip's first line.
  const giver = (o: ConfigOption) => o.tooltip?.split("\n")[0] ?? "";
  const rewardText = (o: ConfigOption) =>
    o.type === "check" ? (o.tooltip?.split("\n").slice(1).join(", ") ?? "") : "";
  const optionLabel = (label: string) => label.replace(/\s*\n\s*/g, ", ");
  const allOn = $derived(options.filter((o) => o.type === "check").every((o) => o.value === true));

  function setAll(on: boolean) {
    onSet(Object.fromEntries(options.filter((o) => o.type === "check").map((o) => [o.var, on])));
  }
</script>

<div class="config">
  <section>
    <header>
      <h3>Quest rewards</h3>
      <span class="spacer"></span>
      <button class="small" onclick={() => setAll(!allOn)} disabled={busy}>{allOn ? "Untick all" : "Tick all"}</button>
    </header>
    {#if questPassives}
      <p class="hint">
        The campaign's permanent rewards, which PoE2 1.0 gives as free passives. Tick the ones you've collected and pick the reward you
        chose where there's a choice. They cost no passive points. Path of Building always counts the quests that give passive skill
        points, so the point total follows your level.
      </p>
    {:else}
      <p class="hint">
        The stat rewards you've collected in the campaign. Untick the ones you skipped, and pick the reward you chose where a quest
        offers a choice. Path of Building always counts the quests that give passive skill points, so the point total follows your level.
      </p>
    {/if}
    {#if error}<p class="err">{error}</p>{/if}
    <div class="rows">
      {#each options as o (o.var)}
        <div class="q">
          <div class="where">
            <span class="label">{o.label}</span>
            {#if giver(o)}<span class="giver">{giver(o)}</span>{/if}
          </div>
          {#if o.type === "check"}
            <label class="check">
              <input type="checkbox" checked={o.value === true} disabled={busy}
                onchange={(e) => onSet({ [o.var]: (e.currentTarget as HTMLInputElement).checked })} />
              <span class:off={o.value !== true}>{rewardText(o)}</span>
            </label>
          {:else if o.type === "list"}
            <select value={String(o.value)} disabled={busy} onchange={(e) => onSet({ [o.var]: (e.currentTarget as HTMLSelectElement).value })}
              class:none={o.value === "None"}>
              {#each o.list ?? [] as item (item.value)}<option value={item.value}>{optionLabel(item.label)}</option>{/each}
            </select>
          {/if}
        </div>
      {/each}
    </div>
  </section>
</div>

<style>
  .config { padding: 1rem 1.2rem; overflow: auto; height: 100%; }
  section { max-width: 60rem; margin: 0 auto; background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 0.9rem 1rem; }
  header { display: flex; align-items: center; }
  h3 { margin: 0; font-size: 1rem; text-transform: none; letter-spacing: 0; }
  .spacer { flex: 1; }
  .hint { color: var(--muted); font-size: 0.84rem; margin: 0.4rem 0 0.8rem; }
  .rows { display: flex; flex-direction: column; }
  .q { display: grid; grid-template-columns: 17rem minmax(0, 1fr); gap: 1rem; align-items: center; padding: 0.4rem 0; border-top: 1px solid var(--line); }
  .where { display: flex; flex-direction: column; }
  .label { font-weight: 500; }
  .giver { color: var(--muted); font-size: 0.76rem; }
  .check {
    display: flex; align-items: center; gap: 0.5rem; cursor: pointer; color: #a9a9ff; font-size: 0.88rem;
    text-transform: none; letter-spacing: 0; font-weight: 400;
  }
  .check input { accent-color: var(--accent); width: 1rem; height: 1rem; }
  .check .off { color: var(--muted); text-decoration: line-through; }
  select {
    background: var(--bg); color: #a9a9ff; border: 1px solid var(--line); border-radius: 5px;
    padding: 0.3rem 0.45rem; font: inherit; font-size: 0.86rem; max-width: 100%;
  }
  select.none { color: var(--bad); }
  .err { color: var(--bad); }
  button.small { padding: 0.15rem 0.6rem; font-size: 0.78rem; }
</style>
