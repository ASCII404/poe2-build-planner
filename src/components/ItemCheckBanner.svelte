<script lang="ts">
  // Item check settings: the hotkey (or off), and a way to try it.
  import { onMount } from "svelte";
  import { hotkeyFromEvent, itemCheckSettings, runItemCheck, setItemCheckHotkey, type ItemCheckSettings } from "../lib/itemCheck";

  let { open = $bindable(false), hotkey = $bindable<string | null>(null) }: { open?: boolean; hotkey?: string | null } = $props();

  let settings = $state.raw<ItemCheckSettings | null>(null);
  let recording = $state(false);
  let error = $state<string | null>(null);
  const inApp = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

  async function load() {
    try {
      settings = await itemCheckSettings();
      hotkey = settings.hotkey;
      error = settings.error ?? null;
    } catch (e) {
      error = String(e);
    }
  }
  onMount(() => {
    if (inApp) load();
  });

  async function set(value: string | null) {
    error = null;
    try {
      settings = await setItemCheckHotkey(value);
      hotkey = settings.hotkey;
    } catch (e) {
      error = String(e);
    }
  }

  function onKey(e: KeyboardEvent) {
    if (!recording) return;
    e.preventDefault();
    if (e.key === "Escape") {
      recording = false;
      return;
    }
    const k = hotkeyFromEvent(e);
    if (k) {
      recording = false;
      set(k);
    }
  }
</script>

<svelte:window onkeydown={onKey} />

{#if open}
  <div class="banner">
    <div>
      <b>Item check.</b> In the game, hover an item and press Ctrl+C (the game's own copy), then press
      {#if settings?.hotkey}<kbd>{settings.hotkey}</kbd>{:else}the hotkey{/if}. A small window opens next to the mouse saying whether the
      item is an upgrade for the build open here, in every slot it fits. Press the hotkey again or Esc to close it.
      The app reads the clipboard only when you press the hotkey, and never presses keys in the game.
    </div>
    {#if error}<div class="err">{error}</div>{/if}
    <span class="actions">
      <span>Hotkey: <b>{recording ? "press the keys…" : (settings?.hotkey ?? "off")}</b></span>
      <button onclick={() => (recording = !recording)}>{recording ? "Cancel" : "Change"}</button>
      {#if settings?.hotkey}
        <button onclick={() => set(null)}>Turn off</button>
      {:else}
        <button onclick={() => set(settings?.default_hotkey ?? "Ctrl+Shift+D")}>Turn on ({settings?.default_hotkey ?? "Ctrl+Shift+D"})</button>
      {/if}
      <button class="primary" onclick={() => runItemCheck().catch((e) => (error = String(e)))}>Check what's copied now</button>
      <button class="link" onclick={() => (open = false)}>Close</button>
    </span>
  </div>
{/if}

<style>
  .banner { margin: 0.6rem 1rem 0; padding: 0.6rem 0.8rem; border-radius: 8px; background: var(--panel); border: 1px solid var(--accent); display: flex; flex-direction: column; gap: 0.5rem; }
  .err { color: var(--bad); white-space: pre-wrap; }
  .actions { display: inline-flex; gap: 0.5rem; align-items: center; flex-wrap: wrap; }
  kbd { background: var(--panel-2); border: 1px solid var(--line); border-radius: 4px; padding: 0 0.35rem; font-size: 0.85em; }
</style>
