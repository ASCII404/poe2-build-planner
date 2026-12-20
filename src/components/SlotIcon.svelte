<script lang="ts">
  // A plain outline of what goes in a slot, for empty slots whose item
  // pictures aren't imported yet (Transcendent Limbs, Prospero's Coins).
  interface Props {
    kind: "coin" | "arm" | "leg";
    size?: number;
  }
  let { kind, size = 60 }: Props = $props();
</script>

<svg width={size} height={size} viewBox="0 0 64 64" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linejoin="round" stroke-linecap="round" aria-hidden="true">
  {#if kind === "coin"}
    <circle cx="32" cy="32" r="22" />
    <circle cx="32" cy="32" r="16" stroke-width="1.5" />
    <path d="M32 21v22M26 27c0-3 3-5 6-5s6 2 6 5-3 4-6 5-6 2-6 5 3 5 6 5 6-2 6-5" stroke-width="2" />
  {:else if kind === "arm"}
    <!-- an upper arm, elbow and forearm ending in an open hand -->
    <path d="M10 14c6-4 14-2 17 4l6 14c1 3 4 4 7 3l6-2c3-1 6 0 7 3l2 4" />
    <path d="M10 14l-2 8c-1 4 1 7 4 8l8 3 10 12c2 3 6 4 9 3l7-2" />
    <path d="M55 40l3 6M51 42l2 8M47 44l1 8M43 45l-1 7" />
  {:else}
    <!-- a thigh, knee, shin and foot -->
    <path d="M24 6h16l-2 22c0 3-1 5-2 7l-1 14 2 5c1 2 3 3 6 3h7c2 0 3 2 2 4H30c-2 0-3-1-3-3l1-9-1-14c-1-3-2-6-2-9z" />
    <path d="M27 30c3 1 7 1 10 0" stroke-width="1.5" />
  {/if}
</svg>
