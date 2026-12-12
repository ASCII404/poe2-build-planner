<script lang="ts">
  import { onMount } from "svelte";
  import {
    engineStatus,
    exportPobCode,
    loadPobCode,
    onEngineStatus,
    restartEngine,
    type CalcResult,
    type EngineStatus,
  } from "./lib/engine";
  import { describeBuild, keyStats, sidebarGroups } from "./lib/stats";

  let status = $state<EngineStatus>({ state: "starting" });
  let code = $state("");
  let busy = $state(false);
  let error = $state<string | null>(null);
  let result = $state<CalcResult | null>(null);
  let copied = $state(false);

  const ready = $derived(status.state === "ready");
  const headline = $derived(result ? keyStats(result.stats) : []);
  const groups = $derived(result ? sidebarGroups(result.sidebar) : []);

  onMount(() => {
    let unlisten: (() => void) | undefined;
    onEngineStatus((s) => (status = s)).then((u) => (unlisten = u));
    engineStatus().then((s) => (status = s));
    return () => unlisten?.();
  });

  async function calculate() {
    busy = true;
    error = null;
    try {
      result = await loadPobCode(code);
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }

  async function copyExport() {
    try {
      const out = await exportPobCode();
      await navigator.clipboard.writeText(out);
      copied = true;
      setTimeout(() => (copied = false), 1500);
    } catch (e) {
      error = String(e);
    }
  }
</script>

<div class="shell">
  <header>
    <h1>PoE2 Build Planner</h1>
    <div class="engine" data-state={status.state}>
      {#if status.state === "starting"}
        <span class="dot"></span> Starting the Path of Building engine…
      {:else if status.state === "ready"}
        <span class="dot"></span> Engine ready · PoB2 {status.pob_version}
      {:else}
        <span class="dot"></span> Engine failed
        <button class="link" onclick={() => restartEngine()}>Retry</button>
      {/if}
    </div>
  </header>

  <main>
    {#if status.state === "failed"}
      <pre class="error">{status.error}</pre>
    {/if}

    <section class="import">
      <label for="code">Path of Building code</label>
      <textarea
        id="code"
        bind:value={code}
        placeholder="Paste a build code from Path of Building 2 (Import/Export Build › Generate › Copy)"
        spellcheck="false"
        rows="4"
      ></textarea>
      <div class="actions">
        <button class="primary" onclick={calculate} disabled={!ready || busy || !code.trim()}>
          {busy ? "Calculating…" : "Calculate"}
        </button>
        {#if result}
          <button onclick={copyExport}>{copied ? "Copied" : "Copy PoB code"}</button>
        {/if}
      </div>
      {#if error}
        <p class="error">{error}</p>
      {/if}
    </section>

    {#if result}
      <section class="result">
        <h2>{describeBuild(result.build)}</h2>
        <div class="tiles">
          {#each headline as s (s.key)}
            <div class="tile" data-tone={s.tone}>
              <div class="value">{s.value}</div>
              <div class="label">{s.label}</div>
            </div>
          {/each}
        </div>

        <h3>All stats (as Path of Building shows them)</h3>
        <div class="sidebar">
          {#each groups as group, i (i)}
            <dl>
              {#each group as line, j (j)}
                <dt>{line.label}</dt>
                <dd>{line.value ?? ""}</dd>
              {/each}
            </dl>
          {/each}
        </div>
      </section>
    {/if}
  </main>

  <footer>
    This product isn't affiliated with or endorsed by Grinding Gear Games in any way.
    Calculations by Path of Building Community (PoE2), MIT licence.
  </footer>
</div>
