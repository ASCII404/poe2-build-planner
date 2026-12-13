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
  } = $props();

  let builds = $state.raw<SavedBuildInfo[]>([]);
  let error = $state<string | null>(null);
  let note = $state<string | null>(null);
  let filter = $state("");
  let renaming = $state<string | null>(null);
  let renameText = $state("");
  let deleting = $state<string | null>(null);

  const current = $derived(builds.find((b) => b.id === currentId) ?? null);
  const shown = $derived.by(() => {
    const q = filter.trim().toLowerCase();
    if (!q) return builds;
    return builds.filter((b) => `${b.name} ${b.class ?? ""} ${b.ascendancy ?? ""} ${b.main_skill ?? ""}`.toLowerCase().includes(q));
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

  const when = (ms: number) => (ms ? new Date(ms).toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" }) : "");
  const nameToSave = $derived(buildName.trim() || "Unnamed build");
</script>

{#if open}
  <div class="banner library">
    <div class="head">
      <b>Your builds</b>
      <span class="muted">Saved on this PC. Game version {formatGameVersion(gameVersion)}.</span>
      <span class="spacer"></span>
      {#if current}
        <button class="primary" onclick={() => save(false)} disabled={!canSave || busy} title={`Save the build over “${current.name}”, named “${nameToSave}”`}>Save changes</button>
        <button onclick={() => save(true)} disabled={!canSave || busy} title="Keep “{current.name}” as it is and save this as another build">Save as new</button>
      {:else}
        <button class="primary" onclick={() => save(true)} disabled={!canSave || busy} title="Save the current build in Your builds, under the Build name">Save “{nameToSave}”</button>
      {/if}
      <button class="link" onclick={() => (open = false)}>Close</button>
    </div>

    {#if error}<div class="err">{error}</div>{/if}
    {#if note}<div class="ok">{note}</div>{/if}
    {#if olderCount}
      <div class="hint">
        {olderCount === 1 ? "1 build was" : `${olderCount} builds were`} made for an older game version. Passives, skills and items may
        have changed since; open it and check the tree before playing it.
      </div>
    {/if}

    {#if builds.length === 0}
      <div class="muted">No saved builds yet. Name the build in the Build name box and press Save.</div>
    {:else}
      {#if builds.length > 6}
        <input class="filter" placeholder="Search your builds" bind:value={filter} spellcheck="false" />
      {/if}
      <ul>
        {#each shown as b (b.id)}
          <li class:current={b.id === currentId}>
            <div class="info">
              {#if renaming === b.id}
                <!-- svelte-ignore a11y_autofocus -->
                <input class="rename" bind:value={renameText} maxlength="80" autofocus
                  onkeydown={(e) => { if (e.key === "Enter") finishRename(); if (e.key === "Escape") renaming = null; }}
                  onblur={finishRename} />
              {:else}
                <button class="name link" onclick={() => openBuild(b.id)} disabled={busy} title="Open this build">{b.name}</button>
                {#if b.id === currentId}<span class="tag">open</span>{/if}
              {/if}
              <div class="meta">
                {describeSaved(b)}
              </div>
              <div class="meta versions">
                <span class:old={isOlderGame(b, gameVersion)} title={isOlderGame(b, gameVersion) ? `Made for PoE2 ${formatGameVersion(b.game_version)}; the app is on ${formatGameVersion(gameVersion)}` : "The game version the build was made for (Path of Building's passive tree version)"}>
                  PoE2 {formatGameVersion(b.game_version)}{isOlderGame(b, gameVersion) ? " · older game version" : ""}
                </span>
                · Planner {b.planner_version ?? "unknown"} · Saved {when(b.updated_at)}
              </div>
            </div>
            <div class="row-actions">
              {#if deleting === b.id}
                <span class="muted">Delete “{b.name}”?</span>
                <button class="danger" onclick={() => remove(b.id)}>Delete</button>
                <button onclick={() => (deleting = null)}>Keep</button>
              {:else}
                <button onclick={() => openBuild(b.id)} disabled={busy}>Open</button>
                <button onclick={() => startRename(b)}>Rename</button>
                <button onclick={() => { deleting = b.id; renaming = null; }}>Delete</button>
              {/if}
            </div>
          </li>
        {/each}
      </ul>
    {/if}
  </div>
{/if}

<style>
  .banner { margin: 0.6rem 1rem 0; padding: 0.6rem 0.8rem; border-radius: 8px; background: var(--panel); border: 1px solid var(--accent); }
  .library { display: flex; flex-direction: column; gap: 0.45rem; }
  .head { display: flex; align-items: center; gap: 0.5rem; flex-wrap: wrap; }
  .spacer { flex: 1; }
  .muted { color: var(--muted); font-size: 0.85rem; }
  .err { color: var(--bad); white-space: pre-wrap; }
  .ok { color: var(--good); font-size: 0.85rem; }
  .hint { color: var(--accent); font-size: 0.85rem; }
  .filter, .rename {
    background: var(--bg); color: var(--text); border: 1px solid var(--line); border-radius: 6px; padding: 0.3rem 0.5rem; font: inherit;
  }
  .filter { width: 260px; }
  .rename { width: 18rem; }
  ul { list-style: none; margin: 0; padding: 0; max-height: 40vh; overflow-y: auto; display: flex; flex-direction: column; gap: 0.3rem; }
  li { display: flex; align-items: center; gap: 0.6rem; padding: 0.4rem 0.5rem; border: 1px solid var(--line); border-radius: 6px; }
  li.current { border-color: var(--accent); }
  .info { flex: 1; min-width: 0; }
  .name { font-weight: 600; color: var(--text); padding: 0; text-align: left; }
  .tag { margin-left: 0.4rem; font-size: 0.72rem; color: var(--accent); border: 1px solid var(--accent); border-radius: 4px; padding: 0 0.3rem; }
  .meta { color: var(--muted); font-size: 0.8rem; }
  .versions .old { color: var(--accent); font-weight: 600; }
  .row-actions { display: flex; gap: 0.3rem; align-items: center; }
  .danger { border-color: var(--bad); color: var(--bad); }
</style>
