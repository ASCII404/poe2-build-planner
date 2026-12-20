<script lang="ts">
  // Checks GitHub for a newer release when the app starts (one request), and
  // installs it when the player presses "Update now": installers and the
  // AppImage update in place, the portable version swaps its files.
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { skipKey, versionLabel, type UpdateInfo } from "../lib/updates";


  let { open = $bindable(false), info = $bindable(null) }: { open?: boolean; info?: UpdateInfo | null } = $props();

  const SKIPPED = "poe2bp.updateSkipped";
  let checking = $state(false);
  let running = $state(false);
  let step = $state("");
  let fraction = $state<number | null>(null);
  let error = $state<string | null>(null);
  const inApp = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

  async function check(): Promise<UpdateInfo | null> {
    checking = true;
    error = null;
    try {
      info = await invoke<UpdateInfo>("check_update");
    } catch (e) {
      error = String(e);
    } finally {
      checking = false;
    }
    return info;
  }

  onMount(async () => {
    if (!inApp) return;
    const found = await check();
    if (found?.available && localStorage.getItem(SKIPPED) !== skipKey(found)) open = true;
  });

  // Opening the panel by hand checks again.
  let wasOpen = false;
  $effect(() => {
    if (open && !wasOpen && inApp && !running && !checking && !info?.available) check();
    wasOpen = open;
  });

  async function update() {
    running = true;
    error = null;
    step = "Starting…";
    fraction = null;
    const unlisten = await listen<{ step: string; fraction: number | null }>("update-progress", (e) => {
      step = e.payload.step;
      fraction = e.payload.fraction;
    });
    try {
      await invoke("install_update"); // the app restarts when this works
    } catch (e) {
      error = String(e);
      running = false;
    } finally {
      unlisten();
    }
  }

  function later() {
    if (info?.latest) localStorage.setItem(SKIPPED, skipKey(info));
    open = false;
  }

  const openPage = () => info && invoke("open_release_page", { url: info.page }).catch((e) => (error = String(e)));
  const how: Record<string, string> = {
    deb: "This copy was installed from the .deb package, so download the new .deb (or switch to the AppImage, which updates itself).",
    dev: "This is a development build: pull the latest code instead.",
  };
</script>

{#if open}
  <div class="banner update">
    {#if running}
      <div>Updating to {info?.latest}: {step} {#if fraction != null}<span class="muted">({Math.round(fraction * 100)}%)</span>{/if}</div>
      <progress max="1" value={fraction ?? undefined}></progress>
    {:else if checking}
      <div>Checking for updates…</div>
    {:else if info?.available}
      <div>
        {#if info.patch}
          <b>A patch for version {info.latest} is available</b> <span class="muted">(build {info.latest_build}; you have {versionLabel(info.current, info.build)}).</span>
        {:else}
          <b>Version {info.latest} is available</b> <span class="muted">(you have {versionLabel(info.current, info.build)}).</span>
        {/if}
        {#if info.can_install}
          {info.kind === "portable" ? "The app replaces its own files in this folder and restarts; your builds and settings stay." : "It downloads, installs and restarts the app; your builds and settings stay."}
        {:else}
          {how[info.kind] ?? "This copy can't update itself, so download it from the release page."}
        {/if}
      </div>
      {#if error}<div class="err">{error}</div>{/if}
      <span class="banner-actions">
        {#if info.can_install}<button class="primary" onclick={update}>Update now</button>{/if}
        <button class={info.can_install ? "" : "primary"} onclick={openPage}>{info.can_install ? "What's new" : "Open the download page"}</button>
        <button class="link" onclick={later}>Later</button>
      </span>
    {:else}
      <div>
        {#if error}<span class="err">{error}</span>
        {:else if info}You have the newest version ({versionLabel(info.current, info.build)}).{/if}
      </div>
      <span class="banner-actions">
        <button onclick={check}>Check again</button>
        <button class="link" onclick={() => (open = false)}>Close</button>
      </span>
    {/if}
  </div>
{/if}

<style>
  .banner { margin: 0.6rem 1rem 0; padding: 0.6rem 0.8rem; border-radius: 8px; background: var(--panel); border: 1px solid var(--line); }
  .update { display: flex; flex-direction: column; gap: 0.4rem; border-color: var(--accent); }
  .update progress { width: 100%; }
  .err { color: var(--bad); white-space: pre-wrap; }
  .banner-actions { display: inline-flex; gap: 0.4rem; align-items: center; flex-wrap: wrap; }
  .muted { opacity: 0.7; }
</style>
