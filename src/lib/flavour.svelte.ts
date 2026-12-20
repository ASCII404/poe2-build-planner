// Two builds of the app from the same code:
//  - the user build (what players download) shows only what a player needs;
//  - the dev build shows everything, including developer notes (how a number is
//    calculated, which engine and commit ran, source-checkout commands).
// `npm run dev` is always the dev build. Packaged builds are the user build
// unless made with `npm run build:ui:dev` / `npm run build:dev` (vite mode "devbuild").
// Mark anything only developers should see with <DevNote> or `devInfo.show`.

declare const __DEV_BUILD__: boolean;

/** True in the dev build (npm run dev, or a package built with the devbuild mode). */
export const DEV_BUILD: boolean = typeof __DEV_BUILD__ !== "undefined" ? __DEV_BUILD__ : import.meta.env.DEV;

const KEY = "poe2bp.devInfo";

function stored(): boolean {
  try {
    return localStorage.getItem(KEY) !== "off";
  } catch {
    return true;
  }
}

class DevInfo {
  /** Show developer notes now: always false in the user build; in the dev build,
   *  on unless turned off to preview what players see. */
  show = $state(DEV_BUILD && stored());

  toggle() {
    if (!DEV_BUILD) return;
    this.show = !this.show;
    try {
      localStorage.setItem(KEY, this.show ? "on" : "off");
    } catch {
      /* private mode: the choice lasts until restart */
    }
  }
}

export const devInfo = new DevInfo();
