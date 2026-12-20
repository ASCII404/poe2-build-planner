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

/** Developer notes are shown in the dev build and never in the user build. */
export const devInfo = { show: DEV_BUILD } as const;
