/// <reference types="vitest/config" />
import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

// Tauri expects a fixed dev server port (see src-tauri/tauri.conf.json).
// The dev build (developer notes shown) is `npm run dev` and any build made with
// `--mode devbuild`; every other build is the user build. See src/lib/flavour.svelte.ts.
export default defineConfig(({ command, mode }) => ({
  plugins: [svelte()],
  define: {
    __DEV_BUILD__: JSON.stringify(command === "serve" || mode === "devbuild"),
  },
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: {
      // Don't reload the UI when Rust code or the PoB2 checkout changes.
      ignored: ["**/src-tauri/**", "**/engine/**", "**/target/**"],
    },
  },
  build: {
    target: "es2022",
  },
  test: {
    include: ["src/**/*.test.ts"],
  },
}));
