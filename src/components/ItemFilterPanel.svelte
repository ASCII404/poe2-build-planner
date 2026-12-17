<script lang="ts">
  // Item filter: rules made from the build (its uniques, its gear bases and
  // the best other bases of the same kind) put on top of a filter the player
  // already uses, saved into the game's filter folder when they click Save.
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
    BEAM_COLOURS,
    ICON_SHAPES,
    buildBlocks,
    composeFilter,
    cssColour,
    defaultOptions,
    hexOf,
    kindLabel,
    rgbOf,
    type FilterGear,
    type FilterOptions,
    type RuleKind,
  } from "../lib/itemFilter";

  interface Props {
    /** Changes whenever the build does, so its gear is read again. */
    stamp: unknown;
    active: boolean;
    buildName: string;
  }
  let { stamp, active, buildName }: Props = $props();

  const OPTIONS_KEY = "poe2bp.itemFilter.options";
  function loadOptions(): FilterOptions {
    const d = defaultOptions();
    try {
      const saved = JSON.parse(localStorage.getItem(OPTIONS_KEY) ?? "null");
      if (saved && typeof saved === "object") return { ...d, ...saved, styles: { ...d.styles, ...(saved.styles ?? {}) } };
    } catch {
      /* fall back to the defaults */
    }
    return d;
  }
  let options = $state<FilterOptions>(loadOptions());
  $effect(() => {
    localStorage.setItem(OPTIONS_KEY, JSON.stringify($state.snapshot(options)));
  });

  let gear = $state.raw<FilterGear[]>([]);
  let folder = $state.raw<FilterFolder | null>(null);
  let baseName = $state(localStorage.getItem("poe2bp.itemFilter.base") ?? "");
  let baseText = $state<string | null>(null);
  let fileName = $state("");
  let error = $state("");
  let saving = $state(false);
  let written = $state.raw<WrittenFilter | null>(null);
  let showText = $state(false);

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
    const name = baseName;
    localStorage.setItem("poe2bp.itemFilter.base", name);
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
    composeFilter(blocks, { ...options, buildName }, baseFile && baseText !== null ? { label: baseFile.label, text: baseText } : undefined),
  );
  const previewHead = $derived(preview.split("\n").slice(0, 160).join("\n"));
  const ready = $derived(blocks.length > 0 && (!baseName || baseText !== null) && !!fileName.trim());

  function toggleSlot(slot: string, on: boolean) {
    options.skipSlots = on ? options.skipSlots.filter((s) => s !== slot) : [...options.skipSlots, slot];
  }
  function toggleRarity(r: "Normal" | "Magic" | "Rare", on: boolean) {
    const all = ["Normal", "Magic", "Rare"] as const;
    options.similarRarities = all.filter((x) => (x === r ? on : options.similarRarities.includes(x)));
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
        : (gear.find((g) => g.rarity !== "UNIQUE" && g.similar?.length)?.similar?.[0]?.name ?? "Similar base");
  const fmtSize = (n: number) => (n > 1024 * 1024 ? `${(n / 1024 / 1024).toFixed(1)} MB` : `${Math.max(1, Math.round(n / 1024))} KB`);
</script>

<div class="filter">
  <p class="hint">
    Make an item filter from this build: your uniques, your gear's bases and the best bases of the same kind get their own look and
    sound, on top of the filter you already use. The game uses the first rule an item matches, so the build's rules win and everything
    else stays as your filter has it. The file is only written when you click Save.
  </p>
  {#if error}<p class="err">{error}</p>{/if}

  <div class="cols">
    <div class="col">
      <section>
        <h3>1. Your filter</h3>
        {#if folder?.error}
          <p class="err">{folder.error}</p>
        {:else if folder}
          <select class="base-filter" bind:value={baseName}>
            <option value="">None: only the build's rules (other items look as the game shows them)</option>
            {#if theirs.length}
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
            <p class="muted">
              No filters found in {folder.folder}. Put a filter there (for example one downloaded from FilterBlade) or follow one on the
              game's website, then click Look again.
            </p>
          {/if}
        {:else}
          <p class="muted">Looking for the game's filter folder…</p>
        {/if}
      </section>

      <section>
        <h3>2. Gear to include</h3>
        {#if !gear.length}
          <p class="muted">Equip items in the Items tab first; the filter is made from what the build wears.</p>
        {/if}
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
      </section>

      <section>
        <h3>3. Rules</h3>
        {#each SECTIONS as s (s.kind)}
          {@const st = options.styles[s.kind]}
          <div class="rule">
            <label class="rule-head">
              <input type="checkbox" checked={sectionOn(s.kind)} onchange={(e) => setSection(s.kind, e.currentTarget.checked)} />
              <strong>{s.title}</strong>
            </label>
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
            <div class="style">
              <div class="label-preview" style="color: {cssColour(st.text)}; border-color: {cssColour(st.border)}; background: {cssColour(st.background, 0.94)}; font-size: {Math.max(11, st.size * 0.4)}px">
                {exampleOf(s.kind)}
              </div>
              <label title="Text colour">Text <input type="color" value={hexOf(st.text)} oninput={(e) => (st.text = rgbOf(e.currentTarget.value))} /></label>
              <label title="Border colour">Border <input type="color" value={hexOf(st.border)} oninput={(e) => (st.border = rgbOf(e.currentTarget.value))} /></label>
              <label title="Background colour">Back <input type="color" value={hexOf(st.background)} oninput={(e) => (st.background = rgbOf(e.currentTarget.value))} /></label>
              <label>Size <input type="number" min="1" max="45" bind:value={st.size} /></label>
              <label>Sound
                <select bind:value={st.sound}>
                  <option value={0}>None</option>
                  {#each Array.from({ length: 16 }, (_, i) => i + 1) as n (n)}<option value={n}>{n}</option>{/each}
                </select>
              </label>
              <label>Beam
                <select bind:value={st.beam}>
                  <option value="">None</option>
                  {#each BEAM_COLOURS as c (c)}<option value={c}>{c}</option>{/each}
                </select>
              </label>
              <label>Map icon
                <select bind:value={st.icon}>
                  <option value="">None</option>
                  {#each BEAM_COLOURS as c (c)}<option value={c}>{c}</option>{/each}
                </select>
                {#if st.icon}
                  <select bind:value={st.shape}>
                    {#each ICON_SHAPES as c (c)}<option value={c}>{c === "UpsideDownHouse" ? "House" : c}</option>{/each}
                  </select>
                {/if}
              </label>
            </div>
          </div>
        {/each}
        <button class="small" onclick={() => (options = { ...defaultOptions(), skipSlots: options.skipSlots })}>Reset rules and colours</button>
      </section>
    </div>

    <div class="col">
      <section>
        <h3>4. Save into the game</h3>
        <div class="row">
          <input class="file-name" bind:value={fileName} maxlength="80" spellcheck="false" />
          <span class="muted">.filter</span>
          <button class="primary" onclick={save} disabled={!ready || saving}>{saving ? "Saving…" : "Save"}</button>
        </div>
        <p class="muted small">
          {blocks.length} build rule{blocks.length === 1 ? "" : "s"}{baseFile ? ` on top of "${baseFile.label}"` : ""}. A file this app
          didn't make is never replaced.
        </p>
        {#if written}
          <p class="ok">
            {written.replaced ? "Updated" : "Saved"} {written.path}. In the game: Options, Game, Item Filter, click the reload arrow and pick
            "{written.name.replace(/\.filter$/i, "")}". After saving again, press reload in the game to pick up the change.
          </p>
        {/if}
      </section>

      <section class="grow">
        <header class="row">
          <h3>The build's rules</h3>
          <span class="spacer"></span>
          <button class="small" onclick={() => (showText = !showText)}>{showText ? "Hide file text" : "Show file text"}</button>
        </header>
        {#if showText}
          <pre>{previewHead}{preview.length > previewHead.length ? "\n…" : ""}</pre>
        {:else}
          {#each blocks as b, i (i)}
            <div class="block">
              <div class="label-preview" style="color: {cssColour(b.style.text)}; border-color: {cssColour(b.style.border)}; background: {cssColour(b.style.background, 0.94)}">
                {b.comment}
              </div>
              <ul>{#each b.conditions as c (c)}<li>{c}</li>{/each}</ul>
            </div>
          {:else}
            <p class="muted">No rules yet: include some gear and turn on at least one rule.</p>
          {/each}
        {/if}
      </section>
    </div>
  </div>
</div>

<style>
  .filter { padding: 1rem; overflow: auto; height: 100%; box-sizing: border-box; }
  .hint { color: var(--muted); font-size: 0.85rem; margin: 0 0 1rem; max-width: 70rem; }
  .cols { display: grid; grid-template-columns: minmax(0, 1.1fr) minmax(0, 1fr); gap: 1rem; align-items: start; }
  @media (max-width: 1000px) { .cols { grid-template-columns: 1fr; } }
  .col { display: flex; flex-direction: column; gap: 1rem; min-width: 0; }
  section { background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 0.8rem 0.9rem; }
  h3 { margin: 0 0 0.6rem; font-size: 0.95rem; color: var(--accent); }
  header h3 { margin: 0; }
  .row { display: flex; gap: 0.5rem; align-items: center; margin-top: 0.5rem; flex-wrap: wrap; }
  header.row { margin-top: 0; margin-bottom: 0.6rem; }
  .spacer { flex: 1; }
  .muted { color: var(--muted); }
  .small { font-size: 0.8rem; margin: 0.2rem 0 0.5rem; }
  .err { color: var(--bad); white-space: pre-wrap; }
  .ok { color: var(--good); font-size: 0.85rem; }
  select, input[type="number"], .file-name {
    background: var(--bg); color: var(--text); border: 1px solid var(--line); border-radius: 6px; padding: 0.3rem 0.4rem; font: inherit; font-size: 0.85rem;
  }
  section > select { width: 100%; }
  input[type="number"] { width: 3.8rem; }
  .file-name { flex: 1; min-width: 12rem; }
  input[type="color"] { width: 2rem; height: 1.6rem; padding: 0; border: 1px solid var(--line); background: none; vertical-align: middle; }
  button.small { padding: 0.15rem 0.6rem; font-size: 0.8rem; }
  label { text-transform: none; letter-spacing: normal; font-size: inherit; color: inherit; margin: 0; }
  .gear { display: grid; gap: 0.2rem; }
  .gear-row { display: flex; gap: 0.5rem; align-items: baseline; font-size: 0.88rem; }
  .gear-row .slot { width: 7.5rem; flex: none; color: var(--muted); font-size: 0.75rem; text-transform: uppercase; letter-spacing: 0.04em; }
  .gear-row .kind { font-size: 0.78rem; }
  .name.unique { color: #c07a3c; }
  .name.rare { color: #d9c55a; }
  .name.magic { color: #8888ff; }
  .rule { border-top: 1px solid var(--line); padding: 0.6rem 0; }
  .rule:first-of-type { border-top: none; padding-top: 0; }
  .rule-head { display: flex; gap: 0.5rem; align-items: center; }
  .opts { display: flex; flex-wrap: wrap; gap: 0.4rem 1rem; font-size: 0.85rem; margin-bottom: 0.5rem; }
  .inline { margin-right: 0.5rem; }
  .style { display: flex; flex-wrap: wrap; gap: 0.4rem 0.8rem; align-items: center; font-size: 0.82rem; color: var(--muted); }
  .label-preview {
    border: 2px solid; padding: 0.15rem 0.6rem; font-family: "Fontin SmallCaps", Georgia, serif; font-weight: 600; white-space: nowrap;
    overflow: hidden; text-overflow: ellipsis; max-width: 100%;
  }
  .style .label-preview { flex-basis: 100%; }
  .block { margin-bottom: 0.8rem; }
  .block ul { list-style: none; margin: 0.3rem 0 0; padding: 0 0 0 0.6rem; font-family: ui-monospace, "Cascadia Mono", Consolas, monospace; font-size: 0.75rem; color: var(--muted); }
  .block li { overflow-wrap: anywhere; }
  pre { background: var(--bg); border: 1px solid var(--line); border-radius: 6px; padding: 0.6rem; font-size: 0.72rem; max-height: 60vh; overflow: auto; white-space: pre-wrap; margin: 0; }
</style>
