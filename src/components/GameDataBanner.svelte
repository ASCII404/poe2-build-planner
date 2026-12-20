<script lang="ts">
  // Item and support gem pictures, the Atlas tree and keyword explanations
  // come from the player's own Path of Exile 2 install: the downloads can't
  // include the game's files. This asks once, imports on request (read-only)
  // and reloads the app to use the new files. When the game is found, none of
  // this needs a click: the first start imports by itself, and so does the
  // first start after a game patch. Only a game that can't be found asks.
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { open as openDialog } from "@tauri-apps/plugin-dialog";
  import {
    gameDataStatus,
    hasBundledGameData,
    importGameData,
    refreshGameDataStatus,
    type GameDataStatus,
    type GameDataSummary,
  } from "../lib/gameData";

  let { open = $bindable(false) }: { open?: boolean } = $props();

  const DISMISSED = "poe2bp.gameDataPromptDismissed";
  let status = $state<GameDataStatus | null>(gameDataStatus());
  let running = $state(false);
  let step = $state("");
  let fraction = $state(0);
  let error = $state<string | null>(null);
  let done = $state<GameDataSummary | null>(null);
  /** Re-importing after a game patch: the app is in use, so don't reload by itself. */
  let refresh = $state(false);

  onMount(async () => {
    if (!status) return; // not in the app
    if (status.imported && status.stale && status.game_dir) {
      refresh = true;
      open = true;
      run(status.game_dir);
      return;
    }
    if (status.imported || localStorage.getItem(DISMISSED) || (await hasBundledGameData())) return;
    open = true;
    // First start with the game found (portable copies, Linux; the Windows
    // installer already did this): import right away, no question needed.
    if (status.game_dir) run(status.game_dir);
  });

  async function run(dir: string) {
    running = true;
    error = null;
    step = "Starting";
    fraction = 0;
    const unlisten = await listen<{ step: string; fraction: number }>("game-data-progress", (e) => {
      step = e.payload.step;
      fraction = e.payload.fraction;
    });
    try {
      done = await importGameData(dir);
      status = await refreshGameDataStatus();
      if (!refresh) setTimeout(() => location.reload(), 1500);
    } catch (e) {
      error = String(e);
    } finally {
      unlisten();
      running = false;
    }
  }

  async function pick() {
    const picked = await openDialog({
      directory: true,
      title: "Pick your Path of Exile 2 install folder (the one with Bundles2 in it)",
      defaultPath: status?.game_dir ?? undefined,
    });
    if (typeof picked === "string") run(picked);
  }

  function notNow() {
    localStorage.setItem(DISMISSED, "1");
    open = false;
  }

  const when = (t: number | null) => (t ? new Date(t * 1000).toLocaleString() : "");
</script>

{#if open}
  <div class="banner gamedata">
    {#if running && refresh}
      <div>
        Path of Exile 2 was updated: getting its new item pictures, Atlas tree and keyword tooltips (read-only)… {step}
        <span class="muted">({Math.round(fraction * 100)}%)</span>
      </div>
      <progress max="1" value={fraction}></progress>
    {:else if done && refresh}
      <span>
        Updated for the new game patch. It's used from the next start,
        <button class="link" onclick={() => location.reload()}>or reload now</button>.
        <button class="link" onclick={() => (open = false)}>Close</button>
      </span>
    {:else if running}
      <div>
        Getting item pictures, the inventory panel, the Atlas tree and keyword tooltips from your Path of Exile 2 install (read-only, nothing in the game changes):
        {step}… <span class="muted">({Math.round(fraction * 100)}%)</span>
      </div>
      <progress max="1" value={fraction}></progress>
    {:else if done}
      Imported {done.bases + done.uniques} item pictures, {done.gems} gem pictures, {done.inventory ? "the inventory panel, " : ""}the Atlas tree ({done.atlas_nodes} passives)
      and {done.keywords} keyword explanations. Reloading…
    {:else}
      <div>
        {#if status?.imported}
          Game data was imported{status.imported_at ? ` on ${when(status.imported_at)}` : ""}. Import again after a game patch to pick up new items and Atlas changes.
        {:else}
          <b>Item pictures, support gem art, the inventory panel, the Atlas tree and keyword tooltips</b> come from your own Path of Exile 2 install, since
          they're the game's files and can't be shipped with the app.
        {/if}
        The app only reads the game's files (nothing in the game is changed) and keeps the result on this PC. It takes about a minute.
      </div>
      {#if error}<div class="err">{error}</div>{/if}
      <span class="banner-actions">
        {#if status?.game_dir}
          <button class="primary" onclick={() => run(status!.game_dir!)} title={status.game_dir}>Import from {status.game_dir}</button>
          <button onclick={pick}>Other folder…</button>
        {:else}
          <span class="muted">Couldn't find the game automatically.</span>
          <button class="primary" onclick={pick}>Choose the game folder…</button>
        {/if}
        <button class="link" onclick={status?.imported ? () => (open = false) : notNow}>{status?.imported ? "Close" : "Not now"}</button>
      </span>
    {/if}
  </div>
{/if}

<style>
  .banner { margin: 0.6rem 1rem 0; padding: 0.6rem 0.8rem; border-radius: 8px; background: var(--panel); border: 1px solid var(--line); }
  .banner-actions { display: inline-flex; gap: 0.4rem; align-items: center; }
  .gamedata { display: flex; flex-direction: column; gap: 0.4rem; border-color: var(--accent); }
  .gamedata progress { width: 100%; }
  .gamedata .err { color: var(--bad); white-space: pre-wrap; }
  .gamedata .banner-actions { margin-left: 0; flex-wrap: wrap; }
  .muted { opacity: 0.7; }
</style>
