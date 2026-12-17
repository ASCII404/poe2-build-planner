<script lang="ts">
  // Loot filter: a whole filter like the ones on the game's website, with a
  // strictness and a look (or hide) for each kind of item, plus rules for the
  // build's own gear on top. It can also add just the build's rules to a
  // filter the player already has. Saved into the game's filter folder only
  // when they click Save.
  import {
    editor,
    filterFolder,
    openFilterFolder,
    readFilter,
    saveFilter,
    type FilterFolder,
    type WrittenFilter,
  } from "../lib/engine";
  import {
    buildBlocks,
    blockText,
    composeFilter,
    cssColour,
    defaultOptions,
    kindLabel,
    type FilterGear,
    type FilterOptions,
    type FilterStyle,
    type RuleKind,
  } from "../lib/itemFilter";
  import {
    CATEGORIES,
    STRICTNESS,
    STRICTNESS_HINT,
    categoryState,
    composeLootFilter,
    defaultLootOptions,
    styleOf,
    type Category,
    type LootFilterOptions,
    type Visibility,
  } from "../lib/lootFilter";
  import FilterStyleEditor from "./FilterStyleEditor.svelte";

  interface Props {
    /** Changes whenever the build does, so its gear is read again. */
    stamp: unknown;
    active: boolean;
    buildName: string;
  }
  let { stamp, active, buildName }: Props = $props();

  function stored<T extends object>(key: string, fallback: () => T): T {
    const d = fallback();
    try {
      const saved = JSON.parse(localStorage.getItem(key) ?? "null");
      if (saved && typeof saved === "object") return { ...d, ...saved };
    } catch {
      /* the defaults */
    }
    return d;
  }
  const OPTIONS_KEY = "poe2bp.itemFilter.options";
  const LOOT_KEY = "poe2bp.itemFilter.loot";
  const MODE_KEY = "poe2bp.itemFilter.mode";
  let options = $state<FilterOptions>(stored(OPTIONS_KEY, defaultOptions));
  options.styles = { ...defaultOptions().styles, ...options.styles };
  let loot = $state<LootFilterOptions>(stored(LOOT_KEY, defaultLootOptions));
  let mode = $state<"full" | "add">(localStorage.getItem(MODE_KEY) === "add" ? "add" : "full");
  $effect(() => localStorage.setItem(OPTIONS_KEY, JSON.stringify($state.snapshot(options))));
  $effect(() => localStorage.setItem(LOOT_KEY, JSON.stringify($state.snapshot(loot))));
  $effect(() => localStorage.setItem(MODE_KEY, mode));

  let gear = $state.raw<FilterGear[]>([]);
  let folder = $state.raw<FilterFolder | null>(null);
  let baseName = $state(localStorage.getItem("poe2bp.itemFilter.base") ?? "");
  let baseText = $state<string | null>(null);
  let fileName = $state("");
  let error = $state("");
  let saving = $state(false);
  let written = $state.raw<WrittenFilter | null>(null);
  let showText = $state(false);
  let styling = $state<string | null>(null);

  // The build's gear, read again when the build changes and the tab is open.
  $effect(() => {
    void stamp;
    if (!active) return;
    let stale = false;
    editor
      .filterInfo()
      .then((r) => { if (!stale) gear = r.items; })
      .catch((e) => { if (!stale) error = String(e); });
    return () => { stale = true; };
  });

  async function refreshFolder() {
    try {
      folder = await filterFolder();
      if (baseName && !folder.files.some((f) => f.name === baseName)) baseName = "";
    } catch (e) {
      error = String(e);
    }
  }
  $effect(() => {
    if (active && !folder) refreshFolder();
  });

  $effect(() => {
    const name = mode === "add" ? baseName : "";
    localStorage.setItem("poe2bp.itemFilter.base", baseName);
    baseText = null;
    if (!name) return;
    let stale = false;
    readFilter(name)
      .then((t) => { if (!stale) baseText = t; })
      .catch((e) => { if (!stale) error = String(e); });
    return () => { stale = true; };
  });

  $effect(() => {
    if (!fileName) fileName = `${buildName.trim() || "My build"} - Build Planner`;
  });

  const baseFile = $derived(folder?.files.find((f) => f.name === baseName));
  const theirs = $derived(folder?.files.filter((f) => !f.ours) ?? []);
  const ours = $derived(folder?.files.filter((f) => f.ours) ?? []);
  const blocks = $derived(buildBlocks(gear, { ...options, buildName }));
  const preview = $derived(
    mode === "full"
      ? composeLootFilter(loot, blocks, buildName)
      : composeFilter(blocks, { ...options, buildName }, baseFile && baseText !== null ? { label: baseFile.label, text: baseText } : undefined),
  );
  const previewHead = $derived(preview.split("\n").slice(0, 400).join("\n"));
  const ready = $derived(
    !!fileName.trim() && (mode === "full" || (blocks.length > 0 && (!baseName || baseText !== null))),
  );
  const groups = $derived([...new Set(CATEGORIES.map((c) => c.group))]);

  function toggleSlot(slot: string, on: boolean) {
    options.skipSlots = on ? options.skipSlots.filter((s) => s !== slot) : [...options.skipSlots, slot];
  }
  function toggleRarity(r: "Normal" | "Magic" | "Rare", on: boolean) {
    const all = ["Normal", "Magic", "Rare"] as const;
    options.similarRarities = all.filter((x) => (x === r ? on : options.similarRarities.includes(x)));
  }
  function setVisibility(c: Category, v: Visibility) {
    loot.settings[c.id] = { ...(loot.settings[c.id] ?? {}), visibility: v };
  }
  function setCategoryStyle(c: Category, s: FilterStyle) {
    loot.settings[c.id] = { visibility: loot.settings[c.id]?.visibility ?? "auto", style: s };
  }
  function resetCategory(c: Category) {
    delete loot.settings[c.id];
    loot.settings = { ...loot.settings };
  }

  async function save() {
    saving = true;
    error = "";
    written = null;
    try {
      written = await saveFilter(fileName.trim(), preview);
      fileName = written.name.replace(/\.filter$/i, "");
      await refreshFolder();
    } catch (e) {
      error = String(e);
    } finally {
      saving = false;
    }
  }

  const SECTIONS: { kind: RuleKind; title: string; hint: string }[] = [
    { kind: "unique", title: "Your uniques", hint: "The bases of the uniques you wear. The game can't tell uniques apart by name, so every unique on that base shows." },
    { kind: "exact", title: "Your gear's bases", hint: "Normal, magic and rare items on exactly the bases you wear, to craft or upgrade." },
    { kind: "similar", title: "Other bases of the same kind", hint: "The highest-level bases of each kind you wear (for example evasion helmets or quarterstaves)." },
  ];
  const sectionOn = (k: RuleKind) => (k === "unique" ? options.uniques : k === "exact" ? options.exact : options.similar);
  function setSection(k: RuleKind, on: boolean) {
    if (k === "unique") options.uniques = on;
    else if (k === "exact") options.exact = on;
    else options.similar = on;
  }
  const exampleOf = (k: RuleKind) =>
    k === "unique"
      ? (gear.find((g) => g.rarity === "UNIQUE")?.base ?? "Unique base")
      : k === "exact"
        ? (gear.find((g) => g.rarity !== "UNIQUE")?.base ?? "Your base")
        : (gear.flatMap((g) => (g.rarity !== "UNIQUE" ? (g.similar ?? []).filter((s) => s.name !== g.base) : []))[0]?.name ?? "Similar base");
  const labelStyle = (s: FilterStyle) =>
    `color: ${cssColour(s.text)}; border-color: ${cssColour(s.border)}; background: ${cssColour(s.background, 0.94)}; font-size: ${Math.max(11, s.size * 0.4)}px`;
  const fmtSize = (n: number) => (n > 1024 * 1024 ? `${(n / 1024 / 1024).toFixed(1)} MB` : `${Math.max(1, Math.round(n / 1024))} KB`);
  const STATE_TEXT = { shown: "Shown", hidden: "Hidden", partly: "Partly hidden" };
