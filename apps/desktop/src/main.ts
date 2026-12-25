import { mount } from "svelte";
import App from "./App.svelte";
import "./app.css";
import { backend } from "./lib/backend.ts";
import { selfCheck } from "./lib/self-check.ts";
import { Settings } from "./lib/stores/settings.svelte.ts";
import { views } from "./lib/views/list.ts";

const settings = new Settings(backend);
await settings.load();
mount(App, { target: document.getElementById("app")!, props: { settings } });

if (await backend.selfCheckWanted()) await selfCheck(backend, views);
