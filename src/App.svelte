<script lang="ts">
  import { onMount } from "svelte";
  import { getVersion } from "@tauri-apps/api/app";
  import {
    editor,
    engineStatus,
    exportPobCode,
    loadPobCode,
    onEngineStatus,
    restartEngine,
    engineChannels,
    setEngineChannel,
    type ChannelInfo,
    type EngineChannel,
    openBuildFolder,
    buildFolderInfo,
    setBuildFolder,
    type BuildFolderInfo,
    saveBuildFile,
    type BuildPlan,
    type SavedBuildFile,
    type EditorResult,
    type EquipArgs,
    type EngineStatus,
    type GemInfo,
    type NodePreview,
    type SkillGroup,
    type TreeNode,
  } from "./lib/engine";
  import { actLabel, stageFor, stageLabel, stageLevel, stageTitle } from "./lib/plan";
  import { ATLAS_STORAGE_KEY, clearAtlas } from "./lib/atlasStore";
  import { loadSavedBuild, saveToLibrary, type SavedBuildInfo } from "./lib/library";
  import LibraryBanner from "./components/LibraryBanner.svelte";
  import { open as openDialog } from "@tauri-apps/plugin-dialog";
  import GameDataBanner from "./components/GameDataBanner.svelte";
  import UpdateBanner from "./components/UpdateBanner.svelte";
  import NotCounted from "./components/NotCounted.svelte";
  import type { UpdateInfo } from "./lib/updates";
  import { prepareTree, searchNodes, type PreparedTree } from "./lib/tree";
  import { TreeArt } from "./lib/treeArt";
  import { describeBuild } from "./lib/stats";
  import TreeView from "./components/TreeView.svelte";
  import SkillsPanel from "./components/SkillsPanel.svelte";
  import ItemsPanel from "./components/ItemsPanel.svelte";
  import GearDialogs from "./components/GearDialogs.svelte";
  import StatsPanel from "./components/StatsPanel.svelte";
  import OverviewPanel from "./components/OverviewPanel.svelte";
  import ConfigPanel from "./components/ConfigPanel.svelte";
  import FloatingTip from "./components/FloatingTip.svelte";
  import { hideTip } from "./lib/tooltip.svelte";
  import PlanPanel from "./components/PlanPanel.svelte";
  import AscendancyBoard from "./components/AscendancyBoard.svelte";
  import { ascendancyCards, ascendancyClick } from "./lib/ascendancy";
  import AtlasPanel from "./components/AtlasPanel.svelte";
  import ItemFilterPanel from "./components/ItemFilterPanel.svelte";
  import ItemCheckBanner from "./components/ItemCheckBanner.svelte";
  import DevNote from "./components/DevNote.svelte";
  import { devInfo } from "./lib/flavour.svelte";

  let status = $state<EngineStatus>({ state: "starting" });
  // Stable and Beta Path of Building 2: the engine buttons in the header.
  let channels = $state.raw<ChannelInfo[]>([]);
  let switching = $state(false);
  let reloadTree = false;
  let switchedTo: ChannelInfo | null = null;
  let tree = $state.raw<PreparedTree | null>(null);
  let result = $state.raw<EditorResult | null>(null);
  let previous = $state.raw<EditorResult | null>(null);
  let gems = $state.raw<GemInfo[]>([]);
  let busy = $state(false);
  let error = $state<string | null>(null);
  let tab = $state<"tree" | "atlas" | "skills" | "items" | "config" | "overview" | "guide" | "filter">("tree");
  // A guide loaded from a .build file, and the file's text to reload stages.
  let plan = $state.raw<BuildPlan | null>(null);
  // The name the build is saved under (file name in the game's folder).
  let buildName = $state("");
  let planJson = "";
  let fileInput: HTMLInputElement | undefined = $state();
  let saved = $state.raw<SavedBuildFile | null>(null);
  // Confirms a pasted build loaded (otherwise a build that looks like the
  // current one seems to do nothing).
  let loadedNote = $state<string | null>(null);
  let loadedTimer: ReturnType<typeof setTimeout> | undefined;
  let showAscendancy = $state(false);
  let search = $state("");
  let importOpen = $state(false);
  let importCode = $state("");
  let copied = $state(false);
  // Your builds: the saved build that's open now (Save changes writes over it).
  let libraryOpen = $state(false);
  let libraryId = $state<string | null>(null);
  const gameVersion = $derived(status.state === "ready" ? (status.game_version ?? null) : null);

  // Hover tooltip and the path it would allocate.
  let hover = $state<{ node: TreeNode; x: number; y: number } | null>(null);
  let preview = $state.raw<NodePreview | null>(null);
  let previewTimer: ReturnType<typeof setTimeout> | undefined;
  // The "+5 to any Attribute" menu: where it was opened relative to its node
  // (dx, dy), so it moves with the node when the tree pans or zooms.
  let attrMenu = $state<{ node: TreeNode; x: number; y: number; dx: number; dy: number; hidden?: boolean } | null>(null);

  const ed = $derived(result?.editor ?? null);
  const allocated = $derived(new Set(ed?.tree.allocated ?? []));
  const currentClass = $derived(tree?.data.classes.find((c) => c.id === ed?.tree.class_id) ?? null);
  const ascName = $derived(ed?.tree.ascendancy ?? null);
  // Every ascendancy of the class, shown side by side in the ascendancy view.
  const ascCards = $derived(tree ? ascendancyCards(tree, currentClass, ascName, allocated) : []);
  const ascNodes = $derived(ascCards.flatMap((c) => c.nodes));
  const highlight = $derived(searchNodes(showAscendancy ? ascNodes : tree?.main ?? [], search));
  // GGG's tree art, if downloaded (npm run fetch-tree-art).
  let treeArt = $state.raw<TreeArt | null>(null);
  const ascArt = $derived(currentClass?.ascendancies.find((a) => a.name === ascName)?.art);
  const centreArt = $derived(ascArt ?? currentClass?.art);
  const startNode = $derived(tree && currentClass ? tree.byId.get(currentClass.start_node) : undefined);
  const pathSet = $derived(new Set(preview && !preview.allocated && hover && preview.id === hover.node.id ? preview.path : []));
  const attributeName = (id: number) => {
    const a = ed?.tree.attributes;
    return a && !Array.isArray(a) ? a[String(id)] : undefined;
  };

  onMount(() => {
    const art = new TreeArt();
    art.init().then((ok) => {
      if (ok) treeArt = art;
    });
    let unlisten: (() => void) | undefined;
    onEngineStatus((s) => {
      status = s;
      if (s.state !== "starting") refreshChannels();
      if (s.state === "ready" && switchedTo) {
        const ch = switchedTo;
        switchedTo = null;
        clearTimeout(loadedTimer);
        loadedNote =
          s.note ??
          `Switched to the ${ch.label} engine (Path of Building 2 ${s.pob_version}${ch.tag && !ch.tag.startsWith("v") ? `, ${ch.tag}` : ""}). Your build came along.`;
        loadedTimer = setTimeout(() => (loadedNote = null), 8000);
      }
      if (s.state === "ready") start();
    }).then((u) => (unlisten = u));
    engineStatus().then((s) => {
      status = s;
      refreshChannels();
      if (s.state === "ready") start();
    });
    return () => unlisten?.();
  });

  let started = false;
  async function start() {
    if (started) return;
    started = true;
    await run(async () => {
      const state = await editor.getState();
      // After a switch the other PoB2 may know other passives.
      if (reloadTree) {
        reloadTree = false;
        tree = prepareTree(await editor.getTree());
      }
      await ensureTree(state);
      setResult(state, false);
      gems = (await editor.listGems()).gems;
    });
  }

  async function ensureTree(state: EditorResult) {
    if (!tree || tree.data.tree_version !== state.build.tree_version) {
      tree = prepareTree(await editor.getTree());
    }
  }

  function setResult(next: EditorResult, keepPrevious = true) {
    previous = keepPrevious ? result : null;
    result = next;
  }

  async function run<T>(fn: () => Promise<T>): Promise<T | undefined> {
    busy = true;
    // The last error stays up while the next action runs and goes only when
    // that one succeeds: clearing it first made a repeated error (such as
    // "not enough passive points") blink off and on, shifting the page.
    try {
      const out = await fn();
      error = null;
      return out;
    } catch (e) {
      error = String(e);
      return undefined;
    } finally {
      busy = false;
    }
  }

  const apply = (p: () => Promise<EditorResult>) =>
    run(async () => {
      setResult(await p());
      return true;
    });

  // A tab click also closes Your builds, which covers the tabs' panels.
  function go(next: typeof tab) {
    tab = next;
    libraryOpen = false;
  }

  // --- Tree -----------------------------------------------------------------

  function toggle(node: TreeNode) {
    if (busy) return;
    if (node.ascendancy) {
      // Another ascendancy's passive: choose that ascendancy first (unless
      // it's locked because points are spent in the chosen one).
      const click = ascendancyClick(node, ascCards);
      if (click.kind === "locked") return;
      if (click.kind === "choose") {
        apply(async () => {
          const chosen = await editor.setAscendancy(click.id);
          if (!click.take) return chosen;
          try {
            return await editor.toggleNode(node.id);
          } catch (e) {
            setResult(chosen);
            throw e;
          }
        }).then(() => {
          if (hover) requestPreview(hover.node);
        });
        return;
      }
    }
    if (node.type === "ClassStart" || node.type === "AscendClassStart") return;
    attrMenu = null;
    apply(() => editor.toggleNode(node.id)).then(() => {
      // Refresh the tooltip for the node under the pointer.
      if (hover) requestPreview(hover.node);
    });
  }

  function requestPreview(node: TreeNode) {
    clearTimeout(previewTimer);
    previewTimer = setTimeout(async () => {
      try {
        const p = await editor.previewNode(node.id);
        if (hover?.node.id === p.id) preview = p;
      } catch {
        // Hover previews are best effort.
      }
    }, 120);
  }

  function onHover(node: TreeNode | null, x: number, y: number) {
    if (!node) {
      hover = null;
      preview = null;
      clearTimeout(previewTimer);
      return;
    }
    const changed = hover?.node.id !== node.id;
    hover = { node, x, y };
    if (changed) {
      preview = null;
      // Another ascendancy's passive can't be reached until it's chosen.
      if (!node.ascendancy || node.ascendancy === ascName) requestPreview(node);
    }
  }

  function onContext(node: TreeNode, x: number, y: number) {
    if (!node.attribute || !node.options?.length) return;
    const p = mainTree?.screenPos(node);
    attrMenu = { node, x, y, dx: p ? x - p.x : 0, dy: p ? y - p.y : 0 };
  }

  // The attribute menu stays on its node while the tree pans or zooms.
  let mainTree = $state<ReturnType<typeof TreeView>>();
  function followView() {
    if (!attrMenu || !mainTree) return;
    const p = mainTree.screenPos(attrMenu.node);
    if (!p) return;
    attrMenu = { ...attrMenu, x: p.x + attrMenu.dx, y: p.y + attrMenu.dy, hidden: !p.inView };
  }

  // A press anywhere outside the attribute menu closes it. On the tree that
  // press only closes the menu: it doesn't also take a passive.
  let attrMenuEl = $state<HTMLDivElement>();
  function closeAttrMenuOutside(e: PointerEvent) {
    if (!attrMenu || !(e.target instanceof Node) || attrMenuEl?.contains(e.target)) return;
    attrMenu = null;
    if (e.target instanceof Element && e.target.closest(".tree-host")) e.stopPropagation();
  }

  function resetTree() {
    if (busy) return;
    const used = ed?.tree.points.used ?? 0;
    if (used > 0 && !confirm(`Remove all ${used} passive points from the passive tree? Your ascendancy passives stay.`)) return;
    attrMenu = null;
    apply(() => editor.resetTree());
  }

  function chooseAttribute(index: number) {
    if (!attrMenu) return;
    const id = attrMenu.node.id;
    attrMenu = null;
    apply(() => editor.setAttribute(id, index));
  }

  // --- Character --------------------------------------------------------------

  function setClass(e: Event) {
    const id = Number((e.currentTarget as HTMLSelectElement).value);
    if ((ed?.tree.allocated.length ?? 0) > 1 && !confirm("Change class? Passives that don't connect to the new class's start will be removed.")) {
      (e.currentTarget as HTMLSelectElement).value = String(ed?.tree.class_id);
      return;
    }
    apply(() => editor.setClass(id));
  }

  // Choose an ascendancy, or 0 to clear it: clearing removes its passives
  // and unlocks the others.
  const setAscendancy = (id: number) => apply(() => editor.setAscendancy(id));


  // --- Import / export ----------------------------------------------------------

  async function importBuild() {
    const text = importCode.trim();
    // A .build file's text pasted in the box: load it like Import build.
    if (text.startsWith("{")) {
      await loadBuildFile(text);
      if (!error) {
        importOpen = false;
        importCode = "";
        if (plan) tab = "guide";
      }
      return;
    }
    loadedNote = null;
    await run(async () => {
      const loaded = await loadPobCode(text);
      const state = await editor.getState();
      await ensureTree(state);
      setResult(state, false);
      importOpen = false;
      importCode = "";
      plan = null;
      libraryId = null;
      if (tab === "guide") tab = "tree";
      showAscendancy = false;
      const b = loaded.build;
      const who = [b.level ? `Level ${b.level}` : null, b.class, b.ascendancy && b.ascendancy !== "None" ? `(${b.ascendancy})` : null]
        .filter(Boolean)
        .join(" ");
      loadedNote = `Loaded ${who || "the build"}${b.main_skill ? `, ${b.main_skill}` : ""}.`;
      clearTimeout(loadedTimer);
      loadedTimer = setTimeout(() => (loadedNote = null), 8000);
    });
  }

  // .build files: the game's Build Planner format (also what build sites offer).
  async function loadBuildFile(json: string, level?: number, steps?: number) {
    await run(async () => {
      const next = await editor.importBuildFile(json, level, steps);
      await ensureTree(next);
      setResult(next, plan !== null && json === planJson);
      if (next.plan && next.plan.name !== plan?.name) {
        buildName = next.plan.name;
        libraryId = null;
      }
      plan = next.plan;
      planJson = json;
      showAscendancy = false;
    });
  }

  async function openBuildFile(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = "";
    if (!file) return;
    if (file.size > 5_000_000) {
      error = "That file is too big to be a .build file.";
      return;
    }
    await loadBuildFile(await file.text());
    if (plan) tab = "guide";
  }

  // A stage is the build as the guide has it at those levels: its passives,
  // skills and gear, with every passive of the stage taken.
  const planStage = (level: number) => loadBuildFile(planJson, level);
  const planSteps = (steps?: number) => loadBuildFile(planJson, plan?.level, steps);

  // Where Save to game writes: found automatically, or picked with Change folder.
  let folder = $state.raw<BuildFolderInfo | null>(null);
  let folderMissing = $state(false);
  buildFolderInfo().then((f) => (folder = f)).catch(() => {});

  async function saveToGame() {
    folder = await buildFolderInfo().catch(() => folder);
    if (folder && !folder.found) {
      saved = null;
      folderMissing = true;
      return;
    }
    folderMissing = false;
    await run(async () => {
      saved = await saveBuildFile(buildName.trim() || plan?.name);
    });
  }

  async function changeFolder() {
    const picked = await openDialog({
      directory: true,
      title: "Pick Path of Exile 2's folder (Documents/My Games/Path of Exile 2) or its BuildPlanner folder",
      defaultPath: folder?.path,
    });
    if (typeof picked !== "string") return;
    try {
      folder = await setBuildFolder(picked);
      folderMissing = false;
      await saveToGame();
    } catch (e) {
      error = String(e);
    }
  }

  async function findFolderAgain() {
    try {
      folder = await setBuildFolder(null);
      folderMissing = !folder.found;
    } catch (e) {
      error = String(e);
    }
  }

  async function openFolder() {
    try {
      await openBuildFolder();
    } catch (e) {
      error = String(e);
    }
  }

  // Reset: back to how the app starts, with an empty build, no guide, no
  // Atlas passives and default configuration. Asks first in the page.
  let gameDataOpen = $state(false);
  let updateOpen = $state(false);
  let itemCheckOpen = $state(false);
  let itemCheckKey = $state<string | null>(null);
  let updateInfo = $state<UpdateInfo | null>(null);
  let appVersion = $state<string | null>(null);
  getVersion().then((v) => (appVersion = v), () => {});
  let confirmReset = $state(false);
  let resetCount = $state(0);
  function reset() {
    confirmReset = false;
    run(async () => {
      const state = await editor.newBuild();
      await ensureTree(state);
      setResult(state, false);
      clearAtlas();
      showAscendancy = false;
      plan = null;
      planJson = "";
      buildName = "";
      libraryId = null;
      importCode = "";
      importOpen = false;
      saved = null;
      error = null;
      tab = "tree";
      resetCount += 1;
    });
  }

  // --- Engine: Stable or Beta Path of Building 2 ---------------------------------------

  async function refreshChannels() {
    try {
      channels = await engineChannels();
    } catch {
      channels = [];
    }
  }

  async function switchEngine(ch: ChannelInfo) {
    if (ch.active && status.state === "ready") return;
    switching = true;
    error = null;
    started = false;
    reloadTree = true;
    try {
      switchedTo = ch;
      await setEngineChannel(ch.id as EngineChannel);
    } catch (e) {
      switchedTo = null;
      error = String(e);
    } finally {
      switching = false;
      refreshChannels();
    }
  }

  async function copyCode() {
    await run(async () => {
      await navigator.clipboard.writeText(await exportPobCode());
      copied = true;
      setTimeout(() => (copied = false), 1500);
    });
  }

  // --- Your builds -------------------------------------------------------------------

  function savedAtlas(): number[] {
    try {
      const v = JSON.parse(localStorage.getItem(ATLAS_STORAGE_KEY) ?? "[]");
      return Array.isArray(v) ? v.filter((n) => typeof n === "number") : [];
    } catch {
      return [];
    }
  }

  const saveBuildToLibrary = (asNew: boolean) =>
    run<SavedBuildInfo>(async () => {
      const b = result?.build;
      const info = await saveToLibrary({
        id: asNew ? null : libraryId,
        name: buildName.trim() || plan?.name || "Unnamed build",
        pob_code: await exportPobCode(),
        plan_json: plan ? planJson : null,
        atlas: savedAtlas(),
        game_version: b?.tree_version ?? gameVersion,
        pob_version: status.state === "ready" ? status.pob_version : null,
        class: b?.class,
        ascendancy: b?.ascendancy,
        level: b?.level,
        main_skill: b?.main_skill,
      });
      libraryId = info.id;
      buildName = info.name;
      return info;
    });

  async function openSavedBuild(id: string) {
    await run(async () => {
      const s = await loadSavedBuild(id);
      // The guide it was saved with, then the build itself over it.
      let nextPlan: BuildPlan | null = null;
      if (s.plan_json) {
        try {
          nextPlan = (await editor.importBuildFile(s.plan_json)).plan;
        } catch {
          nextPlan = null;
        }
      }
      await loadPobCode(s.pob_code);
      const state = await editor.getState();
      await ensureTree(state);
      setResult(state, false);
      plan = nextPlan;
      planJson = nextPlan && s.plan_json ? s.plan_json : "";
      if (s.atlas) localStorage.setItem(ATLAS_STORAGE_KEY, JSON.stringify(s.atlas));
      else clearAtlas();
      resetCount += 1;
      buildName = s.name;
      libraryId = s.id;
      showAscendancy = false;
      saved = null;
      if (tab === "guide" && !plan) tab = "tree";
    });
  }

  // --- Skills and items ------------------------------------------------------------

  const setSkills = (groups: SkillGroup[], main: number) => apply(() => editor.setSkills(groups, main));
  const setFullDps = (group: number, on: boolean) => apply(() => editor.setFullDps(group, on));
  const equip = async (args: EquipArgs) => (await apply(() => editor.equipItem(args))) === true;
  const unequip = (slot: string) => apply(() => editor.unequipItem(slot));
  const setConfig = (values: Record<string, boolean | string>) => apply(() => editor.setConfig(values));
  const searchItems = async (q: string, slot?: string, kind?: "unique" | "base") => {
    try {
      return await editor.searchItems(q, slot, kind);
    } catch {
      return { items: [], total: 0 };
    }
  };
