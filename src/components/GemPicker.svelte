<script lang="ts">
  // A searchable gem list, like Path of Building's gem selector: type part of
  // a name, its initials ("ctf"), or ":tag" filters; arrows and Enter pick.
  // For supports, gems that work with the group's skill are listed first.
  import type { GemInfo } from "../lib/engine";
  import { gemColor, searchGems } from "../lib/gems";
  import GemIcon from "./GemIcon.svelte";

  interface Props {
    gems: GemInfo[];
    placeholder: string;
    disabled?: boolean;
    /** Names of supports that fit the skill; others are shown dimmed below. */
    fits?: Set<string> | null;
    onPick: (name: string) => void;
  }
  let { gems, placeholder, disabled = false, fits = null, onPick }: Props = $props();

  const LIMIT = 150;
  let query = $state("");
  let open = $state(false);
  let active = $state(0);
  let input: HTMLInputElement;
  let list = $state<HTMLDivElement>();

  const matches = $derived.by(() => {
    const found = searchGems(gems, query);
    if (!fits) return found.slice(0, LIMIT);
    const good = found.filter((g) => fits.has(g.name));
    const rest = found.filter((g) => !fits.has(g.name));
    return [...good, ...rest].slice(0, LIMIT);
  });
  const firstMisfit = $derived(fits ? matches.findIndex((g) => !fits.has(g.name)) : -1);
  const current = $derived(matches[active]);

  $effect(() => {
    void query;
    active = 0;
  });

  function pick(g: GemInfo | undefined) {
    if (!g) return;
    onPick(g.name);
    query = "";
    open = false;
    input.blur();
  }

  function onKey(e: KeyboardEvent) {
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      open = true;
      const step = e.key === "ArrowDown" ? 1 : -1;
      active = Math.max(0, Math.min(matches.length - 1, active + step));
      list?.querySelector(`[data-i="${active}"]`)?.scrollIntoView({ block: "nearest" });
    } else if (e.key === "Enter") {
      e.preventDefault();
      pick(current);
    } else if (e.key === "Escape") {
      open = false;
      input.blur();
    }
  }

  const tagText = (g: GemInfo) => (g.tags ?? "").split(",").map((t) => t.trim()).filter(Boolean).join(" · ");
</script>

<div class="picker" class:open>
  <div class="field">
    <span class="glass" aria-hidden="true">⌕</span>
    <input
      bind:this={input}
      bind:value={query}
      {placeholder}
      {disabled}
      onfocus={() => (open = true)}
      onblur={() => setTimeout(() => (open = false), 120)}
      onkeydown={onKey}
      role="combobox"
      aria-expanded={open}
      aria-controls="gem-list"
      autocomplete="off"
      spellcheck="false"
    />
    <span class="hint">:tag to filter</span>
  </div>
  {#if open && !disabled}
    <div class="drop">
      <div class="list" bind:this={list} id="gem-list" role="listbox">
        {#if matches.length === 0}
          <div class="none">No gems match "{query}".</div>
        {/if}
        {#each matches as g, i (g.name)}
          {#if fits && i === 0 && firstMisfit !== 0}
            <div class="section">Works with this skill</div>
          {/if}
          {#if fits && i === firstMisfit}
            <div class="section">Can't support this skill</div>
          {/if}
          <button
            type="button"
            class="row"
            class:active={i === active}
            class:misfit={fits && !fits.has(g.name)}
            data-i={i}
            role="option"
            aria-selected={i === active}
            onmousedown={(e) => { e.preventDefault(); pick(g); }}
            onmouseenter={() => (active = i)}
          >
            <GemIcon icon={g.icon} name={g.name} color={g.color} support={g.support} size={26} />
            <span class="name" style="color: {gemColor(g.color)}">{g.name}</span>
            <span class="tags">{tagText(g)}</span>
            {#if g.level_req}<span class="req">Lv {g.level_req}</span>{/if}
          </button>
        {/each}
      </div>
      {#if current}
        <div class="detail">
          <div class="dhead">
            <GemIcon icon={current.icon} name={current.name} color={current.color} support={current.support} size={48} />
            <div class="dname" style="color: {gemColor(current.color)}">{current.name}</div>
          </div>
          <div class="dtags">{tagText(current)}</div>
          {#if current.description}<p>{current.description}</p>{/if}
          <div class="dmeta">
            {[current.level_req ? `Requires level ${current.level_req}` : "", current.max_level ? `Max gem level ${current.max_level}` : ""].filter(Boolean).join(" · ")}
          </div>
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .picker { position: relative; }
  .field {
    display: flex; align-items: center; gap: 0.4rem;
    background: var(--bg); border: 1px solid var(--line); border-radius: 6px; padding: 0 0.6rem;
  }
  .picker.open .field { border-color: var(--accent); }
  .glass { color: var(--muted); font-size: 1rem; }
  input {
    flex: 1; background: transparent; border: 0; outline: 0; color: var(--text);
    font: inherit; padding: 0.45rem 0;
  }
  .hint { color: var(--muted); font-size: 0.72rem; white-space: nowrap; }
  .drop {
    position: absolute; z-index: 20; left: 0; right: 0; top: calc(100% + 4px);
    display: grid; grid-template-columns: minmax(0, 1fr) 15rem;
    background: var(--panel); border: 1px solid var(--line); border-radius: 8px;
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.55); overflow: hidden;
  }
  .list { max-height: 22rem; overflow: auto; padding: 0.25rem; }
  .section {
    font-size: 0.68rem; text-transform: uppercase; letter-spacing: 0.08em;
    color: var(--muted); padding: 0.5rem 0.5rem 0.2rem;
  }
  .row {
    display: grid; grid-template-columns: 26px auto minmax(0, 1fr) auto; align-items: center; gap: 0.55rem;
    width: 100%; text-align: left; background: none; border: 0; border-radius: 5px;
    padding: 0.32rem 0.5rem; font: inherit; color: var(--text); cursor: pointer;
  }
  .row.active { background: var(--panel-2); }
  .row.misfit { opacity: 0.45; }
  .name { font-weight: 500; white-space: nowrap; }
  .tags { color: var(--muted); font-size: 0.75rem; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .req { color: var(--muted); font-size: 0.72rem; }
  .none { color: var(--muted); padding: 0.6rem; }
  .detail { border-left: 1px solid var(--line); padding: 0.75rem; background: var(--bg); font-size: 0.82rem; }
  .dhead { display: flex; align-items: center; gap: 0.6rem; }
  .dname { font-weight: 600; font-size: 0.95rem; }
  .dtags { color: var(--muted); font-size: 0.75rem; margin-top: 0.2rem; }
  .detail p { color: #eae6e3; line-height: 1.4; }
  .dmeta { color: var(--muted); font-size: 0.75rem; }
</style>
