# PoE2 Build Planner: current design, for Figma

**2026-12-20: the app uses one palette: warm charcoal surfaces and a single amber family.** `accent` `#f0a030` marks small things (selected borders, active toggles, key numbers), `deep` `#6b3f0a` fills big ones (primary buttons, active tab and stage, selected rows as `rgba(107,63,10,.24)`), `red` `#a8661a` edges them, hover fill `#80500f`. Headings and titles are `text`/`muted`, not coloured. Game colours (rarity, mods, gems, filter labels) are unchanged. Section 1's core table has the new values; hard-coded tints elsewhere in this file still show the original gold/brown ones.

This file describes the desktop app's look as it is in the code today (main, commit `deb6248`), so it can be rebuilt in Figma and edited there. Every value comes from `src/app.css` and the `<style>` blocks in `src/App.svelte` and `src/components/*.svelte`.

**Units.** The app's root font size is **15px**, so `1rem = 15px`. All sizes below are given in px (rounded to the nearest whole px; the exact rem value is in brackets where it matters). Build the Figma file at **1x** on a **1440 × 900** frame, the app window's default size (minimum 1000 × 640).

Screenshots of the real app to trace over: `docs/screenshots/*.jpg` in the repo, and the `desktop-app/*.png` images in the project files (passive tree, skills picker, items, crafter, overview, stats tooltips, loot filter, Your builds, item check window and more).

---

## 1. Colour tokens

Make these Figma colour variables (one "Dark" mode). The first nine are the app's CSS variables; everything else in the app is derived from them or is one of the fixed colours in the sections after.

| Token | Hex | Used for |
|---|---|---|
| `bg` | `#111012` | Window background, inputs, text areas, cards inside panels |
| `panel` | `#19181A` | Header bar, side panels, cards, banners, modals |
| `panel-2` | `#222023` | Buttons, stat tiles, hovered / selected list rows |
| `line` | `#343135` | Every 1px border and divider |
| `text` | `#EAE6E3` | Body text |
| `muted` | `#99938F` | Secondary text, labels, hints, inactive tabs |
| `accent` | `#f0a030` | Red: title, primary button, active / selected borders, section headings, tooltips' border |
| `good` | `#7DB87A` | Positive changes, "upgrade", engine ready dot |
| `bad` | `#E5604F` | Negative changes, errors, danger buttons, "downgrade" |

Rule: **deep amber fills big areas, bright amber marks small details, everything else stays neutral.** Primary button text `#EAE6E3`. The header bar is a gradient `#1F1D20` → `panel` with a `deep` bottom border; the active tab is a deep amber gradient with a 2px `accent` top line. Passive tree: allocated `#f0a030`, path preview light grey `#D8D2CC`, search matches white.

### Game text colours (item rarity and mods)

| Token | Hex | Used for |
|---|---|---|
| `rarity-unique` | `#C07A3C` | Unique item names |
| `rarity-rare` | `#D9C55A` | Rare item names |
| `rarity-magic` | `#8888FF` | Magic item names, explicit mods on the overview card |
| `mod` | `#9DB0D8` | Item mod lines in lists, passive stat lines in tree tooltips |
| `mod-implicit` | `#B9A3E0` | Implicit, rune and enchant lines (`#B4B4FF` on the overview item card) |
| `gem-stat` | `#A9A9FF` | Gem stat lines, Configuration checkboxes / selects, crafted roll text |
| `gem-info` | `#9FC5C2` | Gem info lines |
| `gem-description` | `#D8C99C` | Gem flavour/description lines (italic) |
| `number` | `#8FB3D9` | Numbers in breakdown tables, passive lines on overview, link dots |
| `label-soft` | `#C9C1B0` | Stat names in the right sidebar and tile labels |
| `text-soft` | `#D8CFBF` | Gem description paragraph in the gem picker |
| `def` | `#C9C2B4` | Defence lines on the overview item card |

### Gem colours (icon ring and support chips)

| Gem | Hex |
|---|---|
| Strength (red) | `#D95C4C` |
| Dexterity (green) | `#7FC95A` |
| Intelligence (blue) | `#6C9CF0` |
| None / other | `#C9C2B4` |

### "Not counted" pills (small badges next to stats PoB can't calculate)