</script>

<div class="filter">
  <div class="mode" role="group" aria-label="What to make">
    <button class:active={mode === "full"} onclick={() => (mode = "full")}>Loot filter</button>
    <button class:active={mode === "add"} onclick={() => (mode = "add")}>Add build rules to a filter you have</button>
  </div>
  <p class="hint">
    {#if mode === "full"}
      A complete loot filter, like the ones you follow on the game's website: pick how strict it is, then show, hide or restyle each
      kind of item. Your build's gear can get its own rules on top. The file is only written when you click Save.
    {:else}
      Keep the filter you use (for example one from FilterBlade or one you follow on the website) and put rules for your build's gear
      on top of it. Everything else stays as that filter has it.
    {/if}
  </p>
  {#if error}<p class="err">{error}</p>{/if}

  <div class="cols">
    <div class="col">
      {#if mode === "full"}
        <section>
          <h3>Strictness</h3>
          <div class="strict" role="group" aria-label="Strictness">
            {#each STRICTNESS as s, i (s)}
              <button class:active={loot.strictness === i} onclick={() => (loot.strictness = i)}>{s}</button>
            {/each}
          </div>
          <p class="muted small">{STRICTNESS_HINT[loot.strictness]}</p>
        </section>

        {#each groups as g (g)}
          <section>
            <h3>{g}</h3>
            {#each CATEGORIES.filter((c) => c.group === g) as c (c.id)}
              {@const st = styleOf(c, loot)}
              {@const state = categoryState(c, loot)}
              <div class="cat" class:off={state === "hidden"}>
                <div class="cat-row">
                  <div class="label-preview" style={labelStyle(st)}>{c.example}</div>
                  <div class="cat-text">
                    <strong>{c.title}</strong>
                    <span class="state {state}">{STATE_TEXT[state]}</span>
                  </div>
                  <select value={loot.settings[c.id]?.visibility ?? "auto"} onchange={(e) => setVisibility(c, e.currentTarget.value as Visibility)}>
                    <option value="auto">By strictness</option>
                    <option value="show">Always show</option>
                    <option value="hide">Always hide</option>
                  </select>
                  <button class="small" class:active={styling === c.id} onclick={() => (styling = styling === c.id ? null : c.id)}>Look</button>
                </div>
                {#if styling === c.id}
                  <div class="cat-style">
                    <FilterStyleEditor bind:style={() => styleOf(c, loot), (s) => setCategoryStyle(c, s)} />
                    {#if c.rules.some((r) => r.hideAt !== undefined)}
                      <p class="muted small">
                        Hidden from: {c.rules.map((r) => `${r.note ?? "all"}: ${r.hideAt === undefined ? "never" : STRICTNESS[r.hideAt]}`).join(" · ")}
                      </p>
                    {/if}
                    {#if loot.settings[c.id]}<button class="small" onclick={() => resetCategory(c)}>Back to the default</button>{/if}
                  </div>
                {/if}
              </div>
            {/each}
          </section>
        {/each}
      {:else}
        <section>
          <h3>Your filter</h3>
          {#if folder?.error}
            <p class="err">{folder.error}</p>
          {:else if folder}
            <select class="base-filter" bind:value={baseName}>
              <option value="">None: only the build's rules (other items look as the game shows them)</option>
              {#if theirs.some((f) => !f.online)}
                <optgroup label="Filters in the game's folder">
                  {#each theirs.filter((f) => !f.online) as f (f.name)}<option value={f.name}>{f.label} ({fmtSize(f.size)})</option>{/each}
                </optgroup>
              {/if}
              {#if theirs.some((f) => f.online)}
                <optgroup label="Followed on pathofexile.com">
                  {#each theirs.filter((f) => f.online) as f (f.name)}<option value={f.name}>{f.label} ({fmtSize(f.size)})</option>{/each}
                </optgroup>
              {/if}
              {#if ours.length}
                <optgroup label="Made by this app (the build's rules are replaced)">
                  {#each ours as f (f.name)}<option value={f.name}>{f.label}</option>{/each}
                </optgroup>
              {/if}
            </select>
            <div class="row">
              <button class="small" onclick={refreshFolder}>Look again</button>
              <button class="small" onclick={() => openFilterFolder().catch((e) => (error = String(e)))}>Open filter folder</button>
            </div>
            {#if !folder.files.length}
              <p class="muted">No filters found in {folder.folder}. Put one there or follow one on the game's website, then click Look again.</p>
            {/if}
          {:else}
            <p class="muted">Looking for the game's filter folder…</p>
          {/if}
        </section>
      {/if}

      <section>
        <h3>Your build</h3>
        {#if !gear.length}
          <p class="muted small">Equip items in the Items tab to add rules for your build's gear.</p>
        {:else}
          <div class="gear">
            {#each gear as g (g.slot)}
              <label class="gear-row">
                <input type="checkbox" checked={!options.skipSlots.includes(g.slot)} onchange={(e) => toggleSlot(g.slot, e.currentTarget.checked)} />
                <span class="slot">{g.slot}</span>
                <span class="name {g.rarity?.toLowerCase()}">{g.rarity === "UNIQUE" ? g.name : g.base}</span>
                {#if g.kind && g.rarity !== "UNIQUE"}<span class="muted kind">{kindLabel(g.kind)}</span>{/if}
              </label>
            {/each}
          </div>
        {/if}
        {#each SECTIONS as s (s.kind)}
          <div class="cat">
            <div class="cat-row">
              <div class="label-preview" style={labelStyle(options.styles[s.kind])}>{exampleOf(s.kind)}</div>
              <label class="cat-text check">
                <input type="checkbox" checked={sectionOn(s.kind)} onchange={(e) => setSection(s.kind, e.currentTarget.checked)} />
                <strong>{s.title}</strong>
              </label>
              <span></span>
              <button class="small" class:active={styling === `build-${s.kind}`} onclick={() => (styling = styling === `build-${s.kind}` ? null : `build-${s.kind}`)}>Look</button>
            </div>
            {#if styling === `build-${s.kind}`}
              <div class="cat-style">
                <p class="muted small">{s.hint}</p>
                {#if s.kind === "similar"}
                  <div class="opts">
                    <label>Best <input type="number" min="0" max="20" bind:value={options.similarTop} /> bases of each kind (0 = all)</label>
                    <label>Item level at least <input type="number" min="0" max="100" bind:value={options.minItemLevel} /></label>
                    <span>
                      {#each ["Normal", "Magic", "Rare"] as const as r (r)}
                        <label class="inline"><input type="checkbox" checked={options.similarRarities.includes(r)} onchange={(e) => toggleRarity(r, e.currentTarget.checked)} /> {r}</label>
                      {/each}
                    </span>
                  </div>
                {/if}
                <FilterStyleEditor bind:style={options.styles[s.kind]} />
              </div>
            {/if}
          </div>
        {/each}
      </section>
    </div>

    <div class="col">
      <section>
        <h3>Save into the game</h3>
        <div class="row">
          <input class="file-name" bind:value={fileName} maxlength="80" spellcheck="false" />
          <span class="muted">.filter</span>
          <button class="primary" onclick={save} disabled={!ready || saving}>{saving ? "Saving…" : "Save"}</button>
        </div>
        <p class="muted small">
          {#if mode === "full"}
            {STRICTNESS[loot.strictness]} loot filter{blocks.length ? ` with ${blocks.length} rule${blocks.length === 1 ? "" : "s"} for your build` : ""}.
          {:else}
            {blocks.length} build rule{blocks.length === 1 ? "" : "s"}{baseFile ? ` on top of "${baseFile.label}"` : ""}.
          {/if}
          A file this app didn't make is never replaced.
        </p>
        {#if written}
          <p class="ok">
            {written.replaced ? "Updated" : "Saved"} {written.path}. In the game: Options, Game, Item Filter, click the reload arrow and pick
            "{written.name.replace(/\.filter$/i, "")}". After saving again, press reload in the game to pick up the change.
          </p>
        {/if}
        <div class="row">
          <button class="small" onclick={() => openFilterFolder().catch((e) => (error = String(e)))}>Open filter folder</button>
          <button class="small" onclick={() => (showText = !showText)}>{showText ? "Hide file text" : "Show file text"}</button>
        </div>
      </section>

      <section class="grow">
        {#if showText}
          <pre>{previewHead}{preview.length > previewHead.length ? "\n…" : ""}</pre>
        {:else}
          <h3>How it looks on the ground</h3>
          <div class="ground">
            {#each blocks as b, i (i)}
              <div class="label-preview" style={labelStyle(b.style)}>{b.kind === "unique" ? exampleOf("unique") : b.comment}</div>
            {/each}
            {#if mode === "full"}
              {#each CATEGORIES.filter((c) => categoryState(c, loot) !== "hidden") as c (c.id)}
                <div class="label-preview" style={labelStyle(styleOf(c, loot))}>{c.example}</div>
              {/each}
            {/if}
          </div>
          {#if mode === "full"}
            {@const hidden = CATEGORIES.filter((c) => categoryState(c, loot) === "hidden")}
            {#if hidden.length}<p class="muted small">Hidden: {hidden.map((c) => c.title).join(", ")}.</p>{/if}
          {/if}
          <details>
            <summary class="muted small">The build's rules as text</summary>
            <pre>{blocks.map(blockText).join("\n\n") || "No build rules."}</pre>
          </details>
        {/if}
      </section>
    </div>
  </div>
</div>

<style>
  .filter { padding: 1rem; overflow: auto; height: 100%; box-sizing: border-box; }
  .hint { color: var(--muted); font-size: 0.85rem; margin: 0.6rem 0 1rem; max-width: 70rem; }
  .mode, .strict { display: flex; gap: 0.4rem; flex-wrap: wrap; }
  .mode button.active, .strict button.active, button.small.active { border-color: var(--accent); color: var(--accent); }
  .cols { display: grid; grid-template-columns: minmax(0, 1.15fr) minmax(0, 1fr); gap: 1rem; align-items: start; }
  @media (max-width: 1000px) { .cols { grid-template-columns: 1fr; } }
  .col { display: flex; flex-direction: column; gap: 1rem; min-width: 0; }
  section { background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 0.8rem 0.9rem; }
  h3 { margin: 0 0 0.6rem; font-size: 0.95rem; color: var(--accent); }
  .row { display: flex; gap: 0.5rem; align-items: center; margin-top: 0.5rem; flex-wrap: wrap; }
  .muted { color: var(--muted); }
  .small { font-size: 0.8rem; margin: 0.3rem 0; }
  .err { color: var(--bad); white-space: pre-wrap; }
  .ok { color: var(--good); font-size: 0.85rem; }
  label { text-transform: none; letter-spacing: normal; font-size: inherit; color: inherit; margin: 0; font-weight: normal; }
  select, input[type="number"], .file-name {
    background: var(--bg); color: var(--text); border: 1px solid var(--line); border-radius: 6px; padding: 0.3rem 0.4rem; font: inherit; font-size: 0.85rem;
  }
  select.base-filter { width: 100%; }
  input[type="number"] { width: 3.8rem; }
  .file-name { flex: 1; min-width: 12rem; }
  button.small { padding: 0.15rem 0.6rem; font-size: 0.8rem; }
  .cat { border-top: 1px solid var(--line); padding: 0.45rem 0; }
  h3 + .cat { border-top: none; padding-top: 0; }
  .cat.off .label-preview { opacity: 0.35; }
  .cat-row { display: grid; grid-template-columns: 13rem minmax(0, 1fr) auto auto; gap: 0.6rem; align-items: center; }
  .cat-text { display: flex; flex-direction: column; min-width: 0; font-size: 0.88rem; }
  .cat-text.check { flex-direction: row; gap: 0.5rem; align-items: center; }
  .state { font-size: 0.75rem; color: var(--good); }
  .state.hidden { color: var(--bad); }
  .state.partly { color: var(--accent); }
  .cat-style { margin: 0.5rem 0 0.2rem; padding: 0.5rem; background: var(--bg); border-radius: 6px; }
  .gear { display: grid; gap: 0.2rem; margin-bottom: 0.6rem; }
  .gear-row { display: flex; gap: 0.5rem; align-items: baseline; font-size: 0.88rem; }
  .gear-row .slot { width: 7.5rem; flex: none; color: var(--muted); font-size: 0.75rem; text-transform: uppercase; letter-spacing: 0.04em; }
  .gear-row .kind { font-size: 0.78rem; }
  .name.unique { color: #c07a3c; }
  .name.rare { color: #d9c55a; }
  .name.magic { color: #8888ff; }
  .opts { display: flex; flex-wrap: wrap; gap: 0.4rem 1rem; font-size: 0.85rem; margin-bottom: 0.5rem; }
  .inline { margin-right: 0.5rem; }
  .label-preview {
    border: 2px solid; padding: 0.1rem 0.5rem; font-family: "Fontin SmallCaps", Georgia, serif; font-weight: 600; white-space: nowrap;
    overflow: hidden; text-overflow: ellipsis; max-width: 100%; box-sizing: border-box; text-align: center;
  }
  .ground { display: flex; flex-wrap: wrap; gap: 0.5rem; align-items: center; padding: 0.8rem; background: #0b0a08; border-radius: 6px; }
  details { margin-top: 0.6rem; }
  pre { background: var(--bg); border: 1px solid var(--line); border-radius: 6px; padding: 0.6rem; font-size: 0.72rem; max-height: 65vh; overflow: auto; white-space: pre-wrap; margin: 0; }
</style>
