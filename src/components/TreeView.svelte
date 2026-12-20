<script lang="ts">
  // Passive tree drawn with PixiJS (WebGL). Drag to pan, wheel to zoom,
  // click a node to allocate or remove it. With GGG's tree art downloaded
  // (npm run fetch-tree-art) nodes use the game's icons and frames and the
  // class artwork sits in the centre; without it, plain circles are drawn.
  import { clampPan, clampZoom, type Bounds } from "../lib/zoom";
  import { onMount } from "svelte";
  import { Application, Container, Graphics, Sprite, TilingSprite } from "pixi.js";
  // The installed app runs under a CSP without 'unsafe-eval' (the dev server
  // doesn't), so give PixiJS its eval-free shader and uniform code paths.
  import "pixi.js/unsafe-eval";
  import type { TreeNode } from "../lib/engine";
  import { hitTest, nodeRadius, type Edge } from "../lib/tree";
  import { frameName, iconNames, type NodeState, type TreeArt } from "../lib/treeArt";

  interface Props {
    nodes: TreeNode[];
    edges: Edge[];
    allocated: Set<number>;
    highlight?: Set<number>;
    /** One node to point out (a search result picked from a list). */
    focus?: number | null;
    path?: Set<number>;
    /** Game art, when downloaded. */
    art?: TreeArt | null;
    /** Picture in the centre (class or ascendancy artwork), drawn at (0, 0). */
    centreArt?: string;
    /** Draw the big ring around the centre art (main tree only). */
    centreRing?: boolean;
    /** The class start node, to turn the ring's lit part towards it. */
    startNode?: TreeNode;
    /** Which frame and icon sprites a node uses (default: the character tree's). */
    frameFor?: (n: TreeNode, state: NodeState) => string | undefined;
    iconFor?: (n: TreeNode, active: boolean) => string[];
    /** Bump to re-fit the view (e.g. when switching ascendancy). */
    fitKey?: string;
    onToggle: (node: TreeNode) => void;
    onHover: (node: TreeNode | null, x: number, y: number) => void;
    onContext?: (node: TreeNode, x: number, y: number) => void;
    /** Called when the view pans or zooms, so things drawn over a node can follow it. */
    onView?: () => void;
  }

  let {
    nodes,
    edges,
    allocated,
    highlight = new Set(),
    focus = null,
    path = new Set(),
    art = null,
    centreArt,
    centreRing = false,
    startNode,
    frameFor = frameName,
    iconFor = iconNames,
    fitKey = "",
    onToggle,
    onHover,
    onContext,
    onView,
  }: Props = $props();

  let host: HTMLDivElement;
  let app: Application | null = null;
  let world: Container | null = null;
  let backdrop: Container | null = null;
  let centre: Container | null = null;
  let base: Graphics | null = null;
  let live: Graphics | null = null;
  let nodeLayer: Container | null = null;
  let overlay: Graphics | null = null;
  let sprites = new Map<number, { node: TreeNode; frame?: Sprite; icon?: Sprite; state?: string }>();
  let failed = $state<string | null>(null);

  const COLORS = {
    background: 0x0d0c0e,
    edge: 0x2c2a2d,
    edgeAlloc: 0xf0a030,
    edgePath: 0xd8d2cc,
    node: 0x211f22,
    nodeRing: 0x6b6562,
    notableRing: 0x8f8884,
    keystoneRing: 0xb8aea8,
    alloc: 0xf0a030,
    path: 0xd8d2cc,
    highlight: 0xffffff,
    start: 0x6b3f0a,
  };
  const EDGE_WIDTH = 22;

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

  const hasArt = () => !!art;

  function stateOf(n: TreeNode): NodeState {
    return allocated.has(n.id) ? "alloc" : path.has(n.id) ? "path" : "normal";
  }

  function place(sprite: Sprite, x: number, y: number, w: number, h: number) {
    sprite.anchor.set(0.5);
    sprite.position.set(x, y);
    sprite.width = w;
    sprite.height = h;
  }

  // The background tile, kept in step with the tree's pan and zoom.
  let bgTile: { sprite: TilingSprite; unit: number } | null = null;
  function syncBackdrop() {
    if (!bgTile || !app || !world) return;
    const s = world.scale.x;
    bgTile.sprite.width = app.renderer.width / app.renderer.resolution;
    bgTile.sprite.height = app.renderer.height / app.renderer.resolution;
    bgTile.sprite.tileScale.set(bgTile.unit * s);
    bgTile.sprite.tilePosition.set(world.position.x, world.position.y);
  }

  // The tree's extent (with a margin), for keeping it in view while panning.
  let treeBounds: Bounds | null = null;
  function keepInView() {
    if (!app || !world || !treeBounds) return;
    const view = { width: app.renderer.width / app.renderer.resolution, height: app.renderer.height / app.renderer.resolution };
    const p = clampPan({ x: world.position.x, y: world.position.y }, world.scale.x, treeBounds, view);
    world.position.set(p.x, p.y);
  }

  // The tiled background and the centre artwork.
  async function drawBackdrop() {
    if (!backdrop || !centre) return;
    backdrop.removeChildren().forEach((c) => c.destroy());
    centre.removeChildren().forEach((c) => c.destroy());
    const tile = art?.get("background:Background2");
    bgTile = null;
    if (tile) {
      // Drawn in screen space and moved with the tree, so it fills the
      // whole view at any zoom with no edge.
      const bg = new TilingSprite({ texture: tile.texture, width: 1, height: 1 });
      bgTile = { sprite: bg, unit: tile.w / tile.texture.width };
      backdrop.addChild(bg);
      syncBackdrop();
    }
    if (!art || !centreArt) return;
    const wanted = centreArt;
    const pic = await art.loadClassArt(wanted);
    if (!centre || wanted !== centreArt) return;
    if (pic) {
      const s = new Sprite(pic.texture);
      place(s, 0, 0, pic.w, pic.h);
      centre.addChild(s);
    }
    if (centreRing) {
      const ring = art.get("startNode:MainCircle");
      const lit = art.get("startNode:MainCircleActive");
      if (lit && startNode) {
        const s = new Sprite(lit.texture);
        place(s, 0, 0, lit.w, lit.h);
        s.rotation = Math.PI / 2 + Math.atan2(startNode.y, startNode.x);
        centre.addChild(s);
      }
      if (ring) {
        const s = new Sprite(ring.texture);
        place(s, 0, 0, ring.w, ring.h);
        centre.addChild(s);
      }
    }
  }

  // Edges and node sprites: rebuilt when the tree or view changes.
  function drawBase() {
    if (!base || !nodeLayer) return;
    base.clear();
    nodeLayer.removeChildren().forEach((c) => c.destroy());
    sprites = new Map();
    strokeEdges(base, edges, EDGE_WIDTH, COLORS.edge);
    if (hasArt()) {
      for (const n of nodes) {
        const entry: { node: TreeNode; frame?: Sprite; icon?: Sprite } = { node: n };
        if (iconFor(n, true).length) {
          entry.icon = new Sprite();
          entry.icon.anchor.set(0.5);
          entry.icon.position.set(n.x, n.y);
          nodeLayer.addChild(entry.icon);
        }
        if (frameFor(n, "normal")) {
          entry.frame = new Sprite();
          entry.frame.anchor.set(0.5);
          entry.frame.position.set(n.x, n.y);
          nodeLayer.addChild(entry.frame);
        }
        sprites.set(n.id, entry);
      }
    } else {
      for (const n of nodes) {
        const r = nodeRadius(n) * 0.6;
        base.circle(n.x, n.y, r).fill({ color: COLORS.node }).stroke({ width: n.type === "Normal" ? 6 : 10, color: ringColor(n) });
      }
    }
    drawLive();
  }

  function updateSprites() {
    if (!art) return;
    for (const entry of sprites.values()) {
      const state = stateOf(entry.node);
      if (state === entry.state) continue;
      entry.state = state;
      if (entry.frame) {
        const f = art.get(frameFor(entry.node, state)!);
        entry.frame.visible = !!f;
        if (f) {
          entry.frame.texture = f.texture;
          entry.frame.width = f.w;
          entry.frame.height = f.h;
        }
      }
      if (entry.icon) {
        const icon = iconFor(entry.node, state === "alloc").map((name) => art!.get(name)).find(Boolean);
        entry.icon.visible = !!icon;
        if (icon) {
          entry.icon.texture = icon.texture;
          entry.icon.width = icon.w;
          entry.icon.height = icon.h;
        }
      }
    }
  }

  // Allocated nodes, the hover path and search matches: redrawn on change.
  function drawLive() {
    if (!live || !overlay) return;
    live.clear();
    overlay.clear();
    const allocEdges = edges.filter((e) => allocated.has(e.a.id) && allocated.has(e.b.id));
    strokeEdges(live, allocEdges, EDGE_WIDTH, COLORS.edgeAlloc);
    if (path.size) {
      const pathEdges = edges.filter(
        (e) => (path.has(e.a.id) || allocated.has(e.a.id)) && (path.has(e.b.id) || allocated.has(e.b.id)) && !(allocated.has(e.a.id) && allocated.has(e.b.id)),
      );
      strokeEdges(live, pathEdges, EDGE_WIDTH, COLORS.edgePath);
    }
    if (hasArt()) {
      updateSprites();
    } else {
      for (const n of nodes) {
        const r = nodeRadius(n) * 0.6;
        if (allocated.has(n.id)) live.circle(n.x, n.y, r).fill({ color: COLORS.alloc });
        else if (path.has(n.id)) live.circle(n.x, n.y, r).fill({ color: COLORS.path });
      }
    }
    for (const n of nodes) {
      if (highlight.has(n.id)) overlay.circle(n.x, n.y, nodeRadius(n) + 24).stroke({ width: 14, color: COLORS.highlight });
      if (n.id === focus) overlay.circle(n.x, n.y, nodeRadius(n) + 48).stroke({ width: 22, color: COLORS.alloc });
    }
  }

  // Scale that shows the whole tree; zooming out stops a little past it.
  let fitScale = 0.05;
  let needsFit = false;

  function fit() {
    if (!app || !world || !nodes.length) return;
    let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
    for (const n of nodes) {
      minX = Math.min(minX, n.x); maxX = Math.max(maxX, n.x);
      minY = Math.min(minY, n.y); maxY = Math.max(maxY, n.y);
    }
    if (centreArt && !centreRing) {
      // Ascendancy view: show its whole picture, which is centred on (0, 0).
      const r = 1500;
      minX = Math.min(minX, -r); maxX = Math.max(maxX, r);
      minY = Math.min(minY, -r); maxY = Math.max(maxY, r);
    }
    const pad = 300;
    const w = app.renderer.width / app.renderer.resolution;
    const h = app.renderer.height / app.renderer.resolution;
    // Not laid out yet (hidden): fit again once it has a size.
    needsFit = w < 2 || h < 2;
    if (needsFit) return;
    const scale = Math.min(w / (maxX - minX + pad * 2), h / (maxY - minY + pad * 2));
    fitScale = scale;
    treeBounds = { minX: minX - pad, minY: minY - pad, maxX: maxX + pad, maxY: maxY + pad };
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
    const next = clampZoom(old * factor, fitScale);
    const wx = (sx - world.position.x) / old;
    const wy = (sy - world.position.y) / old;
    world.scale.set(next);
    world.position.set(sx - wx * next, sy - wy * next);
    keepInView();
  }

  /** Moves the view to a node, zooming in so it can be clicked. */
  export function focusOn(node: TreeNode, scale = 0.2) {
    if (!app || !world) return;
    const w = app.renderer.width / app.renderer.resolution;
    const h = app.renderer.height / app.renderer.resolution;
    const next = clampZoom(Math.max(world.scale.x, scale), fitScale);
    world.scale.set(next);
    world.position.set(w / 2 - node.x * next, h / 2 - node.y * next);
    keepInView();
  }

  /** Where a node is on screen, in page (client) coordinates. */
  export function screenPos(node: TreeNode) {
    if (!world || !host) return null;
    const rect = host.getBoundingClientRect();
    const s = world.scale.x;
    const x = rect.left + world.position.x + node.x * s;
    const y = rect.top + world.position.y + node.y * s;
    const inView = x >= rect.left && x <= rect.right && y >= rect.top && y <= rect.bottom;
    return { x, y, inView };
  }

  // Tell onView when the pan or zoom changed since the last frame.
  let lastView = "";
  function watchView() {
    if (!world || !onView) return;
    const key = `${world.position.x},${world.position.y},${world.scale.x}`;
    if (key === lastView) return;
    lastView = key;
    onView();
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
        keepInView();
        lastX = e.clientX;
        lastY = e.clientY;
      }
      const p = localXY(e);
      const w = toWorld(p.x, p.y);
      // Keep small nodes at least ~8px wide to hit when zoomed out.
      const slack = Math.min(4, Math.max(1, 8 / (50 * world.scale.x)));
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

    // PixiJS only follows window resizes. The host also changes size when its
    // tab is shown again or the window is maximised while another tab is
    // open, so follow the host itself.
    const sizeWatch = new ResizeObserver(() => {
      if (app && host.clientWidth > 0 && host.clientHeight > 0) app.resize();
    });

    pixi
      .init({ resizeTo: host, background: COLORS.background, antialias: true, autoDensity: true, resolution: window.devicePixelRatio || 1 })
      .then(() => {
        if (destroyed) {
          pixi.destroy(true);
          return;
        }
        app = pixi;
        host.appendChild(pixi.canvas);
        world = new Container();
        backdrop = new Container();
        centre = new Container();
        base = new Graphics();
        live = new Graphics();
        nodeLayer = new Container();
        overlay = new Graphics();
        world.addChild(centre, base, live, nodeLayer, overlay);
        pixi.stage.addChild(backdrop, world);
        pixi.ticker.add(syncBackdrop);
        pixi.ticker.add(watchView);
        pixi.renderer.on("resize", () => (needsFit ? fit() : keepInView()));
        drawBackdrop();
        drawBase();
        fit();
        host.addEventListener("pointerdown", onDown);
        host.addEventListener("pointermove", onMove);
        host.addEventListener("pointerup", onUp);
        host.addEventListener("pointerleave", onLeave);
        host.addEventListener("wheel", onWheel, { passive: false });
        host.addEventListener("contextmenu", onCtx);
        sizeWatch.observe(host);
      })
      .catch((err) => {
        failed = `Couldn't start the tree renderer (WebGL): ${err}`;
      });

    return () => {
      destroyed = true;
      sizeWatch.disconnect();
      host.removeEventListener("pointerdown", onDown);
      host.removeEventListener("pointermove", onMove);
      host.removeEventListener("pointerup", onUp);
      host.removeEventListener("pointerleave", onLeave);
      host.removeEventListener("wheel", onWheel);
      host.removeEventListener("contextmenu", onCtx);
      if (app) app.destroy(true, { children: true });
      app = null;
      world = backdrop = centre = base = live = nodeLayer = overlay = null;
      sprites = new Map();
    };
  });

  // Redraw when the inputs change.
  $effect(() => {
    void art;
    void centreArt;
    void centreRing;
    void startNode;
    drawBackdrop();
  });
  $effect(() => {
    void nodes;
    void edges;
    void art;
    drawBase();
  });
  $effect(() => {
    void allocated;
    void highlight;
    void focus;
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