| Kind | Border | Text |
|---|---|---|
| Unsupported (default) | `#7A5A3A` | `#D9A46A` |
| Extension (our own data) | `#3F6F4F` | `#8FD0A2` |
| Info | `#4A5468` | `#98A3B8` |

### Passive tree canvas (drawn with PixiJS)

| Token | Hex | Used for |
|---|---|---|
| `tree-bg` | `#0B0B0D` | Tree and ascendancy card background (when no game art) |
| `tree-edge` | `#3B3830` | Unallocated connection |
| `tree-edge-alloc` | `#D9B25F` | Allocated connection |
| `tree-edge-path` | `#8FB8DE` | Path preview connection (on hover) |
| `tree-node` | `#332E25` | Node fill |
| `tree-ring` | `#857A62` | Normal node ring |
| `tree-ring-notable` | `#9B8A62` | Notable / jewel socket ring |
| `tree-ring-keystone` | `#B9A26E` | Keystone ring |
| `tree-alloc` | `#C8A45D` | Allocated node |
| `tree-path` | `#6FA8DC` | Path preview node |
| `tree-highlight` | `#E0508C` | Search match ring |
| `tree-start` | `#8A7A55` | Class start |

Connections are 22 units wide with round caps (in tree coordinates). With the game art imported, nodes use GGG's own frames and icons instead of these flat colours.

### Overview "paper doll" (in-game inventory look)

| Part | Value |
|---|---|
| Doll background | radial gradient, centre `#241F18` → edge `#14110D`, border `#4A3F2E`, inner shadow `0 0 40 rgba(0,0,0,.6)`, radius 10 |
| Slot (filled, no rarity) | linear 180°: `rgba(30,40,60,.55)` → `rgba(12,14,20,.85)`, border `#3D4A5C`, radius 4; hover border `#7A8AA0` |
| Slot empty | `rgba(0,0,0,.35)`, **dashed** border `#3A342A`, label `#6C6455` |
| Slot unique | `rgba(120,60,20,.35)` → `rgba(20,12,6,.9)`, border `#7A4A22` |
| Slot rare | `rgba(110,100,30,.3)` → `rgba(18,16,6,.9)`, border `#6D6228` |
| Slot magic | `rgba(50,50,130,.35)` → `rgba(10,10,24,.9)`, border `#3F3F88` |
| Slot selected | border `accent` + 1px accent ring + glow `0 0 14 rgba(200,164,93,.35)` |
| Change badge (top right of a slot) | good: bg `rgba(18,32,14,.88)` text `good`; bad: bg `rgba(40,14,10,.88)` text `bad`; radius 3 |
| Item card (right column) | bg `#0D0B09`, border `#4A3F2E`, radius 6; head gradient `#2A2419` → `#17140F`; art area radial `#241F18` → `#0D0B09` |

### Translucent overlays

| Use | Value |
|---|---|
| Modal backdrop | `rgba(0,0,0,.55)` |
| Floating toolbar chip on the tree (e.g. "12 found") | `rgba(10,12,20,.75)`, radius 4 |
| Tree tooltip background | `rgba(18,16,12,.96)` |
| Rich tooltips (stat breakdown, keyword tips) | `#0E0D0B` |
| Zebra row | `rgba(255,255,255,.03)` |
| Row hover in the stats sidebar | `rgba(200,164,93,.10)` |
| Main gem row / combo box tint | `rgba(200,164,93,.06)` / `rgba(200,164,93,.08)` |
| Positive / negative change row tint | `rgba(127,191,106,.08)` / `rgba(224,108,90,.08)` |
| Loot filter "ground" preview | `#0B0A08` |

---

## 2. Typography

**Font:** `Segoe UI` (Windows), falling back to the system UI font. In Figma use **Segoe UI** if installed, otherwise **Inter** is a close stand-in.
**Mono:** `Cascadia Mono` / Consolas (text areas for item text and PoB codes).
**Game font:** `Fontin SmallCaps` (falls back to Georgia), used only for the loot-filter label previews so they look like the game's item labels.

Numbers in stats use **tabular figures** (`font-variant-numeric: tabular-nums`): turn on "Tabular numbers" in Figma's type details.

