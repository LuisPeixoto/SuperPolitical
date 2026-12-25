<script lang="ts">
  import { i18n } from "$lib/i18n/index.svelte.ts";
  import { router } from "$lib/router.svelte.ts";
  import Shell from "$lib/shell/Shell.svelte";
  import type { Settings } from "$lib/stores/settings.svelte.ts";
  import Toaster from "$lib/ui/Toaster.svelte";
  import Home from "$lib/views/Home.svelte";
  import SettingsView from "$lib/views/SettingsView.svelte";
  import { parts, screenNames, type PartName } from "$lib/views/parts.ts";

  let { settings }: { settings: Settings } = $props();
  const m = $derived(i18n.m);
  const [area, second, third] = $derived(router.parts);
  const part = $derived(parts.find((name) => name === second) ?? "foundations");
  const demo = $derived(
    area === "gallery" && second === "screens" ? screenNames.find((name) => name === third) : undefined,
  );
  const gallery = $derived(area === "gallery");
  // Only the areas that exist are offered. The others arrive with their phases.
  const areas = $derived([
    { id: "gallery", label: m.gallery.short, icon: "works", href: "#/gallery/foundations" },
    { id: "settings", label: m.areas.settings, icon: "settings", href: "#/settings" },
  ]);
  const sections = $derived(
    gallery
      ? parts.map((name: PartName) => ({ label: m.gallery.parts[name], href: `#/gallery/${name}` }))
      : [{ label: m.settings.title, href: "#/settings" }],
  );

  function ready() {
    document.documentElement.dataset.ready = router.path;
  }
  const opened = (_: Element) => ready();
</script>

{#key router.path}
  {#if demo}
    {#await import("$lib/demo/Demo.svelte") then { default: Demo }}<div class="screen" {@attach opened}>
        <Demo screen={demo} />
      </div>{/await}
  {:else if gallery || area === "settings"}
    <Shell
      homeHref="#/"
      {areas}
      area={gallery ? "gallery" : "settings"}
      {sections}
      section={gallery ? `#/gallery/${part}` : "#/settings"}
    >
      {#if gallery}
        {#await import("$lib/views/Gallery.svelte") then { default: Gallery }}<div class="screen" {@attach opened}>
            <Gallery {part} />
          </div>{/await}
      {:else}
        <div class="screen" {@attach opened}><SettingsView {settings} /></div>
      {/if}
    </Shell>
  {:else}
    <div class="screen" {@attach opened}><Home /></div>
  {/if}
{/key}
<Toaster />

<style>
  .screen {
    height: 100%;
    width: 100%;
    min-width: 0;
    display: flex;
  }

  .screen > :global(main) {
    flex: 1;
  }

  .screen > :global(.shell) {
    flex: 1;
    min-width: 0;
  }
</style>
