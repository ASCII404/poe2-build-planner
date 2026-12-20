<script lang="ts">
  // "Your builds": save the current build in the app and pick one to open.
  // Each build shows the game version and planner version it was saved with,
  // and a hint when it's from an older game version than this app's.
  import {
    deleteSavedBuild,
    describeSaved,
    formatGameVersion,
    isOlderGame,
    listSavedBuilds,
    renameSavedBuild,
    type SavedBuildInfo,
  } from "../lib/library";

  let {
    open = $bindable(false),
    canSave,
    busy,
    buildName,
    currentId,
    gameVersion,
    onSave,
    onOpen,
    onForget,
    onImport,
  }: {
    open?: boolean;
    canSave: boolean;
    busy: boolean;
    /** The Build name box's text (or the guide's name). */
    buildName: string;
    /** The saved build that's open now, if any. */
    currentId: string | null;
    /** The newest game version this app knows ("1_0"). */
    gameVersion: string | null;
    onSave: (asNew: boolean) => Promise<SavedBuildInfo | undefined>;
    onOpen: (id: string) => Promise<void>;
    /** The open build was deleted. */
    onForget: () => void;
    /** Opens a .build file (the header's Import build). */
    onImport: () => void;
  } = $props();

  let builds = $state.raw<SavedBuildInfo[]>([]);
  let error = $state<string | null>(null);
  let note = $state<string | null>(null);
  let filter = $state("");
  let renaming = $state<string | null>(null);
  let renameText = $state("");
  let deleting = $state<string | null>(null);

  const current = $derived(builds.find((b) => b.id === currentId) ?? null);
  let sort = $state<"updated" | "name" | "level">("updated");
  const shown = $derived.by(() => {
    const q = filter.trim().toLowerCase();
    const list = q ? builds.filter((b) => `${b.name} ${b.class ?? ""} ${b.ascendancy ?? ""} ${b.main_skill ?? ""}`.toLowerCase().includes(q)) : [...builds];
    if (sort === "name") list.sort((a, b) => a.name.localeCompare(b.name));
    else if (sort === "level") list.sort((a, b) => (b.level ?? 0) - (a.level ?? 0));
    else list.sort((a, b) => b.updated_at - a.updated_at);
    return list;
  });
  const olderCount = $derived(builds.filter((b) => isOlderGame(b, gameVersion)).length);

  async function refresh() {
    try {
      builds = await listSavedBuilds();
      error = null;
    } catch (e) {
      error = String(e);
    }
  }

  $effect(() => {
    if (open) refresh();
  });

  async function save(asNew: boolean) {
    note = null;
    const info = await onSave(asNew);
    if (info) {
      note = `Saved “${info.name}”.`;
      await refresh();
    }
  }

  async function openBuild(id: string) {
    note = null;
    await onOpen(id);
  }

  function startRename(b: SavedBuildInfo) {
    renaming = b.id;
    renameText = b.name;
    deleting = null;
  }

  async function finishRename() {
    const id = renaming;
    if (!id) return;
    renaming = null;
    try {
      await renameSavedBuild(id, renameText);
      await refresh();
    } catch (e) {
      error = String(e);
    }
  }

  async function remove(id: string) {
    deleting = null;
    try {
      await deleteSavedBuild(id);
      if (id === currentId) onForget();
      await refresh();
    } catch (e) {
      error = String(e);
    }
  }

  function when(ms: number): string {
    if (!ms) return "";
    const d = new Date(ms);
    const time = d.toLocaleTimeString(undefined, { hour: "2-digit", minute: "2-digit" });
    const day = new Date();
    day.setHours(0, 0, 0, 0);
    if (d >= day) return `Today, ${time}`;
    if (d.getTime() >= day.getTime() - 86_400_000) return `Yesterday, ${time}`;
    return `${d.toLocaleDateString(undefined, { day: "numeric", month: "short", year: d.getFullYear() === day.getFullYear() ? undefined : "numeric" })}, ${time}`;
  }
  /** "Sorceress · Stormweaver · Level 52 · Spark" */
  const describe = (b: SavedBuildInfo) =>
    [b.class, b.ascendancy, b.level ? `Level ${b.level}` : null, b.main_skill].filter(Boolean).join(" · ") || describeSaved(b);
  const nameToSave = $derived(buildName.trim() || "Unnamed build");
