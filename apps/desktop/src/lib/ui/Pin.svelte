<script lang="ts">
  import Icon from "./Icon.svelte";
  import { tone as color, type Tone } from "./types.ts";

  /** Something that is happening at a place of the map. Its tip touches the point given by `x` and `y`. */
  let {
    x,
    y,
    icon,
    tone,
    label,
    onopen,
  }: { x: number; y: number; icon: string; tone: Tone; label: string; onopen?: () => void } = $props();
</script>

<button
  type="button"
  style:left="{x}px"
  style:top="{y}px"
  style:--pin={color(tone)}
  aria-label={label}
  title={label}
  onclick={onopen}
>
  <span class="disc"><Icon name={icon} size={18} /></span>
</button>

<style>
  button {
    position: absolute;
    transform: translate(-50%, -100%);
    border: 0;
    background: none;
    padding: 0 0 var(--space-8);
  }

  button::after {
    content: "";
    position: absolute;
    left: 50%;
    bottom: 0;
    translate: -50% 0;
    border: 7px solid transparent;
    border-top: 12px solid var(--pin);
    border-bottom: 0;
  }

  .disc {
    width: 28px;
    height: 28px;
    border-radius: var(--radius-pill);
    background: var(--pin);
    color: var(--bg);
    display: flex;
    align-items: center;
    justify-content: center;
  }

  button:hover .disc {
    outline: 2px solid var(--ink);
  }
</style>
