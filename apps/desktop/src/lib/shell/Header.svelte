<script lang="ts">
  import type { Snippet } from "svelte";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Sparkline from "../charts/Sparkline.svelte";
  import Button from "../ui/Button.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import Segmented from "../ui/Segmented.svelte";
  import Symbol from "../ui/Symbol.svelte";
  import { tone } from "../ui/types.ts";
  import type { HeaderFigure } from "./types.ts";

  interface Props {
    homeHref: string;
    player?: { person: string; name: string; role: string };
    figures?: readonly HeaderFigure[];
    date?: { day: string; time: string };
    speed?: string;
    onspeed?: (speed: string) => void;
    onadvance?: () => void;
    /** What the main button says, when it is not one day. */
    advanceLabel?: string;
    advancing?: boolean;
    extra?: Snippet;
  }
  let {
    homeHref,
    player,
    figures = [],
    date,
    speed,
    onspeed,
    onadvance,
    advanceLabel,
    advancing = false,
    extra,
  }: Props = $props();
  const speeds = $derived([
    { value: "0", text: "II", label: i18n.m.shell.pause },
    { value: "1", text: "1×", label: i18n.m.shell.normal },
    { value: "3", text: "3×", label: i18n.m.shell.fast },
    { value: "5", text: "5×", label: i18n.m.shell.fastest },
  ]);
</script>

<header>
  <div class="who">
    <a href={homeHref} aria-label={i18n.m.shell.home}><Symbol size={46} /></a>
    {#if player}
      <span class="rule"></span>
      <span class="player">
        <Portrait person={player.person} name={player.name} size={46} ring="you" silent />
        <span class="words">
          <strong class="t-lead">{player.name}</strong><span class="t-caption muted">{player.role}</span>
        </span>
      </span>
    {:else}
      <strong class="t-card-title">{i18n.m.app.name}</strong>
    {/if}
  </div>
  {#if figures.length}
    <ul>
      {#each figures as figure (figure.label)}
        <li class={{ extra: !figure.essential }}>
          <svelte:element
            this={figure.href ? "a" : "span"}
            class="words"
            href={figure.href}
            title={figure.href ? fill(i18n.m.nav.openNumber, { name: figure.label }) : undefined}
          >
            <span class="t-caption muted">{figure.label}</span>
            <span class="line numbers">
              <strong class="t-card-title-small">{figure.value}</strong><span
                class="t-caption"
                style:color={tone(figure.tone)}
              >
                {figure.change ?? ""}
              </span>
            </span>
          </svelte:element>
          <span class="trend"><Sparkline values={figure.trend} tone={figure.tone} /></span>
        </li>
      {/each}
    </ul>
  {/if}
  {#if date}
    <div class="time">
      <span class="words end">
        <strong class="t-control-large heavy numbers">{date.day}</strong><span class="t-caption muted numbers">
          {date.time}
        </span>
      </span>
      {#if speed}<Segmented label={i18n.m.shell.speed} options={speeds} value={speed} onchange={onspeed} />{/if}
      {#if onadvance}<Button variant="primary" onclick={onadvance} busy={advancing}>
          {advanceLabel ?? i18n.m.shell.advance}
        </Button>{/if}
      {@render extra?.()}
    </div>
  {/if}
</header>

<style>
  header {
    height: var(--header);
    flex: none;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 var(--space-20);
    background: var(--panel);
    border-bottom: 1px solid var(--line);
  }

  .who {
    display: flex;
    align-items: center;
    gap: var(--space-18);
    min-width: 330px;
    flex: none;
  }

  .who a {
    border-radius: var(--radius-pill);
  }

  .player {
    display: flex;
    align-items: center;
    gap: var(--space-12);
  }

  .rule {
    width: 1px;
    height: 36px;
    background: var(--line);
  }

  a.words {
    color: inherit;
    text-decoration: none;
  }

  a.words:hover strong {
    text-decoration: underline;
    text-underline-offset: 3px;
  }

  .words {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    white-space: nowrap;
  }

  ul {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-10);
    padding: 0 var(--space-16);
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-14);
  }

  .line {
    display: flex;
    align-items: baseline;
    gap: var(--space-6);
  }

  .time {
    flex: none;
    display: flex;
    align-items: center;
    gap: var(--space-16);
  }

  .end {
    text-align: right;
  }

  .heavy {
    font-weight: 800;
  }

  @media (max-width: 1840px) {
    .trend {
      display: none;
    }
  }

  @media (max-width: 1540px) {
    .extra {
      display: none;
    }

    ul {
      justify-content: space-evenly;
      padding: 0 var(--space-10);
    }

    .who {
      min-width: 0;
    }
  }
</style>