</script>

{#if open}
  <div class="library">
    <div class="head">
      <div class="title">
        <h2>Your builds</h2>
        <p class="sub">Open, rename or delete the builds you've saved on this PC. Game version {formatGameVersion(gameVersion)}.</p>
      </div>
      <div class="head-actions">
        <button onclick={onImport} disabled={busy} title="Open a .build file from the game's Build Planner or a build site">Import build</button>
        {#if current}
          <button onclick={() => save(true)} disabled={!canSave || busy} title="Keep “{current.name}” as it is and save this as another build">Save as new</button>
          <button class="primary" onclick={() => save(false)} disabled={!canSave || busy} title={`Save the build over “${current.name}”, named “${nameToSave}”`}>Save changes</button>
        {:else}
          <button class="primary" onclick={() => save(true)} disabled={!canSave || busy} title={`Save the current build in Your builds, as “${nameToSave}”`}>Save current build</button>
        {/if}
      </div>
    </div>

    {#if error}<div class="err">{error}</div>{/if}
    {#if note}<div class="ok">{note}</div>{/if}
    {#if olderCount}
      <div class="hint">
        {olderCount === 1 ? "1 build was" : `${olderCount} builds were`} made for an older game version. Passives, skills and items may
        have changed since; open it and check the tree before playing it.
      </div>
    {/if}

    <section class="box">
      <div class="bar">
        <input class="filter" placeholder="Filter builds…" bind:value={filter} spellcheck="false" />
        <span class="muted">{builds.length} saved build{builds.length === 1 ? "" : "s"}</span>
        <span class="spacer"></span>
        <select bind:value={sort} aria-label="Sort builds">
          <option value="updated">Last updated</option>
          <option value="name">Name</option>
          <option value="level">Level</option>
        </select>
      </div>

      {#if builds.length === 0}
        <div class="empty">No saved builds yet. Name the build in the Build name box and press Save current build.</div>
      {:else if shown.length === 0}
        <div class="empty">No builds match “{filter}”.</div>
      {:else}
        <ul>
          {#each shown as b (b.id)}
            {@const old = isOlderGame(b, gameVersion)}
            <li class:current={b.id === currentId}>
              <span class="lvl" title="Character level">{b.level ?? "–"}</span>
              <div class="info">
                {#if renaming === b.id}
                  <!-- svelte-ignore a11y_autofocus -->
                  <input class="rename" bind:value={renameText} maxlength="80" autofocus
                    onkeydown={(e) => { if (e.key === "Enter") finishRename(); if (e.key === "Escape") renaming = null; }}
                    onblur={finishRename} />
                {:else}
                  <div class="name-row">
                    <button class="name" onclick={() => openBuild(b.id)} disabled={busy} title="Open this build">{b.name}</button>
                    {#if b.id === currentId}<span class="tag">Current</span>{/if}
                  </div>
                {/if}
                <div class="meta">{describe(b)}</div>
              </div>
              <div class="when">
                <div>{when(b.updated_at)}</div>
                <div class="meta" class:old title={old ? `Made for PoE2 ${formatGameVersion(b.game_version)}; the app is on ${formatGameVersion(gameVersion)}` : "The game version the build was made for (Path of Building's passive tree version)"}>
                  PoE2 {formatGameVersion(b.game_version)} · Exile Atlas {b.planner_version ?? "unknown"}
                </div>
              </div>
              <div class="row-actions">
                {#if deleting === b.id}
                  <span class="muted">Delete “{b.name}”?</span>
                  <button class="small danger" onclick={() => remove(b.id)}>Delete</button>
                  <button class="small" onclick={() => (deleting = null)}>Keep</button>
                {:else}
                  <button class="small" class:on={b.id === currentId} onclick={() => openBuild(b.id)} disabled={busy}>Open</button>
                  <button class="small" onclick={() => startRename(b)}>Rename</button>
                  <button class="small danger" onclick={() => { deleting = b.id; renaming = null; }}>Delete</button>
                {/if}
              </div>
            </li>
          {/each}
        </ul>
      {/if}
    </section>
  </div>
{/if}

<style>
  .library { position: absolute; inset: 0; z-index: 3; overflow: auto; background: var(--bg); padding: 1.3rem 1.1rem 1.5rem; display: flex; flex-direction: column; gap: 0.8rem; }
  .head { display: flex; align-items: flex-start; gap: 1rem; }
  .title { flex: 1; min-width: 0; }
  h2 { margin: 0; font-size: 1.35rem; font-weight: 600; }
  .sub { margin: 0.25rem 0 0; color: var(--muted); font-size: 0.88rem; }
  .head-actions { display: flex; gap: 0.5rem; flex: none; }
  .head-actions button { font-size: 0.9rem; padding: 0.4rem 0.8rem; }
  .box { background: var(--panel); border: 1px solid var(--deep); border-radius: 8px; padding: 0.8rem; display: flex; flex-direction: column; gap: 0.6rem; }
  .bar { display: flex; align-items: center; gap: 0.6rem; padding-bottom: 0.6rem; border-bottom: 1px solid var(--line); }
  .spacer { flex: 1; }
  .muted { color: var(--muted); font-size: 0.85rem; }
  .err { color: var(--bad); white-space: pre-wrap; }
  .ok { color: var(--good); font-size: 0.85rem; }
  .hint { color: var(--accent); font-size: 0.85rem; }
  .empty { color: var(--muted); font-size: 0.9rem; padding: 0.6rem 0.2rem; }
  .filter, .rename, select {
    background: var(--bg); color: var(--text); border: 1px solid var(--line); border-radius: 6px; padding: 0.35rem 0.55rem; font: inherit; font-size: 0.88rem;
  }
  .filter { width: 260px; }
  .rename { width: 18rem; }
  select { background: var(--panel-2); }
  ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 0.5rem; }
  li { display: flex; align-items: center; gap: 1rem; padding: 0.6rem 0.75rem; border: 1px solid var(--line); border-radius: 6px; background: var(--bg); }
  li.current { border-color: var(--accent); background: var(--selected); }
  .lvl {
    flex: none; width: 2.9rem; height: 2.2rem; display: grid; place-items: center; border-radius: 4px; border: 1px solid var(--line);
    background: var(--panel-2); font-weight: 600; font-size: 1rem; font-variant-numeric: tabular-nums;
  }
  .current .lvl { border-color: var(--accent); color: var(--accent); background: transparent; }
  .info { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 0.15rem; }
  .name-row { display: flex; align-items: center; gap: 0.5rem; min-width: 0; }
  .name {
    border: none; background: none; padding: 0; text-align: left; font-weight: 600; font-size: 1.05rem; color: var(--text);
    overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  }
  .name:hover:not(:disabled) { color: var(--accent); }
  .tag { font-size: 0.72rem; font-weight: 600; color: var(--accent); border: 1px solid var(--accent); border-radius: 4px; padding: 0 0.35rem; }
  .meta { color: var(--muted); font-size: 0.82rem; }
  .meta.old { color: var(--accent); }
  .when { flex: none; width: 15rem; font-size: 0.85rem; display: flex; flex-direction: column; gap: 0.15rem; }
  .row-actions { flex: none; display: flex; gap: 0.35rem; align-items: center; }
  .small { padding: 0.2rem 0.55rem; font-size: 0.8rem; }
  .small.on { border-color: var(--accent); color: var(--accent); }
  .danger { border-color: var(--bad); color: var(--bad); }
</style>
