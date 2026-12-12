<script lang="ts">
  // Passive tree drawn with PixiJS (WebGL). Drag to pan, wheel to zoom,
  // click a node to allocate or remove it.
  import { onMount } from "svelte";
  import { Application, Container, Graphics } from "pixi.js";
  import type { TreeNode } from "../lib/engine";
  import { hitTest, nodeRadius, type Edge } from "../lib/tree";

  interface Props {
    nodes: TreeNode[];
    edges: Edge[];
    allocated: Set<number>;
    highlight?: Set<number>;
    path?: Set<number>;
    /** Bump to re-fit the view (e.g. when switching ascendancy). */
    fitKey?: string;
    onToggle: (node: TreeNode) => void;
    onHover: (node: TreeNode | null, x: number, y: number) => void;
    onContext?: (node: TreeNode, x: number, y: number) => void;
  }

  let {
    nodes,
    edges,
    allocated,
    highlight = new Set(),
    path = new Set(),
    fitKey = "",
    onToggle,
    onHover,
    onContext,
  }: Props = $props();

  let host: HTMLDivElement;
  let app: Application | null = null;
  let world: Container | null = null;
  let base: Graphics | null = null;
  let live: Graphics | null = null;
  let failed = $state<string | null>(null);

  const COLORS = {
    edge: 0x5a5140,
    edgeAlloc: 0xc8a45d,
    edgePath: 0x6fa8dc,
    node: 0x332e25,
    nodeRing: 0x857a62,
    notableRing: 0x9b8a62,
    keystoneRing: 0xb9a26e,
    alloc: 0xc8a45d,
    path: 0x6fa8dc,
    highlight: 0xe0508c,
    start: 0x8a7a55,
  };

  function strokeEdges(g: Graphics, list: Edge[], width: number, color: number) {
    if (!list.length) return;
    for (const e of list) {
      if (e.arc) {
        const { cx, cy, r, start, end } = e.arc;
        g.moveTo(cx + r * Math.cos(start), cy + r * Math.sin(start));
        g.arc(cx, cy, r, start, end);
      } else {
        g.moveTo(e.a.x, e.a.y);
        g.lineTo(e.b.x, e.b.y);
      }
    }
    g.stroke({ width, color, cap: "round" });
  }

  function ringColor(n: TreeNode) {
    if (n.type === "Keystone") return COLORS.keystoneRing;
    if (n.type === "Notable" || n.type === "Socket") return COLORS.notableRing;
    if (n.type === "ClassStart" || n.type === "AscendClassStart") return COLORS.start;
    return COLORS.nodeRing;
  }

  // Everything that doesn't change with allocation: drawn once per tree.
  function drawBase() {
    if (!base) return;
    base.clear();
    strokeEdges(base, edges, 10, COLORS.edge);
    for (const n of nodes) {
      const r = nodeRadius(n);
      base.circle(n.x, n.y, r).fill({ color: COLORS.node }).stroke({ width: n.type === "Normal" ? 6 : 10, color: ringColor(n) });
    }
  }

  // Allocated nodes, the hover path and search matches: redrawn on change.
  function drawLive() {
    if (!live) return;
    live.clear();
    const allocEdges = edges.filter((e) => allocated.has(e.a.id) && allocated.has(e.b.id));
    strokeEdges(live, allocEdges, 16, COLORS.edgeAlloc);
    if (path.size) {
      const pathEdges = edges.filter(
        (e) => (path.has(e.a.id) || allocated.has(e.a.id)) && (path.has(e.b.id) || allocated.has(e.b.id)) && !(allocated.has(e.a.id) && allocated.has(e.b.id)),
      );
      strokeEdges(live, pathEdges, 16, COLORS.edgePath);
    }
    for (const n of nodes) {
      const r = nodeRadius(n);
      if (allocated.has(n.id)) {
        live.circle(n.x, n.y, r).fill({ color: COLORS.alloc });
      } else if (path.has(n.id)) {
        live.circle(n.x, n.y, r).fill({ color: COLORS.path });
      }
      if (highlight.has(n.id)) {
        live.circle(n.x, n.y, r + 28).stroke({ width: 14, color: COLORS.highlight });
      }
    }
  }

  function fit() {
    if (!app || !world || !nodes.length) return;
    let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
    for (const n of nodes) {
      minX = Math.min(minX, n.x); maxX = Math.max(maxX, n.x);
      minY = Math.min(minY, n.y); maxY = Math.max(maxY, n.y);
    }
    const pad = 200;
    const w = app.renderer.width / app.renderer.resolution;
    const h = app.renderer.height / app.renderer.resolution;
    const scale = Math.min(w / (maxX - minX + pad * 2), h / (maxY - minY + pad * 2));
    world.scale.set(scale);
    world.position.set(w / 2 - ((minX + maxX) / 2) * scale, h / 2 - ((minY + maxY) / 2) * scale);
  }

  export function zoomBy(factor: number) {
    if (!app || !world) return;
    const w = app.renderer.width / app.renderer.resolution;
    const h = app.renderer.height / app.renderer.resolution;
    zoomAt(w / 2, h / 2, factor);
  }

  export function recenter() {
    fit();
  }

  function zoomAt(sx: number, sy: number, factor: number) {
    if (!world) return;
    const old = world.scale.x;
    const next = Math.min(2, Math.max(0.01, old * factor));
    const wx = (sx - world.position.x) / old;
    const wy = (sy - world.position.y) / old;
    world.scale.set(next);
    world.position.set(sx - wx * next, sy - wy * next);
  }

  function toWorld(sx: number, sy: number) {
    const s = world!.scale.x;
    return { x: (sx - world!.position.x) / s, y: (sy - world!.position.y) / s };
  }

  onMount(() => {
    let destroyed = false;
    let dragging = false;
    let moved = 0;
    let lastX = 0, lastY = 0;
    let hovered: TreeNode | undefined;
    const pixi = new Application();

    const localXY = (e: PointerEvent | WheelEvent | MouseEvent) => {
      const rect = host.getBoundingClientRect();
      return { x: e.clientX - rect.left, y: e.clientY - rect.top };
    };

    const onDown = (e: PointerEvent) => {
      if (e.button !== 0) return;
      dragging = true;
      moved = 0;
      lastX = e.clientX;
      lastY = e.clientY;
      host.setPointerCapture(e.pointerId);
    };
    const onMove = (e: PointerEvent) => {
      if (!world) return;
      if (dragging) {
        const dx = e.clientX - lastX, dy = e.clientY - lastY;
        moved += Math.abs(dx) + Math.abs(dy);
        world.position.x += dx;
        world.position.y += dy;
        lastX = e.clientX;
        lastY = e.clientY;
      }
      const p = localXY(e);
      const w = toWorld(p.x, p.y);
      // Keep small nodes at least ~8px wide to hit when zoomed out.
      const slack = Math.min(4, Math.max(1, 8 / (30 * world.scale.x)));
      const n = hitTest(nodes, w.x, w.y, slack);
      host.style.cursor = n ? "pointer" : dragging ? "grabbing" : "grab";
      if (n !== hovered) {
        hovered = n;
        onHover(n ?? null, e.clientX, e.clientY);
      } else if (n) {
        onHover(n, e.clientX, e.clientY);
      }
    };
    const onUp = (e: PointerEvent) => {
      if (!dragging) return;
      dragging = false;
      host.releasePointerCapture(e.pointerId);
      if (moved < 5 && hovered) onToggle(hovered);
    };
    const onLeave = () => {
      if (!dragging && hovered) {
        hovered = undefined;
        onHover(null, 0, 0);
      }
    };
    const onWheel = (e: WheelEvent) => {
      e.preventDefault();
      const p = localXY(e);
      zoomAt(p.x, p.y, e.deltaY < 0 ? 1.15 : 1 / 1.15);
    };
    const onCtx = (e: MouseEvent) => {
      e.preventDefault();
      if (hovered && onContext) onContext(hovered, e.clientX, e.clientY);
    };

    pixi
      .init({ resizeTo: host, background: 0x15130f, antialias: true, autoDensity: true, resolution: window.devicePixelRatio || 1 })
      .then(() => {
        if (destroyed) {
          pixi.destroy(true);
          return;
        }
        app = pixi;
        host.appendChild(pixi.canvas);
        world = new Container();
        base = new Graphics();
        live = new Graphics();
        world.addChild(base, live);
        pixi.stage.addChild(world);
        drawBase();
        drawLive();
        fit();
        host.addEventListener("pointerdown", onDown);
        host.addEventListener("pointermove", onMove);
        host.addEventListener("pointerup", onUp);
        host.addEventListener("pointerleave", onLeave);
        host.addEventListener("wheel", onWheel, { passive: false });
        host.addEventListener("contextmenu", onCtx);
      })
      .catch((err) => {
        failed = `Couldn't start the tree renderer (WebGL): ${err}`;
      });

    return () => {
      destroyed = true;
      host.removeEventListener("pointerdown", onDown);
      host.removeEventListener("pointermove", onMove);
      host.removeEventListener("pointerup", onUp);
      host.removeEventListener("pointerleave", onLeave);
      host.removeEventListener("wheel", onWheel);
      host.removeEventListener("contextmenu", onCtx);
      if (app) app.destroy(true, { children: true });
      app = null;
      world = base = live = null;
    };
  });

  // Redraw when the inputs change.
  $effect(() => {
    void nodes;
    void edges;
    drawBase();
  });
  $effect(() => {
    void allocated;
    void highlight;
    void path;
    drawLive();
  });
  $effect(() => {
    void fitKey;
    fit();
  });
</script>

<div class="tree-host" bind:this={host}>
  {#if failed}
    <p class="error">{failed}</p>
  {/if}
</div>

<style>
  .tree-host {
    position: absolute;
    inset: 0;
    overflow: hidden;
    cursor: grab;
    touch-action: none;
  }
  .error {
    position: absolute;
    top: 1rem;
    left: 1rem;
    color: var(--bad);
  }
</style>