</script>

<div class="shell">
  <header>
    <div class="brand" title="Exile Atlas">
      <svg class="mark" viewBox="7 7 52 50" aria-hidden="true">
        <path d="M28 13A19 19 0 0 0 28 51V45.2A13.2 13.2 0 0 1 28 18.8Z" fill="var(--text)" />
        <path d="M13 29H28V35H13Z" fill="var(--text)" />
        <path d="M44 10L36.217 39.1H44ZM44 41.9H35.469L32.5 53L44 45.5Z" fill="var(--deep)" />
        <path d="M44 10L51.783 39.1H44ZM44 41.9H52.531L55.5 53L44 45.5Z" fill="var(--accent)" />
      </svg>
      <span class="wordmark">Exile Atlas</span>
    </div>
    {#if ed && tree}
      <div class="character">
        <select value={String(ed.tree.class_id)} onchange={setClass} disabled={busy} aria-label="Class">
          {#each tree.data.classes as c (c.id)}<option value={String(c.id)}>{c.name}</option>{/each}
        </select>
        <span class="level" title="Your level follows the passives you allocate: one point per level after 1. Points from quest rewards (+2 each, 24 in all) and weapon set points don't raise it.">Level <b>{ed.level}</b></span>
        <span class="points" title="Passive points used / available at level 100: 99 from levels + 24 from quest rewards, plus any &quot;+N passive skill points&quot; mods. Weapon set passives and ascendancy passives (8) are counted separately.">
          Passives <b>{ed.tree.points.used}{ed.tree.points.max ? ` / ${ed.tree.points.max}` : ""}</b>
          · {ascName ?? "Ascendancy"} <b>{ed.tree.points.ascendancy_used} / {ed.tree.points.ascendancy_max}</b>
        </span>
      </div>
    {/if}
    <span class="spacer"></span>
    <div class="actions">
      <button onclick={() => (importOpen = !importOpen)} disabled={status.state !== "ready"} title="Load a build from a link, a Path of Building code or a .build file's text">Paste build</button>
      <button onclick={() => fileInput?.click()} disabled={status.state !== "ready" || busy} title="Open a .build file from the game's Build Planner or a build site">Import build</button>
      <input bind:this={fileInput} type="file" accept=".build,application/json" hidden onchange={openBuildFile} />
      <button onclick={copyCode} disabled={!result || busy}>{copied ? "Copied" : "Copy PoB code"}</button>
      <input class="build-name" bind:value={buildName} placeholder="Build name" maxlength="80" spellcheck="false" title="The name the build is saved under in the game's Build Planner" onkeydown={(e) => e.key === "Enter" && result && !busy && saveToGame()} />
      <button onclick={saveToGame} disabled={!result || busy} title={`Save this build as a .build file in the game's Build Planner folder${folder?.found && folder.path ? ` (${folder.path})` : ""}. The game picks it up on its own.`}>Save to game</button>
      <button class:active={libraryOpen} onclick={() => (libraryOpen = !libraryOpen)} disabled={status.state !== "ready"} title="Save builds in the app and open them again">Your builds</button>
      <button onclick={() => (confirmReset = true)} disabled={status.state !== "ready" || busy} title="Start over with an empty build">Reset build</button>
      <button class:active={itemCheckOpen} onclick={() => (itemCheckOpen = !itemCheckOpen)} title={`Copy an item in the game, press ${itemCheckKey ?? "the hotkey"}, see if it's an upgrade`}>Item check</button>
      <button onclick={() => (gameDataOpen = !gameDataOpen)} title="Item pictures, the inventory panel, the Atlas tree and keyword tooltips from your Path of Exile 2 install">Game data</button>
      <button class:primary={updateInfo?.available} onclick={() => (updateOpen = !updateOpen)} title="Check for a new version of the app">{updateInfo?.available ? `Update to ${updateInfo.latest}` : "Check for update"}</button>
    </div>
    <div class="engine-box">
    {#if channels.length > 1}
      <div class="engine-switch" role="group" aria-label="Path of Building 2 engine">
        {#each channels as ch (ch.id)}
          <button
            class:active={ch.active}
            disabled={!ch.available || busy || switching || status.state === "starting"}
            onclick={() => switchEngine(ch)}
            title={`${ch.label}: Path of Building 2 ${ch.version}${devInfo.show && ch.tag ? ` (${ch.tag})` : ""}. ${ch.note}${ch.available ? (ch.active ? " In use now." : " Click to switch; your build comes along.") : devInfo.show ? " Not downloaded: run npm run fetch-pob2." : " Not included in this copy of the app."}`}
          >{ch.label} engine</button>
        {/each}
      </div>
    {/if}
    <div class="engine" data-state={status.state} title={status.state === "ready" ? `Path of Building 2 ${status.pob_version}${status.channel ? ` (${status.channel === "stable" ? "Stable" : "Beta"})` : ""}` : ""}>
      <span class="dot"></span>
      {#if status.state === "starting"}Starting engine…{:else if status.state === "ready"}{busy ? "Calculating…" : "Engine ready"}{:else}Engine failed <button class="link" onclick={() => { started = false; restartEngine(); }}>Retry</button>{/if}
    </div>
    </div>
  </header>

  <UpdateBanner bind:open={updateOpen} bind:info={updateInfo} />
  <ItemCheckBanner bind:open={itemCheckOpen} bind:hotkey={itemCheckKey} />
  <GameDataBanner bind:open={gameDataOpen} />
  {#if status.state === "failed"}
    <pre class="banner error">{status.error}</pre>
  {/if}
  {#if error}
    <div class="banner error">{error} <button class="link" onclick={() => (error = null)}>Dismiss</button></div>
  {/if}
  {#if confirmReset}
    <div class="banner warn">
      Reset the planner? This clears the passives, skills, items, Atlas tree, configuration and any imported guide.
      Save first if you want to keep this build.
      <span class="banner-actions">
        <button class="danger" onclick={reset}>Reset everything</button>
        <button onclick={() => (confirmReset = false)}>Cancel</button>
      </span>
    </div>
  {/if}
  {#if folderMissing}
    <div class="banner warn">
      Couldn't find Path of Exile 2's folder{folder?.looked_in.length ? ` (looked in ${folder.looked_in.join(", ")})` : ""}.
      If the game is installed, start it once so it makes its folder, or pick the folder yourself: it's
      <b>My Games/Path of Exile 2</b> inside the Documents folder the game uses.
      <span class="banner-actions">
        <button onclick={changeFolder}>Change folder…</button>
        <button class="link" onclick={() => (folderMissing = false)}>Dismiss</button>
      </span>
    </div>
  {/if}
  {#if loadedNote}
    <div class="banner ok">
      {loadedNote}
      <span class="banner-actions"><button class="link" onclick={() => (loadedNote = null)}>Dismiss</button></span>
    </div>
  {/if}
  {#if saved}
    <div class="banner ok">
      {saved.replaced ? "Updated" : "Saved"} <b>{saved.file_name}</b> in {saved.folder}{folder?.source === "custom" ? " (the folder you picked)" : ""}. The game's Build Planner picks it up on its own,
      even while the game is running.
      <span class="banner-actions">
        <button onclick={openFolder}>Open folder</button>
        <button onclick={changeFolder}>Change folder…</button>
        {#if folder?.source === "custom"}<button onclick={findFolderAgain} title="Forget the picked folder and find the game's folder again">Find automatically</button>{/if}
        <button class="link" onclick={() => (saved = null)}>Dismiss</button>
      </span>
    </div>
  {/if}
  {#if importOpen}
    <div class="banner import">
      <div class="import-main">
      <textarea rows="3" bind:value={importCode} placeholder="Paste a build link (pobb.in, poe.ninja, Maxroll PoB link, pastebin…), a Path of Building code, or a .build file's text" spellcheck="false"></textarea>
      <p class="import-hint">
        Links work from the sites Path of Building imports from: pobb.in, poe.ninja, pob.codes, poe2db, pastebin, rentry and Maxroll's
        Path of Building links (maxroll.gg/poe2/pob/…). For Maxroll planner pages and Mobalytics, use the site's Path of Building
        export and paste what it gives you.
      </p>
      </div>
      <div>
        <button class="primary" onclick={importBuild} disabled={busy || !importCode.trim()}>Load build</button>
        <button onclick={() => (importOpen = false)}>Cancel</button>
      </div>
    </div>
  {/if}

  <div class="body">
    <section class="workspace">
      <nav class="tabs" class:covered={libraryOpen}>
        <button class:active={tab === "tree"} onclick={() => go("tree")}>Passive tree</button>
        <button class:active={tab === "skills"} onclick={() => go("skills")}>Skills</button>
        <button class:active={tab === "items"} onclick={() => go("items")}>Items</button>
        <button class:active={tab === "config"} onclick={() => go("config")}>Configuration</button>
        <button class:active={tab === "atlas"} onclick={() => go("atlas")}>Atlas tree</button>
        <button class:active={tab === "overview"} onclick={() => go("overview")}>Build overview</button>
        <button class:active={tab === "guide"} onclick={() => go("guide")}>Guide</button>
        <button class:active={tab === "filter"} onclick={() => go("filter")}>Loot filter</button>
        {#if result}<span class="summary">{describeBuild(result.build)}</span>{/if}
      </nav>

      <div class="panels">
      <LibraryBanner
        bind:open={libraryOpen}
        canSave={!!result}
        {busy}
        buildName={buildName || plan?.name || ""}
        currentId={libraryId}
        {gameVersion}
        onSave={saveBuildToLibrary}
        onOpen={openSavedBuild}
        onForget={() => (libraryId = null)}
        onImport={() => fileInput?.click()}
      />

      <div class="panel" class:hidden={tab !== "tree"}>
        {#if tree}
          <div class="tree-tools">
            <input placeholder="Search passives (e.g. life, fire)" bind:value={search} />
            {#if search.trim().length >= 2}<span class="muted">{highlight.size} found</span>{/if}
            {#if plan && plan.stages.length > 1}
              {@const currentStage = stageFor(plan.stages, plan.level)}
              <div class="stage-pick" role="group" aria-label="Guide stage">
                <span class="muted">Guide stage</span>
                {#if plan.stages.length <= 5}
                  {#each plan.stages as stage (stage.from)}
                    <button
                      class:active={stage === currentStage}
                      disabled={busy}
                      onclick={() => planStage(stageLevel(stage))}
                      title={`${stageTitle(stage, plan.acts)}: the guide's passives, skills and gear at these levels`}
                    >
                      {actLabel(stage, plan.acts) ?? stageLabel(stage)}
                    </button>
                  {/each}
                {:else}
                  <select
                    disabled={busy}
                    value={currentStage?.from}
                    onchange={(e) => {
                      const stage = plan?.stages.find((s) => s.from === Number(e.currentTarget.value));
                      if (stage) planStage(stageLevel(stage));
                    }}
                  >
                    {#each plan.stages as stage (stage.from)}<option value={stage.from}>{stageTitle(stage, plan.acts)}</option>{/each}
                  </select>
                {/if}
              </div>
            {/if}
            <span class="spacer"></span>
            <button class:active={!showAscendancy} onclick={() => (showAscendancy = false)}>Main tree</button>
            <button class:active={showAscendancy} onclick={() => (showAscendancy = true)} title="Every ascendancy of your class, side by side">
              Ascendancies
            </button>
            <button onclick={resetTree} disabled={busy || !ed?.tree.points.used} title="Remove every passive from the passive tree. Your ascendancy passives stay (Reset ascendancy clears those).">
              Reset passive tree
            </button>
            <button onclick={() => setAscendancy(0)} disabled={busy || !ascName} title="Remove your ascendancy passives and unlock every ascendancy again">
              Reset ascendancy
            </button>
          </div>
          <div class="tree-area">
            <div class="tree-layer" class:hidden={showAscendancy}>
              <TreeView
                bind:this={mainTree}
                nodes={tree.main}
                edges={tree.mainEdges}
                {allocated}
                {highlight}
                path={pathSet}
                art={treeArt}
                {centreArt}
                centreRing
                {startNode}
                fitKey="main"
                onToggle={toggle}
                {onHover}
                {onContext}
                onView={followView}
              />
              <div class="legend">Click a passive to allocate or remove it · drag to move · scroll to zoom · right-click "+5 to any Attribute" to choose one</div>
            </div>
            {#if showAscendancy}
              {#key currentClass?.id}
                <AscendancyBoard
                  cards={ascCards}
                  {allocated}
                  {highlight}
                  path={pathSet}
                  art={treeArt}
                  {busy}
                  pointsUsed={ed?.tree.points.ascendancy_used ?? 0}
                  pointsMax={ed?.tree.points.ascendancy_max ?? 8}
                  onToggle={toggle}
                  onPick={setAscendancy}
                  onReset={() => setAscendancy(0)}
                  {onHover}
                />
              {/key}
            {/if}
          </div>
        {:else}
          <p class="muted pad">Loading the passive tree…</p>
        {/if}
      </div>

      <div class="panel" class:hidden={tab !== "skills"}>
        {#if ed}
          <SkillsPanel groups={ed.skills.groups} mainGroup={ed.skills.main_group} {gems} {busy} stats={result?.stats ?? {}} onChange={setSkills} />
        {/if}
      </div>

      {#if ed}
        <GearDialogs {busy} onEquip={equip} {searchItems} stats={result?.stats ?? {}} />
      {/if}

      <div class="panel" class:hidden={tab !== "items"}>
        {#if ed}
          <ItemsPanel slots={ed.items.slots} {busy} onUnequip={unequip} />
        {/if}
      </div>

      {#if tab === "config" && result}
        <div class="panel">
          <ConfigPanel {busy} stamp={result} onSet={setConfig} />
        </div>
      {/if}
      {#if tab === "atlas"}
        <div class="panel">
          {#key resetCount}<AtlasPanel />{/key}
        </div>
      {/if}

      <div class="panel" class:hidden={tab !== "overview"}>
        {#if result}
          <OverviewPanel {result} {busy} active={tab === "overview"} onUnequip={unequip} onFullDps={setFullDps} />
        {/if}
      </div>

      {#if result}
        <div class="panel" class:hidden={tab !== "filter"}>
          <ItemFilterPanel stamp={result} active={tab === "filter"} buildName={buildName || plan?.name || ""} />
        </div>
      {/if}

      <div class="panel" class:hidden={tab !== "guide"}>
        {#if plan}
          <PlanPanel {plan} {busy} onStage={planStage} onSteps={planSteps} onLoadAnother={() => fileInput?.click()} />
        {:else}
          <div class="no-guide">
            <h2>No guide loaded</h2>
            <p>
              A guide is a build saved as a <b>.build</b> file, from the game's Build Planner or a build site. It brings level stages
              for your skills and gear, and the passives in the order to take them.
            </p>
            <div class="no-guide-actions">
              <button class="primary" onclick={() => fileInput?.click()} disabled={status.state !== "ready" || busy}>Load a guide…</button>
              <button onclick={() => (importOpen = true)} disabled={status.state !== "ready"}>Paste a .build file's text</button>
            </div>
          </div>
        {/if}
      </div>
      </div>
    </section>

    <StatsPanel {result} {previous} />
  </div>

  <footer>
    Exile Atlas{appVersion ? ` ${appVersion}` : ""} ·
    This product isn't affiliated with or endorsed by Grinding Gear Games in any way.
    Calculations by Path of Building Community (PoE2), MIT licence.
    <DevNote>
      Dev build · engine {status.state === "ready" ? `PoB2 ${status.pob_version}${status.channel ? ` ${status.channel}` : ""}` : status.state}{channels.find((c) => c.active)?.tag ? ` @ ${channels.find((c) => c.active)?.tag}` : ""}{gameVersion ? ` · game ${gameVersion}` : ""} · tab {tab}
    </DevNote>
  </footer>
</div>

{#if hover && tab === "tree"}
  <div class="tooltip" style="left: {Math.min(hover.x + 16, window.innerWidth - 340)}px; top: {Math.min(hover.y + 16, window.innerHeight - 260)}px">
    <div class="tt-name">{attributeName(hover.node.id) ? `${hover.node.name} (${attributeName(hover.node.id)})` : hover.node.name}</div>
    <div class="tt-type">{hover.node.type === "Normal" ? "" : hover.node.type}{hover.node.ascendancy ? ` · ${hover.node.ascendancy}` : ""}</div>
    {#each hover.node.stats as s, i (i)}{@const st = hover.node.stat_status?.[i]}<div class="tt-stat" class:tt-uncounted={st === "unsupported"}>{s}{#if st}<NotCounted kind={st} />{/if}</div>{/each}
    {#if hover.node.ascendancy && hover.node.ascendancy !== ascName}
      {@const card = ascCards.find((c) => c.name === hover?.node.ascendancy)}
      <div class="tt-note">
        {card?.state === "locked" ? `Locked: reset your ascendancy to build ${hover.node.ascendancy} instead.` : `Click to choose ${hover.node.ascendancy}.`}
      </div>
    {:else if preview && preview.id === hover.node.id}
      {#if !preview.reachable}
        <div class="tt-note">Not connected to your tree yet.</div>
      {:else if preview.changes.length}
        <div class="tt-changes">
          {#each preview.changes as c, i (i)}<div class={i === 0 ? "tt-head" : c.startsWith("-") ? "neg" : "pos"}>{c}</div>{/each}
        </div>
      {:else if preview.path.length}
        <div class="tt-note">No change to the main stats.</div>
      {/if}
      {#if !preview.allocated && preview.path.length > 1}<div class="tt-note">{preview.path.length} points to get here.</div>{/if}
    {/if}
  </div>
{/if}

{#if attrMenu && !attrMenu.hidden && tab === "tree" && !showAscendancy}
  <div class="attr-menu" bind:this={attrMenuEl} style="left: {attrMenu.x}px; top: {attrMenu.y}px">
    {#each attrMenu.node.options ?? [] as opt, i (i)}
      <button onclick={() => chooseAttribute(i + 1)}>{opt}</button>
    {/each}
  </div>
{/if}

<FloatingTip />
<svelte:window onscroll={hideTip} onwheel={hideTip} onpointerdowncapture={closeAttrMenuOutside} onkeydown={(e) => e.key === "Escape" && (attrMenu = null)} />

<style>
  .shell { height: 100vh; display: flex; flex-direction: column; }
  header { flex-wrap: wrap; }
  .brand { display: flex; align-items: center; gap: 0.45rem; margin-right: 0.6rem; user-select: none; }
  .brand .mark { width: 1.85rem; height: 1.8rem; flex: none; }
  .wordmark { font-family: "Cinzel", Georgia, serif; font-weight: 600; font-size: 1.15rem; letter-spacing: 0.06em; color: var(--text); white-space: nowrap; }
  .character { display: flex; align-items: center; gap: 0.5rem; flex-wrap: wrap; }
  .character select {
    background: var(--bg); color: var(--text); border: 1px solid var(--line); border-radius: 6px; padding: 0.3rem 0.4rem; font: inherit;
  }
  .points, .level { color: var(--muted); font-size: 0.9rem; }
  .level b { color: var(--text); }
  .points b { color: var(--text); }
  .spacer { flex: 1; }
  .actions { display: flex; flex-wrap: wrap; gap: 0.4rem; }
  .banner { margin: 0.6rem 1rem 0; padding: 0.6rem 0.8rem; border-radius: 8px; background: var(--panel); border: 1px solid var(--line); }
  .banner.ok { border-color: var(--good); }
  .build-name { width: 12rem; }
  .banner.warn { border-color: var(--accent); }
  .banner-actions { display: inline-flex; gap: 0.4rem; margin-left: 0.6rem; align-items: center; }
  .danger { border-color: var(--bad); color: var(--bad); }
  .banner.error { border-color: var(--bad); color: var(--bad); white-space: pre-wrap; font-size: 0.85rem; }
  .banner.import { display: flex; gap: 0.6rem; align-items: flex-start; }
  .banner.import textarea { width: 100%; }
  .banner.import .import-main { flex: 1; gap: 0; }
  .banner.import div { display: flex; flex-direction: column; gap: 0.4rem; }
  .body { flex: 1; min-height: 0; display: grid; grid-template-columns: minmax(0, 1fr) 330px; }
  .workspace { display: flex; flex-direction: column; min-width: 0; min-height: 0; background: none; border: none; padding: 0; margin: 0; border-radius: 0; }
  .import-hint { color: var(--muted); font-size: 0.78rem; margin: 0.3rem 0; }
  .tabs { display: flex; gap: 0.25rem; padding: 0.5rem 1rem 0; border-bottom: 1px solid var(--line); align-items: flex-end; }
  .tabs button { border-radius: 6px 6px 0 0; border-bottom: none; background: transparent; color: var(--muted); }
  .tabs button.active { background: linear-gradient(180deg, rgba(107, 63, 10, 0.45), var(--panel)); color: var(--text); border-color: var(--line); box-shadow: inset 0 2px 0 var(--accent); }
  .summary { margin-left: auto; color: var(--muted); font-size: 0.85rem; padding-bottom: 0.4rem; }
  .panels { flex: 1; min-height: 0; position: relative; display: flex; flex-direction: column; }
  .tabs.covered button.active { background: transparent; color: var(--muted); border-color: var(--line); }
  .panel { flex: 1; min-height: 0; position: relative; display: flex; flex-direction: column; }
  .panel.hidden { display: none; }
  /* The tree fills the whole tab; its toolbar floats on top of it. */
  .tree-tools {
    position: absolute; top: 0; left: 0; right: 0; z-index: 2;
    display: flex; gap: 0.5rem; align-items: center; padding: 0.5rem 1rem; pointer-events: none;
  }
  .tree-tools > * { pointer-events: auto; }
  .tree-tools .spacer { pointer-events: none; }
  .tree-tools .muted { background: rgba(17, 16, 18, 0.8); padding: 0.15rem 0.45rem; border-radius: 4px; }
  .tree-tools input { width: 260px; background: var(--bg); color: var(--text); border: 1px solid var(--line); border-radius: 6px; padding: 0.3rem 0.5rem; font: inherit; }
  .tree-tools button.active { border-color: var(--accent); color: var(--accent); }
  .stage-pick { display: flex; gap: 0.3rem; align-items: center; }
  .stage-pick button { padding: 0.3rem 0.6rem; font-size: 0.85rem; }
  .stage-pick select { background: var(--bg); color: var(--text); border: 1px solid var(--line); border-radius: 6px; padding: 0.3rem 0.4rem; font: inherit; }
  .engine-box { display: flex; align-items: center; gap: 0.75rem; flex-shrink: 0; }
  .no-guide { max-width: 34rem; margin: 3rem auto; padding: 0 1.5rem; text-align: center; }
  .no-guide h2 { margin: 0 0 0.6rem; font-size: 1.1rem; }
  .no-guide p { color: var(--muted); line-height: 1.5; }
  .no-guide-actions { display: flex; gap: 0.5rem; justify-content: center; margin-top: 1rem; }
  footer :global(.dev-note) { margin-left: 0.5rem; }
  .engine-switch { display: flex; }
  .engine-switch button { padding: 0.35rem 0.75rem; font-size: 0.85rem; border-radius: 0; }
  .engine-switch button:first-child { border-radius: 6px 0 0 6px; }
  .engine-switch button:last-child { border-radius: 0 6px 6px 0; margin-left: -1px; }
  .engine-switch button.active { border-color: var(--accent); color: var(--accent); position: relative; z-index: 1; }
  .engine-switch button.active:disabled { opacity: 1; }
  .tree-area { position: absolute; inset: 0; }
  .tree-layer { position: absolute; inset: 0; }
  .tree-layer.hidden { display: none; }
  .legend { position: absolute; left: 0.8rem; bottom: 0.6rem; color: var(--muted); font-size: 0.75rem; pointer-events: none; }
  .muted { color: var(--muted); font-size: 0.85rem; }
  .pad { padding: 1rem; }
  .tooltip {
    position: fixed; z-index: 10; width: 320px; pointer-events: none;
    background: rgba(17, 16, 18, 0.96); border: 1px solid var(--accent); border-radius: 6px; padding: 0.6rem 0.75rem; font-size: 0.82rem;
  }
  .tt-name { font-weight: 600; color: var(--text); }
  .tt-type { color: var(--muted); font-size: 0.75rem; margin-bottom: 0.3rem; }
  .tt-stat { color: #9db0d8; }
  .tt-uncounted { opacity: 0.75; }
  .tt-changes { margin-top: 0.45rem; border-top: 1px solid var(--line); padding-top: 0.35rem; }
  .tt-head { color: var(--muted); }
  .pos { color: var(--good); }
  .neg { color: var(--bad); }
  .tt-note { color: var(--muted); margin-top: 0.35rem; font-size: 0.78rem; }
  .attr-menu { position: fixed; z-index: 11; display: flex; flex-direction: column; gap: 0.2rem; background: var(--panel); border: 1px solid var(--accent); border-radius: 6px; padding: 0.4rem; }
</style>
