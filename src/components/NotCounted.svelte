<script lang="ts">
  // Marks how a line of text counts in the stats:
  //  - "unsupported": Path of Building's calculations leave it out
  //  - "extension": the planner's own rules count it (engine/lua/pob_extensions.lua)
  //  - "info": it changes nothing that is calculated
  import { devInfo } from "../lib/flavour.svelte";

  let { kind = "unsupported" }: { kind?: "unsupported" | "extension" | "info" } = $props();

  const LABELS = {
    unsupported: {
      text: "not in stats",
      title: "Path of Building doesn't calculate this yet, so the stats don't include it. It still works in game.",
    },
    extension: {
      text: "counted by planner",
      title: "Path of Building can't read this line yet. The planner's own rules read it, so the stats include it.",
    },
    info: {
      text: "no stat effect",
      title: "This line doesn't change any number the planner calculates (for example pickup range or a choice in game).",
    },
  } as const;
  const label = $derived(LABELS[kind]);
</script>

<!-- "counted by planner" is a developer note (which of our own rules ran): players
     just see the line counted, like any other. -->
{#if kind !== "extension" || devInfo.show}<span class="nc {kind}" title={label.title}>{label.text}</span>{/if}

<style>
  .nc {
    display: inline-block; margin-left: 0.4rem; padding: 0 0.4rem; border-radius: 999px; vertical-align: 1px;
    border: 1px solid #7a5a3a; color: #d9a46a; font-size: 0.68rem; font-style: normal; line-height: 1.35; cursor: help;
  }
  .nc.extension { border-color: #3f6f4f; color: #8fd0a2; }
  .nc.info { border-color: #4a5468; color: #98a3b8; }
</style>