Suggested text styles (px; the app's rem value in brackets):

| Style | Size | Weight | Case / spacing | Colour | Where |
|---|---|---|---|---|---|
| App title | 17 (1.15rem) | 600 | +2% | accent | `h1` (header title where shown) |
| H2 | 18 (1.2rem) | 600 | – | text | Panel titles, selected skill name |
| H2 small | 17 (1.15rem) | 600 | – | text | Build overview title |
| H3 card title | 15–16 (1–1.05rem) | 600 | – | text | Gem details, Configuration section, modal titles |
| Section label | 12 (0.8rem) | 600 | UPPERCASE, +6% | muted | `label`, `h3` defaults |
| Micro heading | 11 (0.72rem) | 600–700 | UPPERCASE, +8% | muted (accent in the stats sidebar and breakdowns) | Sidebar groups, slot names, list section heads |
| Tiny heading | 10 (0.68rem) | 600 | UPPERCASE, +8% | muted | Gem picker sections, skill list sections |
| Body | 15 (1rem) | 400 | – | text | Default |
| Body small | 13.5 (0.9rem) | 400 | – | text | Sidebar stat rows, engine status |
| Secondary | 13 (0.85rem) | 400 | – | muted | Hints, descriptions, meta |
| Caption | 12 (0.8rem) | 400 | – | muted | Tooltips' body, small buttons, details |
| Footnote | 11–12 (0.75–0.78rem) | 400 | – | muted | Legends, footer, tag lines |
| Stat tile value | 19 (1.25rem) | 600 | tabular | text (or good / bad) | Headline tiles in the sidebar |
| Combo total | 18 (1.2rem) | 700 | – | accent | "Combined damage" on Build overview |

Line height: browser default (about 1.2) except tooltips and gem text, which use **1.4–1.45**.

---

## 3. Spacing, radius, borders, shadows

Spacing steps that recur (px): **2, 4, 6, 8, 9, 12, 14, 15, 16, 18, 21**. A 4px grid with 6 and 9 as in-between steps reproduces it closely.

| Token | Value | Where |
|---|---|---|
| `radius-xs` | 3–4 | Badges, small chips, `kbd`, tree toolbar chips, inventory slots |
| `radius-sm` | 5–6 | Buttons, inputs, list rows, tooltips |
| `radius-md` | 7–8 | Cards, panels, banners, dropdowns |
| `radius-lg` | 10 | Modals (item picker, crafter), paper doll |
| `radius-pill` | 999 | Chips, "not counted" pills, tags |
| Border | 1px `line` | Everywhere; selected / active state swaps the colour to `accent` |
| Accent left bar | inset 3px `accent` on the left | Picked gem row, skill counted in the combo |
| Verdict left bar | 4px left border (good / bad / accent) | Item check result per slot |
| Shadow dropdown | `0 12 32 rgba(0,0,0,.55)` | Gem picker dropdown |
| Shadow tooltip | `0 8 24 rgba(0,0,0,.7)` | Rich tooltips |
| Shadow modal | `0 20 60 rgba(0,0,0,.6)` | Item picker, item crafter |
| Item art | drop shadow `0 2 4 rgba(0,0,0,.7)` | Item pictures |

---

## 4. Layout of the main window (1440 × 900)

```
┌──────────────────────────────────────────────────────────────────────────────┐
│ HEADER  (panel, 1px bottom line, padding 14 × 22)                            │
│ [Class ▾] Level 52  Passives 51 / 123 · Ascendancy 2 / 8 ···· [buttons…] ●  │
├──────────────────────────────────────────────────────────────────────────────┤
│ BANNERS (0..n, stacked, each margin 9 16 0, padding 9 12, radius 8)          │
├───────────────────────────────────────────────────────────┬──────────────────┤
│ TABS  Passive tree | Skills | Items | Configuration |      │ STATS SIDEBAR    │
│       Atlas tree | Build overview | (Guide) | Loot filter  │ 330px wide       │
│                                       build summary text → │ panel bg,        │
├───────────────────────────────────────────────────────────┤ left 1px line,   │
│                                                           │ padding 14       │
│ ACTIVE PANEL (fills the rest; scrolls inside)             │                  │
│                                                           │ 2-col stat tiles │
│                                                           │ then grouped     │
│                                                           │ stat rows        │
├───────────────────────────────────────────────────────────┴──────────────────┤
│ FOOTER  "This product isn't affiliated with or endorsed by Grinding Gear     │
│ Games in any way. Calculations by Path of Building Community (PoE2), MIT."   │
│ (12px, muted, centred, padding 11 × 22, 1px top line)                        │
└──────────────────────────────────────────────────────────────────────────────┘
```

- **Body grid:** `[workspace: fill] [sidebar: 330px]`.
- **Header**, left to right: class dropdown; "Level **N**"; "Passives **used / max** · Ascendancy **used / 8**" (labels muted 13.5px, numbers bold in `text`); flexible spacer; action buttons with 6px gaps: *Paste build, Import build, Copy PoB code, [Build name input 180px], Save to game, Your builds, Reset build, Item check, Game data, Check for update* (turns into a gold primary "Update to vX" when one is out); then the **engine switch** (segmented *Stable | Beta*) and the **engine status** (8px dot + text: "Engine ready", "Calculating…", "Starting engine…" or "Engine failed · Retry").
- **Engine dot:** 8px circle. `good` when ready, `bad` when failed, `muted` pulsing (opacity 1 → .3, 1s) while starting.
- **Footer notice is required** (GGG policy): keep it in every public design.

---

## 5. Components

### Buttons
| Variant | Fill | Border | Text | Notes |
|---|---|---|---|---|
| Default | `panel-2` | `line` | `text` | padding 7 × 15, radius 6, 15px |
| Hover | – | `accent` | – | Only the border changes |
| Primary | `accent` | `accent` | `#1A160F`, 600 | "Load build", "Update to…" |
| Active / toggled | as default | `accent` | `accent` | Tree toolbar toggles, strictness, picker kinds |
| Danger | as default | `bad` | `bad` | "Reset everything", delete |
| Link | none | none | `accent`, underlined | "Dismiss", "Retry" |
| Small | as default | – | 12px | padding 2 × 9 |
| Icon close / × | none | none | `muted` → `bad` on hover | |
| Disabled | 50% opacity | | | |

**Segmented control** (engine switch, crafter rarity): buttons side by side, square inner corners, 6px outer corners, active segment has `accent` border and text.

### Tabs
Row with 4px gaps, padding 8 16 0, 1px bottom `line`. Tab = button with top corners 6px, no bottom border, transparent fill, `muted` text. **Active tab:** `panel` fill, `text` colour, `line` border, so it joins the panel below. The build summary ("Spark Stormweaver · level 52" style) sits right-aligned, 13px muted.

### Inputs
`bg` fill, 1px `line`, radius 5–6, padding 5 × 8, inherits the 15px font (13px in dense forms). Focus: border `accent`, no outline. Checkboxes and range sliders use `accent` as accent colour. Number inputs in the gem table are centred.

**Toggle switch** (gem on/off): 30 × 17 track, radius full, off = `line`, on = `accent`; 12px knob in `text`, 2px inset, slides 14px, 150ms.

### Banners
Full-width strips under the header: `panel` fill, radius 8, 1px border, margin 9 16 0, padding 9 12. Border colour tells the kind: `line` neutral, `good` success ("Saved … in the game's folder"), `accent` warning / feature panel (Your builds, Item check, Game data, Update), `bad` error (text also `bad`). Actions sit inline at the end with 6px gaps.

### Stats sidebar (right, 330px)
- **Headline tiles:** 2-column grid, 6px gap. Tile = `panel-2`, radius 6, padding 7 × 9. Label 12px `#C9C1B0`; value 19px/600 tabular. Value turns `good`/`bad` for resistances (capped / negative). A delta after a change ("+312") shows next to the label in `good` or `bad`, 600.
- Tiles shown: DPS, Life, Energy Shield (only if any), Mana, Spirit, Effective HP, Fire / Cold / Lightning / Chaos Res.
- **Groups:** heading 11px/700 uppercase +8% `accent`, 1px bottom line. Rows 13.5px: name `#C9C1B0` left, value 600 `text` right, tabular; padding 3 × 5, radius 4, zebra rows, gold tint on hover. Rows with a breakdown have a dotted underline on the name and show the **breakdown tooltip** on hover.

### Tooltips
- **Tree tooltip** (passives, atlas): 320px wide, `rgba(18,16,12,.96)`, 1px `accent`, radius 6, padding 9 × 11, 12px. Name 600 `accent`; type line 11px `muted`; stat lines `#9DB0D8`; a divider then the "what changes" list (first line muted, gains `good`, losses `bad`); notes 12px muted ("3 points to get here.").
- **Rich tooltip** (stat breakdown): `#0E0D0B`, 1px `accent`, radius 6, padding 9 × 12, 12px, line height 1.4, shadow `0 8 24 rgba(0,0,0,.7)`, width 270–690px. Title 13.5px/700 `accent`; section heads 10.5px uppercase `accent` with a bottom line; tables with 11px muted headers, numbers `#8FB3D9`, zebra rows.
- **Keyword tip** (dotted-underlined game words): same style, 330px wide, title bold `accent`.

### Lists and cards
- **Card / section:** `panel`, 1px `line`, radius 8, padding 12–14. Selected or "main" = `accent` border.
- **Inner card** (inside a panel, e.g. a mod, a passive in overview): `bg`, 1px `line`, radius 6–7, padding 6–9.
- **Chip:** pill, 1px border, 10.5–11px; gem support chips use the gem colour for border and text; disabled chips at 40%.
- **Tag** (e.g. "current" in Your builds): 11px `accent`, 1px `accent` border, radius 4, padding 0 4.

### Modals (Item picker, Item crafter)
Centred, `panel`, 1px `line`, radius 10, shadow `0 20 60 rgba(0,0,0,.6)` over a `rgba(0,0,0,.55)` backdrop.
- **Item picker:** 980 × 720 (max 92vw × 86vh). Header (title 16px/600 + slot name in `accent`), search input + kind toggles (*All / Uniques / Base types*), count line, then a grid of cards (min 260px columns, 6px gap). Card: `bg`, radius 6, padding 6 × 9, min height 66, 56px art column, name 13px/600 (uniques in `rarity-unique`), base 11px muted, implicit 11px `#9DB0D8`; hover = `accent` border + `panel-2` fill.
- **Item crafter:** 1180 × 780 (max 95vw × 90vh). Two columns: settings and mods on the left, a 315px preview column on the right (item card + stat changes), footer bar with actions.

---

## 6. Screens (one Figma frame each)

1. **Passive tree.** The tree canvas fills the whole panel; a floating toolbar sits on top (padding 8 × 15): search field 260px ("Search passives (e.g. life, fire)"), "N found" chip, spacer, *Main tree / Ascendancies* toggles and *Reset ascendancy*. Legend bottom-left in 11px muted: "Click a passive to allocate or remove it · drag to move · scroll to zoom · right-click "+5 to any Attribute" to choose one". The **Ascendancies** view shows every ascendancy of the class side by side as cards (grid, 8px gap, top padding 48 to clear the toolbar); each card has a `panel` head (name, "Chosen · 2 / 8" or "Locked" tag) over a `#0B0B0D` tree; locked cards are greyscale at 45% brightness with a centred message.
2. **Skills.** Top bar (`panel`, padding 11 × 15): "Add a skill" label + gem picker (max 690px). Below: left list 285px (`panel`, groups as rows with gem icon, name, link dots `#8FB3D9` 5px, star for the main skill; selected row `panel-2` + `accent` border) and the detail pane (padding 17 × 21): skill name H2, buttons (★ Main skill, Count in build damage, Disable, Remove), then the **gem table** (columns 28px icon | name | level 63 | quality 63 | on/off 45 | × 30; header row 10.5px uppercase on `panel`; first row tinted gold; supports indented 9px), socket count line, add-support picker and **Gem details** card (two columns 1.3 : 1).
   - **Gem picker dropdown:** full width under the field, `panel`, radius 8, big shadow, two columns: list (max 330px tall) and a 225px detail pane on `bg`. Rows: 26px icon, name 500, tags 11px muted, requirement; active row `panel-2`; gems that don't fit at 45%.
   - **Gem icon:** the game icon with a 1px black ring and a 2px ring mixing the gem colour 55% with `#3A342A`; skill gems radius 4 (square), supports circular. Without art, a glowing diamond (skill) or dot (support) in the gem colour.
3. **Items.** Hint line, then a grid of slot cards (min 280px columns, 11px gap). Slot card: `panel`, radius 8, padding 11 × 12; slot name 11px uppercase muted; item art left; name 600 in rarity colour; base 13px muted; mods 12px `#9DB0D8`, implicits `#B9A3E0`; small buttons (Paste item, Choose item…, Add/Edit mods, Remove); text editor in mono.
4. **Configuration.** One `panel` section (max 900px wide): title, hint, then rows on a 255px + fill grid with 1px top dividers: label (500) with the source in 11px muted, and a checkbox or select in `#A9A9FF`.
5. **Atlas tree.** Same pattern as the passive tree (floating toolbar, 280px search, points chip, legend). Without the game data it shows a centred 560px placeholder.
6. **Build overview.** Two columns: left (padding 17 × 21) and a 360px right column on `panel` with a left line.
   - Title H2 (the poe.ninja-style label, e.g. "Spark Stormweaver") + 13px muted subtitle.
   - **Paper doll**: the in-game inventory layout on an 8-column grid (weapon, weapon, gap, helm/body/belt, gap, weapon, weapon) with rings and amulet beside the body; slots use the rarity gradients above; the item name fades in at the bottom on hover. Flasks and charms below in a 5-column row.
   - **Skills damage**: combo box (accent border, gold tint, total 18px/700 `accent`), then skill cards (min 240px columns): main skill `accent` border, skills in the combo have the 3px accent left bar, damage value 17px bold, per-type lines 12px, support chips, "Count in build damage" checkbox.
   - **Right column:** selected slot title (11px uppercase), item card (art, gradient head, defences, mods in `#8888FF`), then what the item adds (rows tinted green/red) and notable passives (`bg` cards; notable border `#6D5A35`, keystone `accent`).
7. **Guide** (only when a guide .build is loaded). Title in `accent`, stage buttons (active = accent), two columns (min 260px each): numbered passive steps (taken steps full opacity on a zebra tint, others 60%) and gear per stage with pill tags.
8. **Loot filter.** Mode buttons and strictness buttons (0–4, active = accent), then two columns 1.15 : 1 (one column under 1000px wide). Sections on `panel`, heading 14px `accent`. Category rows: 195px name | preview | state (11px; shown `good`, hidden `bad`, partly `accent`) | buttons. **Label preview** = the in-game drop label: Fontin SmallCaps 600, 2px border in the label's border colour, on a `#0B0A08` "ground" strip. Style editor: font size number, colour swatches (30 × 24), selects.
9. **Your builds** (banner panel). Filter field 260px, list of builds (rows: 1px `line`, radius 6, padding 6 × 8; current build has `accent` border; name 600, meta 12px muted with game/planner version, older version in `accent`); row actions Open, Rename, Delete (danger).
10. **Item check window** (separate always-on-top window, **420 × 560**, 13px base). 1px `accent` frame; draggable title bar on `panel-2` ("Item check", `accent` 600, close ×). Item name 16px/700 in rarity colour, then one section per slot it fits: `panel`, radius 6, **4px left border** (upgrade `good`, downgrade `bad`, trade-off `accent`), verdict word bold in the same colour, then a two-column table of stat changes (gains `good`, losses `bad`, numbers right-aligned tabular). Footer 10.5px muted.

---

## 7. States and motion

- Hover: border to `accent` (buttons, cards, inventory slots go to `#7A8AA0`).
- Selected / active: `accent` border and often `accent` text; lists also use `panel-2` fill.
- Disabled / off: 40–50% opacity (gems, skills, chips, buttons).
- Locked ascendancy: greyscale, 45% brightness.
- Motion is minimal: switch knob 150ms, inventory name fade 120ms, engine dot pulse 1s alternate. Nothing else animates.

## 8. Rebuilding tips for Figma

1. Create the colour variables from section 1 and the text styles from section 2 first.
2. Build components with variants: Button (default / hover / primary / active / danger / link / small / disabled), Tab (default / active), Input, Toggle, Chip, Banner (neutral / success / warning / error), Stat tile (neutral / good / bad, with delta), Stat row, Tooltip (tree / rich), Item slot (empty / normal / magic / rare / unique / selected), Gem row, Card.
3. Use auto layout with the spacing steps in section 3; the sidebar is a fixed 330px and the workspace fills.
4. For the tree, atlas, item art and gem icons, paste screenshots from the app as placeholders: these are drawn from the game's own art at runtime and aren't part of the design system.
