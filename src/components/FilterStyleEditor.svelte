<script lang="ts">
  // Colours, size, sound, beam and map icon of one filter rule.
  import { BEAM_COLOURS, ICON_SHAPES, hexOf, rgbOf, type FilterStyle } from "../lib/itemFilter";

  let { style = $bindable() }: { style: FilterStyle } = $props();
</script>

<div class="style">
  {#each [["text", "Text colour"], ["background", "Background colour"], ["border", "Border colour"]] as const as [key, label] (key)}
    <div class="row">
      <span>{label}</span>
      <label class="swatch" title={label}>
        <input type="color" value={hexOf(style[key])} oninput={(e) => (style = { ...style, [key]: rgbOf(e.currentTarget.value) })} />
        <code>{hexOf(style[key]).toUpperCase()}</code>
      </label>
    </div>
  {/each}
  <div class="row">
    <span>Font size</span>
    <label class="num"><input type="number" min="1" max="45" value={style.size} oninput={(e) => (style = { ...style, size: Number(e.currentTarget.value) || 32 })} /> px</label>
  </div>
  <div class="row">
    <span>Alert sound</span>
    <select value={style.sound} onchange={(e) => (style = { ...style, sound: Number(e.currentTarget.value) })}>
      <option value={0}>None</option>
      {#each Array.from({ length: 16 }, (_, i) => i + 1) as n (n)}<option value={n}>Sound {n}</option>{/each}
    </select>
  </div>
  <div class="row">
    <span>Light beam</span>
    <select value={style.beam} onchange={(e) => (style = { ...style, beam: e.currentTarget.value as FilterStyle["beam"] })}>
      <option value="">None</option>
      {#each BEAM_COLOURS as c (c)}<option value={c}>{c}</option>{/each}
    </select>
  </div>
  <div class="row">
    <span>Map icon</span>
    <span class="pair">
      <select value={style.icon} onchange={(e) => (style = { ...style, icon: e.currentTarget.value as FilterStyle["icon"] })}>
        <option value="">None</option>
        {#each BEAM_COLOURS as c (c)}<option value={c}>{c}</option>{/each}
      </select>
      {#if style.icon}
        <select value={style.shape} onchange={(e) => (style = { ...style, shape: e.currentTarget.value as FilterStyle["shape"] })}>
          {#each ICON_SHAPES as c (c)}<option value={c}>{c === "UpsideDownHouse" ? "House" : c}</option>{/each}
        </select>
      {/if}
    </span>
  </div>
</div>

<style>
  .style { display: flex; flex-direction: column; font-size: 0.88rem; }
  .row { display: flex; align-items: center; justify-content: space-between; gap: 0.8rem; min-height: 2.25rem; padding: 0.15rem 0; }
  .row > span:first-child { color: var(--text); opacity: 0.85; }
  label { display: inline-flex; gap: 0.4rem; align-items: center; text-transform: none; letter-spacing: normal; font-size: inherit; color: inherit; margin: 0; font-weight: normal; }
  .swatch { border: 1px solid var(--line); border-radius: 6px; padding: 0.25rem 0.4rem; background: var(--bg); cursor: pointer; }
  .swatch code { font-family: inherit; font-size: 0.78rem; }
  input[type="color"] { width: 1.8rem; height: 1.25rem; padding: 0; border: none; background: none; cursor: pointer; }
  .num { color: var(--muted); font-size: 0.8rem; }
  select, input[type="number"] {
    background: var(--bg); color: var(--text); border: 1px solid var(--line); border-radius: 6px; padding: 0.25rem 0.4rem; font: inherit; font-size: 0.8rem;
  }
  input[type="number"] { width: 3.4rem; }
  .pair { display: inline-flex; gap: 0.35rem; }
</style>
