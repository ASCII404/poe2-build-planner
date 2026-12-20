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
  // The rule picked in the list: a category id or "build-<kind>"; its look is edited on the right.
  let styling = $state<string | null>(CATEGORIES[0]?.id ?? null);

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
  const labelStyle = (s: FilterStyle, scale = 0.34) =>
    `color: ${cssColour(s.text)}; border-color: ${cssColour(s.border)}; background: ${cssColour(s.background, 0.94)}; font-size: ${Math.max(11, s.size * scale)}px`;
  const fmtSize = (n: number) => (n > 1024 * 1024 ? `${(n / 1024 / 1024).toFixed(1)} MB` : `${Math.max(1, Math.round(n / 1024))} KB`);
  const STATE_TEXT = { shown: "Shown", hidden: "Hidden", partly: "Partly hidden" };

  const selCategory = $derived(mode === "full" ? CATEGORIES.find((c) => c.id === styling) : undefined);
  const selSection = $derived(SECTIONS.find((x) => styling === `build-${x.kind}`));
  const selStyle = $derived(selCategory ? styleOf(selCategory, loot) : selSection ? options.styles[selSection.kind] : null);
  const selTitle = $derived(selCategory?.title ?? selSection?.title ?? "");
  const selExample = $derived(selCategory ? selCategory.example : selSection ? exampleOf(selSection.kind) : "");
  const pick = (id: string) => (styling = styling === id ? null : id);
</script>

