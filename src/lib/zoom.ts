// Zoom and pan limits for the passive and Atlas trees.

/** At this scale a normal passive is about 40 px across, close to the game's closest zoom. */
export const MAX_ZOOM = 0.4;
/** Zooming out stops when the whole tree fits the view. */
export const MIN_ZOOM_OF_FIT = 1;

/** Keeps a scale between the fitted scale and MAX_ZOOM. */
export function clampZoom(scale: number, fitScale: number): number {
  const min = fitScale * MIN_ZOOM_OF_FIT;
  const max = Math.max(MAX_ZOOM, fitScale);
  return Math.min(max, Math.max(min, scale));
}

export interface Bounds {
  minX: number;
  minY: number;
  maxX: number;
  maxY: number;
}

/**
 * Keeps the tree on screen while panning: along each axis, a tree smaller
 * than the view stays centred, and a bigger one can't be dragged so far
 * that empty space shows past its edge.
 */
export function clampPan(
  pos: { x: number; y: number },
  scale: number,
  tree: Bounds,
  view: { width: number; height: number },
): { x: number; y: number } {
  const axis = (p: number, lo: number, hi: number, size: number) => {
    const a = lo * scale;
    const b = hi * scale;
    if (b - a <= size) return size / 2 - (a + b) / 2;
    return Math.min(-a, Math.max(size - b, p));
  };
  return {
    x: axis(pos.x, tree.minX, tree.maxX, view.width),
    y: axis(pos.y, tree.minY, tree.maxY, view.height),
  };
}
