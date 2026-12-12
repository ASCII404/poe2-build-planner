<script lang="ts">
  // Skill groups: one active skill plus its supports per group, like PoB's
  // Skills tab. Every change is sent to the engine, which recalculates.
  import type { GemInfo, SkillGroup } from "../lib/engine";

  interface Props {
    groups: SkillGroup[];
    mainGroup: number;
    gems: GemInfo[];
    busy: boolean;
    onChange: (groups: SkillGroup[], mainGroup: number) => void;
  }
  let { groups, mainGroup, gems, busy, onChange }: Props = $props();

  // Groups granted by items or passives are shown but can't be edited here.
  const editable = $derived(groups.filter((g) => !g.source));
  const granted = $derived(groups.filter((g) => g.source));
  // Some gems share a name (e.g. a skill and its granted version), so dedupe.
  const activeNames = $derived([...new Set(gems.filter((g) => !g.support).map((g) => g.name))]);
  const supportNames = $derived([...new Set(gems.filter((g) => g.support).map((g) => g.name))]);

  let newSkill = $state("");

  const clone = (): SkillGroup[] =>
    editable.map((g) => ({ label: g.label, enabled: g.enabled, gems: g.gems.map((x) => ({ ...x })) }));

  // Index among all groups (what PoB calls the main socket group).
  const pobIndex = (g: SkillGroup) => g.index ?? 0;

  function commit(next: SkillGroup[], main = mainGroup) {
    // Editable groups come first in the engine's list; keep main in range.
    onChange(next, Math.min(Math.max(1, main), Math.max(1, next.length + granted.length)));
  }

  function addGroup() {
    const name = newSkill.trim();
    if (!name) return;
    const next = clone();
    next.push({ enabled: true, gems: [{ name, level: 20, quality: 0, enabled: true }] });
    newSkill = "";
    commit(next, next.length);
  }

  function removeGroup(i: number) {
    const next = clone();
    next.splice(i, 1);
    commit(next, mainGroup > i + 1 ? mainGroup - 1 : mainGroup);
  }

  function addSupport(i: number, name: string) {
    if (!name.trim()) return;
    const next = clone();
    next[i].gems.push({ name: name.trim(), level: 20, quality: 0, enabled: true });
    commit(next);
  }

  function removeGem(i: number, j: number) {
    const next = clone();
    next[i].gems.splice(j, 1);
    if (next[i].gems.length === 0) next.splice(i, 1);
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

  const num = (e: Event, fallback: number) => {
    const v = parseInt((e.currentTarget as HTMLInputElement).value, 10);
    return Number.isFinite(v) ? v : fallback;
  };
</script>

<datalist id="active-gems">
  {#each activeNames as n (n)}<option value={n}></option>{/each}
</datalist>
<datalist id="support-gems">
  {#each supportNames as n (n)}<option value={n}></option>{/each}
</datalist>

<div class="skills">
  <form class="add" onsubmit={(e) => { e.preventDefault(); addGroup(); }}>
    <input list="active-gems" placeholder="Add a skill gem, e.g. Fireball" bind:value={newSkill} disabled={busy} />
    <button class="primary" disabled={busy || !newSkill.trim()}>Add skill</button>
  </form>

  {#if editable.length === 0}
    <p class="empty">No skills yet. Add your main skill above, then its support gems.</p>
  {/if}

  {#each editable as group, i (i)}
    <div class="group" class:off={!group.enabled}>
      <div class="group-head">
        <label class="main" title="The skill whose damage the stats show">
          <input type="radio" name="main-skill" checked={pobIndex(group) === mainGroup} onchange={() => commit(clone(), pobIndex(group))} disabled={busy} />
          Main skill
        </label>
        <strong>{group.display || group.gems[0]?.name}</strong>
        <span class="spacer"></span>
        <button class="small" onclick={() => toggleGroup(i)} disabled={busy}>{group.enabled ? "Disable" : "Enable"}</button>
        <button class="small" onclick={() => removeGroup(i)} disabled={busy}>Remove</button>
      </div>
      <table>
        <thead><tr><th>Gem</th><th>Level</th><th>Quality</th><th>On</th><th></th></tr></thead>
        <tbody>
          {#each group.gems as gem, j (j)}
            <tr class:support={gem.support} class:bad={gem.error}>
              <td>
                {gem.name}
                {#if gem.error}<div class="err">{gem.error}</div>{/if}
              </td>
              <td><input type="number" min="1" max="40" value={gem.level} onchange={(e) => setGem(i, j, "level", num(e, gem.level))} disabled={busy} /></td>
              <td><input type="number" min="0" max="23" value={gem.quality} onchange={(e) => setGem(i, j, "quality", num(e, gem.quality))} disabled={busy} /></td>
              <td><input type="checkbox" checked={gem.enabled} onchange={(e) => setGem(i, j, "enabled", (e.currentTarget as HTMLInputElement).checked)} disabled={busy} /></td>
              <td><button class="small" onclick={() => removeGem(i, j)} disabled={busy} aria-label="Remove gem">✕</button></td>
            </tr>
          {/each}
        </tbody>
      </table>
      <form class="add-support" onsubmit={(e) => {
        e.preventDefault();
        const input = (e.currentTarget as HTMLFormElement).elements.namedItem("support") as HTMLInputElement;
        addSupport(i, input.value);
        input.value = "";
      }}>
        <input name="support" list="support-gems" placeholder="Add a support gem" disabled={busy} />
        <button class="small" disabled={busy}>Add</button>
      </form>
    </div>
  {/each}

  {#if granted.length}
    <h3>Granted by items and passives</h3>
    {#each granted as group (group.index)}
      <div class="group granted">
        <label class="main">
          <input type="radio" name="main-skill" checked={pobIndex(group) === mainGroup} onchange={() => commit(clone(), pobIndex(group))} disabled={busy} />
          Main skill
        </label>
        <strong>{group.display || group.gems.map((g) => g.name).join(", ")}</strong>
      </div>
    {/each}
  {/if}
</div>

<style>
  .skills { padding: 1rem; overflow: auto; height: 100%; }
  .add, .add-support { display: flex; gap: 0.5rem; }
  .add { margin-bottom: 1rem; }
  .add input { flex: 1; }
  .add-support { margin-top: 0.5rem; }
  .add-support input { flex: 1; }
  input:not([type]), input[list], input[name] {
    background: var(--bg); color: var(--text); border: 1px solid var(--line);
    border-radius: 6px; padding: 0.4rem 0.6rem; font: inherit;
  }
  input[type="number"] {
    width: 4rem; background: var(--bg); color: var(--text);
    border: 1px solid var(--line); border-radius: 4px; padding: 0.2rem 0.3rem; font: inherit;
  }
  .group { background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 0.75rem 0.9rem; margin-bottom: 0.75rem; }
  .group.off { opacity: 0.55; }
  .group-head { display: flex; align-items: center; gap: 0.75rem; margin-bottom: 0.4rem; }
  .spacer { flex: 1; }
  .main { font-size: 0.8rem; color: var(--muted); display: flex; align-items: center; gap: 0.3rem; text-transform: none; letter-spacing: 0; margin: 0; font-weight: 400; }
  table { width: 100%; border-collapse: collapse; font-size: 0.9rem; }
  th { text-align: left; color: var(--muted); font-weight: 500; font-size: 0.75rem; padding: 0.2rem 0.3rem; }
  td { padding: 0.2rem 0.3rem; border-top: 1px solid var(--line); }
  tr.support td:first-child { color: #8fb3d9; padding-left: 1rem; }
  tr.bad td:first-child { color: var(--bad); }
  .err { font-size: 0.75rem; }
  button.small { padding: 0.15rem 0.5rem; font-size: 0.8rem; }
  .empty { color: var(--muted); }
  .granted { display: flex; gap: 0.75rem; align-items: center; }
</style>