<div class="filter">
  <div class="head">
    <div class="title">
      <h2>Loot filter</h2>
      <p class="sub">Control what appears on the ground and preview how item labels look in the game.</p>
    </div>
    <div class="save">
      <input class="file-name" bind:value={fileName} maxlength="80" spellcheck="false" aria-label="Filter file name" />
      <span class="muted">.filter</span>
      <button onclick={() => openFilterFolder().catch((e) => (error = String(e)))} title="Open the game's filter folder">Open filter folder</button>
      <button class="primary" onclick={save} disabled={!ready || saving} title="Write the filter into the game's filter folder">{saving ? "Saving…" : "Save to game"}</button>
    </div>
  </div>
  {#if error}<p class="err">{error}</p>{/if}
  {#if written}
    <p class="ok">
      {written.replaced ? "Updated" : "Saved"} {written.path}. In the game: Options, Game, Item Filter, click the reload arrow and pick
      "{written.name.replace(/\.filter$/i, "")}". After saving again, press reload in the game to pick up the change.
    </p>
  {/if}

  <section class="bar">
    <span class="bar-label">Mode</span>
    <div class="mode" role="group" aria-label="What to make">
      <button class:active={mode === "full"} onclick={() => (mode = "full")} title="A complete loot filter, like the ones you follow on the game's website">Full filter</button>
      <button class:active={mode === "add"} onclick={() => (mode = "add")} title="Keep the filter you use and put rules for your build's gear on top of it">Add to your filter</button>
    </div>
    <span class="spacer"></span>
    {#if mode === "full"}
      <span class="bar-label">Strictness</span>
      <div class="strict" role="group" aria-label="Strictness">
        {#each STRICTNESS as s, i (s)}
          <button class:active={loot.strictness === i} onclick={() => (loot.strictness = i)} title={`${s}: ${STRICTNESS_HINT[i]}`}>{i}</button>
        {/each}
      </div>
      <span class="strict-name" title={STRICTNESS_HINT[loot.strictness]}>{STRICTNESS[loot.strictness]}</span>
    {/if}
  </section>
  <p class="hint">
    {#if mode === "full"}
      {STRICTNESS_HINT[loot.strictness]} Pick a row to change how that kind of item looks or whether it shows. Your build's gear gets its own
      rules on top. The file is only written when you click Save to game.
    {:else}
      Keep the filter you use (for example one from FilterBlade or one you follow on the website) and put rules for your build's gear
      on top of it. Everything else stays as that filter has it.
    {/if}
  </p>

  <div class="cols">
    <div class="col">
      {#if mode === "full"}
        <section class="card">
          <div class="card-head">
            <h3>Category rules</h3>
            <span class="muted small">{CATEGORIES.length} categories</span>
          </div>
          <div class="table-head"><span>Category</span><span>Label preview</span><span>State</span><span></span></div>
          {#each groups as g (g)}
            <div class="group">{g}</div>
            {#each CATEGORIES.filter((c) => c.group === g) as c (c.id)}
              {@const state = categoryState(c, loot)}
              <div class="cat-row" class:selected={styling === c.id} class:off={state === "hidden"}>
                <span class="cat-name">{c.title}</span>
                <span class="cell"><span class="label-preview" style={labelStyle(styleOf(c, loot))}>{c.example}</span></span>
                <span class="state {state}">{STATE_TEXT[state]}</span>
                <button class="small" class:active={styling === c.id} onclick={() => pick(c.id)}>{styling === c.id ? "Selected" : "Edit"}</button>
              </div>
            {/each}
          {/each}
        </section>
      {:else}
        <section class="card">
          <div class="card-head"><h3>Your filter</h3></div>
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
            </div>
            {#if !folder.files.length}
              <p class="muted small">No filters found in {folder.folder}. Put one there or follow one on the game's website, then click Look again.</p>
            {/if}
          {:else}
            <p class="muted small">Looking for the game's filter folder…</p>
          {/if}
        </section>
      {/if}

      <section class="card">
        <div class="card-head">
          <h3>Build rules</h3>
          <span class="muted small">{blocks.length} rule{blocks.length === 1 ? "" : "s"} on top</span>
        </div>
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
          {@const id = `build-${s.kind}`}
          <div class="cat-row" class:selected={styling === id} class:off={!sectionOn(s.kind)}>
            <label class="cat-name check">
              <input type="checkbox" checked={sectionOn(s.kind)} onchange={(e) => setSection(s.kind, e.currentTarget.checked)} />
              {s.title}
            </label>
            <span class="cell"><span class="label-preview" style={labelStyle(options.styles[s.kind])}>{exampleOf(s.kind)}</span></span>
            <span class="state {sectionOn(s.kind) ? "shown" : "hidden"}">{sectionOn(s.kind) ? "On" : "Off"}</span>
            <button class="small" class:active={styling === id} onclick={() => pick(id)}>{styling === id ? "Selected" : "Edit"}</button>
          </div>
        {/each}
      </section>
    </div>

    <div class="col">
      <section class="card">
        <div class="card-head">
          <h3>Ground preview</h3>
          {#if selTitle}<span class="eyebrow">{selTitle}</span>{/if}
        </div>
        {#if selStyle}
          <div class="stage">
            <span class="label-preview big" style={labelStyle(selStyle, 0.55)}>{selExample}</span>
            <span class="muted small">Label at in-game scale</span>
          </div>
        {/if}
        <div class="ground">
          {#each blocks as b, i (i)}
            <span class="label-preview" style={labelStyle(b.style)}>{b.kind === "unique" ? exampleOf("unique") : b.comment}</span>
          {/each}
          {#if mode === "full"}
            {#each CATEGORIES.filter((c) => categoryState(c, loot) !== "hidden") as c (c.id)}
              <span class="label-preview" style={labelStyle(styleOf(c, loot))}>{c.example}</span>
            {/each}
          {/if}
        </div>
        {#if mode === "full"}
          {@const hidden = CATEGORIES.filter((c) => categoryState(c, loot) === "hidden")}
          {#if hidden.length}<p class="muted small">Hidden: {hidden.map((c) => c.title).join(", ")}.</p>{/if}
        {/if}

        {#if selCategory || selSection}
          <div class="editor">
            <h3>Style editor</h3>
            {#if selCategory}
              {@const c = selCategory}
              <div class="vis">
                <span>Show</span>
                <select value={loot.settings[c.id]?.visibility ?? "auto"} onchange={(e) => setVisibility(c, e.currentTarget.value as Visibility)}>
                  <option value="auto">By strictness</option>
                  <option value="show">Always show</option>
                  <option value="hide">Always hide</option>
                </select>
              </div>
              <FilterStyleEditor bind:style={() => styleOf(c, loot), (st) => setCategoryStyle(c, st)} />
              {#if c.rules.some((r) => r.hideAt !== undefined)}
                <p class="muted small">
                  Hidden from: {c.rules.map((r) => `${r.note ?? "all"}: ${r.hideAt === undefined ? "never" : STRICTNESS[r.hideAt]}`).join(" · ")}
                </p>
              {/if}
              <div class="editor-foot">
                <button onclick={() => resetCategory(c)} disabled={!loot.settings[c.id]}>Reset style</button>
              </div>
            {:else if selSection}
              {@const s = selSection}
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
              <div class="editor-foot">
                <button onclick={() => (options.styles[s.kind] = defaultOptions().styles[s.kind])}>Reset style</button>
              </div>
            {/if}
          </div>
        {:else}
          <p class="muted small">Pick a row on the left to change how it looks.</p>
        {/if}
      </section>

      <section class="card">
        <div class="card-head">
          <h3>File text</h3>
          <span class="spacer"></span>
          <button class="small" onclick={() => (showText = !showText)}>{showText ? "Hide" : "Show"}</button>
        </div>
        <p class="muted small">
          {#if mode === "full"}
            {STRICTNESS[loot.strictness]} loot filter{blocks.length ? ` with ${blocks.length} rule${blocks.length === 1 ? "" : "s"} for your build` : ""}.
          {:else}
            {blocks.length} build rule{blocks.length === 1 ? "" : "s"}{baseFile ? ` on top of "${baseFile.label}"` : ""}.
          {/if}
          A file this app didn't make is never replaced.
        </p>
        {#if showText}<pre>{previewHead}{preview.length > previewHead.length ? "\n…" : ""}</pre>{/if}
      </section>
    </div>
  </div>
</div>

<style>
  .filter { padding: 1.3rem 1rem 1.5rem; overflow: auto; height: 100%; box-sizing: border-box; display: flex; flex-direction: column; gap: 0.8rem; }
  .head { display: flex; align-items: flex-start; gap: 1rem; flex-wrap: wrap; }
  .title { flex: 1; min-width: 16rem; }
  h2 { margin: 0; font-size: 1.35rem; font-weight: 600; }
  .sub { margin: 0.25rem 0 0; color: var(--muted); font-size: 0.88rem; }
  .save { display: flex; align-items: center; gap: 0.45rem; flex-wrap: wrap; }
  .file-name { width: 15rem; }
  .save button { font-size: 0.9rem; padding: 0.4rem 0.8rem; }
  .bar { display: flex; align-items: center; gap: 0.6rem; flex-wrap: wrap; background: var(--panel); border: 1px solid var(--line); border-radius: 6px; padding: 0.6rem 0.75rem; }
  .bar-label, .table-head, .group, .eyebrow { font-size: 0.72rem; font-weight: 700; text-transform: uppercase; letter-spacing: 0.08em; color: var(--muted); }
  .mode, .strict { display: flex; gap: 0.35rem; }
  .mode button { padding: 0.35rem 0.8rem; font-size: 0.9rem; }
  .strict button { padding: 0.15rem 0.5rem; font-size: 0.8rem; min-width: 1.6rem; }
  .mode button.active, .strict button.active, button.small.active { border-color: var(--accent); color: var(--accent); }
  .strict-name { font-weight: 600; color: var(--accent); font-size: 0.88rem; }
  .spacer { flex: 1; }
  .hint { color: var(--muted); font-size: 0.85rem; margin: 0; max-width: 70rem; }
  .cols { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 0.85fr); gap: 0.8rem; align-items: start; }
  @media (max-width: 1050px) { .cols { grid-template-columns: 1fr; } }
  .col { display: flex; flex-direction: column; gap: 0.8rem; min-width: 0; }
  .card { background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 0.8rem 0.85rem; }
  .card-head { display: flex; align-items: baseline; justify-content: space-between; gap: 0.6rem; margin-bottom: 0.5rem; }
  h3 { margin: 0; font-size: 1rem; font-weight: 600; color: var(--accent); text-transform: none; letter-spacing: 0; }
  .eyebrow { color: var(--accent); }
  .row { display: flex; gap: 0.5rem; align-items: center; margin-top: 0.5rem; flex-wrap: wrap; }
  .muted { color: var(--muted); }
  .small { font-size: 0.8rem; margin: 0.3rem 0; }
  .err { color: var(--bad); white-space: pre-wrap; margin: 0; }
  .ok { color: var(--good); font-size: 0.85rem; margin: 0; }
  label { text-transform: none; letter-spacing: normal; font-size: inherit; color: inherit; margin: 0; font-weight: normal; }
  select, input[type="number"], .file-name {
    background: var(--bg); color: var(--text); border: 1px solid var(--line); border-radius: 6px; padding: 0.3rem 0.45rem; font: inherit; font-size: 0.85rem;
  }
  select.base-filter { width: 100%; }
  input[type="number"] { width: 3.8rem; }
  button.small { padding: 0.15rem 0.55rem; font-size: 0.8rem; margin: 0; }
  .table-head, .cat-row { display: grid; grid-template-columns: minmax(8rem, 1.1fr) minmax(0, 1.2fr) 5.5rem 5rem; gap: 0.6rem; align-items: center; }
  .table-head { padding: 0 0.5rem 0.4rem; }
  .table-head span:last-child { text-align: right; }
  .group { padding: 0.6rem 0.5rem 0.25rem; font-size: 0.66rem; opacity: 0.8; }
  .cat-row { min-height: 2.6rem; padding: 0.3rem 0.5rem; border: 1px solid transparent; border-radius: 4px; font-size: 0.9rem; }
  .cat-row:nth-of-type(even) { background: rgba(0, 0, 0, 0.18); }
  .cat-row.selected { border-color: var(--accent); background: var(--selected); }
  .cat-row.selected .cat-name { font-weight: 600; }
  .cat-row.off .label-preview { opacity: 0.4; }
  .cat-row button { justify-self: end; }
  .cat-name { min-width: 0; }
  .cat-name.check { display: flex; gap: 0.45rem; align-items: center; }
  .cell { min-width: 0; display: flex; }
  .state { font-size: 0.8rem; font-weight: 600; color: var(--good); }
  .state.hidden { color: var(--bad); }
  .state.partly { color: var(--accent); }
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
    display: inline-block; border: 2px solid; padding: 0.1rem 0.5rem; font-family: "Fontin SmallCaps", Georgia, serif; font-weight: 600; white-space: nowrap;
    overflow: hidden; text-overflow: ellipsis; max-width: 100%; box-sizing: border-box; text-align: center;
  }
  .stage { display: flex; flex-direction: column; align-items: center; gap: 0.4rem; padding: 1.1rem 0.8rem 0.8rem; background: #120917; border: 1px solid var(--line); border-radius: 6px; }
  .stage .small { margin: 0; }
  .ground { display: flex; flex-wrap: wrap; gap: 0.4rem; align-items: center; padding: 0.6rem; margin-top: 0.5rem; background: #120917; border-radius: 6px; }
  .ground .label-preview { font-size: 11px !important; }
  .editor { margin-top: 0.8rem; padding-top: 0.7rem; border-top: 1px solid var(--line); }
  .editor h3 { margin-bottom: 0.4rem; }
  .vis { display: flex; align-items: center; justify-content: space-between; min-height: 2.25rem; font-size: 0.88rem; }
  .vis span { opacity: 0.85; }
  .editor-foot { display: flex; justify-content: flex-start; gap: 0.5rem; margin-top: 0.6rem; padding-top: 0.6rem; border-top: 1px solid var(--line); }
  pre { background: var(--bg); border: 1px solid var(--line); border-radius: 6px; padding: 0.6rem; font-size: 0.72rem; max-height: 65vh; overflow: auto; white-space: pre-wrap; margin: 0.4rem 0 0; }
</style>
