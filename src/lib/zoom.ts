// Zoom limits for the passive and Atlas trees.

/** At this scale a normal passive is about 40 px across, close to the game's closest zoom. */
export const MAX_ZOOM = 0.4;
/** How far past "whole tree in view" the user may zoom out. */
export const MIN_ZOOM_OF_FIT = 0.8;

/** Keeps a scale between a little below the fitted scale and MAX_ZOOM. */
export function clampZoom(scale: number, fitScale: number): number {
  const min = fitScale * MIN_ZOOM_OF_FIT;
  const max = Math.max(MAX_ZOOM, fitScale);
  return Math.min(max, Math.max(min, scale));
}
