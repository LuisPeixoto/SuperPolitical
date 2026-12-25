import { mount } from "svelte";
import App from "./App.svelte";
import "./app.css";
import { backend } from "./lib/backend.ts";
import { selfCheck } from "./lib/self-check.ts";
import { Settings } from "./lib/stores/settings.svelte.ts";
import { game } from "./lib/stores/game.svelte.ts";
import { views } from "./lib/views/list.ts";

const settings = new Settings(backend);
await settings.load();
await game.start();
mount(App, { target: document.getElementById("app")!, props: { settings } });

const years = await backend.selfCheckWanted();
if (years) await selfCheck(backend, views, years);
