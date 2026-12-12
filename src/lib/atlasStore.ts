// Where the Atlas tree's allocated passives are kept between runs.
export const ATLAS_STORAGE_KEY = "poe2-build-planner:atlas-allocated";

/** Forgets the Atlas passives (used by Reset). */
export function clearAtlas(): void {
  localStorage.removeItem(ATLAS_STORAGE_KEY);
}
