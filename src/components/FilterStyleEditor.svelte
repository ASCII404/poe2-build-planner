<script lang="ts">
  // Colours, size, sound, beam and map icon of one filter rule.
  import { BEAM_COLOURS, ICON_SHAPES, hexOf, rgbOf, type FilterStyle } from "../lib/itemFilter";

  let { style = $bindable() }: { style: FilterStyle } = $props();
</script>

<div class="style">
  <label title="Text colour">Text <input type="color" value={hexOf(style.text)} oninput={(e) => (style = { ...style, text: rgbOf(e.currentTarget.value) })} /></label>
  <label title="Border colour">Border <input type="color" value={hexOf(style.border)} oninput={(e) => (style = { ...style, border: rgbOf(e.currentTarget.value) })} /></label>
  <label title="Background colour">Back <input type="color" value={hexOf(style.background)} oninput={(e) => (style = { ...style, background: rgbOf(e.currentTarget.value) })} /></label>
  <label>Size <input type="number" min="1" max="45" value={style.size} oninput={(e) => (style = { ...style, size: Number(e.currentTarget.value) || 32 })} /></label>
  <label>Sound
    <select value={style.sound} onchange={(e) => (style = { ...style, sound: Number(e.currentTarget.value) })}>
      <option value={0}>None</option>
      {#each Array.from({ length: 16 }, (_, i) => i + 1) as n (n)}<option value={n}>{n}</option>{/each}
    </select>
  </label>
  <label>Beam
    <select value={style.beam} onchange={(e) => (style = { ...style, beam: e.currentTarget.value as FilterStyle["beam"] })}>
      <option value="">None</option>
      {#each BEAM_COLOURS as c (c)}<option value={c}>{c}</option>{/each}
    </select>
  </label>
  <label>Map icon
    <select value={style.icon} onchange={(e) => (style = { ...style, icon: e.currentTarget.value as FilterStyle["icon"] })}>
      <option value="">None</option>
      {#each BEAM_COLOURS as c (c)}<option value={c}>{c}</option>{/each}
    </select>
    {#if style.icon}
      <select value={style.shape} onchange={(e) => (style = { ...style, shape: e.currentTarget.value as FilterStyle["shape"] })}>
        {#each ICON_SHAPES as c (c)}<option value={c}>{c === "UpsideDownHouse" ? "House" : c}</option>{/each}
      </select>
    {/if}
  </label>
</div>

<style>
  .style { display: flex; flex-wrap: wrap; gap: 0.4rem 0.8rem; align-items: center; font-size: 0.82rem; color: var(--muted); }
  label { display: inline-flex; gap: 0.3rem; align-items: center; text-transform: none; letter-spacing: normal; font-size: inherit; color: inherit; margin: 0; font-weight: normal; }
  select, input[type="number"] { background: var(--bg); color: var(--text); border: 1px solid var(--line); border-radius: 6px; padding: 0.2rem 0.3rem; font: inherit; }
  input[type="number"] { width: 3.5rem; }
  input[type="color"] { width: 2rem; height: 1.6rem; padding: 0; border: 1px solid var(--line); background: none; }
</style>
