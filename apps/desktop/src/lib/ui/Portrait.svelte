<script lang="ts">
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { facePicture } from "./face.ts";
  import { portraits } from "./portraits.ts";
  import { tone as color, type Tone } from "./types.ts";

  /** The face of a person. `person` is what `faceKey` gives for someone of the world, or the name of a file of the design. Someone without a picture yet gets the symbol of a seat, never a blank. */
  interface Props {
    person: string;
    name: string;
    shape?: "face" | "photo";
    size?: number;
    height?: number;
    ring?: Tone;
    /** When the name is written right beside it, the picture is silent for screen readers. */
    silent?: boolean;
  }
  let { person, name, shape = "face", size = 48, height, ring, silent = false }: Props = $props();
  const src = $derived(
    facePicture(person, Math.max(size, height ?? 0)) ?? portraits(person, shape, Math.max(size, height ?? 0)),
  );
  let failed = $state(false);
  const alt = $derived(silent ? "" : fill(i18n.m.ui.portraitOf, { name }));
</script>

<span
  class={["portrait", shape]}
  style:width={shape === "photo" && !size ? "100%" : `${size}px`}
  style:height="{height ?? size}px"
  style:border-color={ring && color(ring)}
  style:border-width={ring ? (size > 70 ? "3px" : "2px") : "0"}
>
  {#if src && !failed}
    <img {src} {alt} onerror={() => (failed = true)} draggable="false" />
  {:else}
    <svg
      viewBox="0 0 100 100"
      role="img"
      aria-label={alt || undefined}
      aria-hidden={alt ? undefined : true}
      fill="none"
      stroke-width="9"
    >
      <circle cx="50" cy="36" r="14" fill="currentColor" />
      <path d="M24 82a26 26 0 0 1 52 0M39 82a11 11 0 0 1 22 0" stroke="currentColor" />
    </svg>
  {/if}
</span>

<style>
  .portrait {
    display: block;
    flex: none;
    max-width: 100%;
    overflow: hidden;
    border: 0 solid transparent;
    background: var(--raised);
    color: var(--positive);
  }

  .face {
    border-radius: var(--radius-pill);
  }

  .photo {
    border-radius: var(--radius-tile);
  }

  img,
  svg {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: 50% 22%;
  }
</style>
