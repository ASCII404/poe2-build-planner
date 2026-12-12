import { mount } from "svelte";
import App from "./App.svelte";
import "./app.css";

import { initGameData } from "./lib/gameData";

// Know where game data comes from before anything loads it.
await initGameData();
const app = mount(App, { target: document.getElementById("app")! });

export default app;
