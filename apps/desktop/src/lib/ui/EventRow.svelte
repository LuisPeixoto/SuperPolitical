<script lang="ts">
  import Icon from "./Icon.svelte";
  import { tone as color, type Tone } from "./types.ts";

  /** Something that happened: the subject by its icon, how serious by its colour, where and when. Clicking opens its causes. */
  let {
    title,
    place,
    when,
    icon,
    tone,
    onopen,
  }: { title: string; place: string; when: string; icon: string; tone: Tone; onopen?: () => void } = $props();
</script>

<button type="button" onclick={onopen}>
  <span class="disc" style:background={color(tone)}><Icon name={icon} size={15} /></span>
  <span class="t-row title" {title}>{title}</span>
  <span class="t-caption muted">{place}</span>
  <span class="t-caption muted when">{when}</span>
</button>

<style>
  button {
    display: flex;
    align-items: center;
    gap: var(--space-12);
    width: 100%;
    min-height: var(--control-small);
    border: 0;
    border-top: 1px solid var(--line);
    background: none;
    padding: 0;
    text-align: left;
  }

  button:hover .title {
    text-decoration: underline;
    text-underline-offset: 3px;
  }

  .disc {
    width: 24px;
    height: 24px;
    flex: none;
    border-radius: var(--radius-pill);
    color: var(--bg);
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .title {
    flex: 1;
    min-width: 0;
    font-weight: 400;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .when {
    min-width: 46px;
    text-align: right;
  }
</style>
