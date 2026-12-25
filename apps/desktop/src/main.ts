import { mount } from "svelte";
import App from "./App.svelte";
import "./app.css";
import { backend } from "./lib/backend.ts";
import { router } from "./lib/router.svelte.ts";
import { selfCheck, type View } from "./lib/self-check.ts";
import { Settings } from "./lib/stores/settings.svelte.ts";

const sizes = [
  [1280, 720],
  [1920, 1080],
] as const;
const views: View[] = [{ route: "/", sizes }];

const settings = new Settings(backend);
await settings.load();
mount(App, { target: document.getElementById("app")! });
document.documentElement.dataset.ready = router.path;

if (await backend.selfCheckWanted()) await selfCheck(backend, views);
