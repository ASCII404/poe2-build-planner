import { mount } from "svelte";
import App from "./App.svelte";
import ItemCheck from "./components/ItemCheck.svelte";
import "@fontsource/cinzel/latin-600.css"; // the Exile Atlas wordmark (OFL)
import "./app.css";

import { initGameData } from "./lib/gameData";

// The item check window opens this page with ?view=check.
const view = new URLSearchParams(location.search).get("view");
let app;
if (view === "check") {
  app = mount(ItemCheck, { target: document.getElementById("app")! });
} else {
  // Know where game data comes from before anything loads it.
  await initGameData();
  app = mount(App, { target: document.getElementById("app")! });
}

export default app;
