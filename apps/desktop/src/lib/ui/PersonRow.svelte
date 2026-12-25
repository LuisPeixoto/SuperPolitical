<script lang="ts">
  import Portrait from "./Portrait.svelte";
  import { tone as color, type Tone } from "./types.ts";

  interface Props {
    person: string;
    name: string;
    role: string;
    note?: string;
    state?: string;
    tone?: Tone;
    size?: number;
    ring?: Tone;
  }
  let { person, name, role, note, state, tone, size = 48, ring }: Props = $props();
</script>

<div class="row">
  <Portrait {person} {name} {size} {ring} silent />
  <span class="words">
    <span class="head">
      <strong class="t-lead">{name}</strong>{#if state}<span class="t-detail state" style:color={color(tone, "muted")}>
          {state}
        </span>{/if}
    </span>
    <span class="t-caption muted">{role}</span>
    {#if note}<span class="t-detail body">{note}</span>{/if}
  </span>
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: var(--space-12);
    min-width: 0;
  }

  .words {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .head {
    display: flex;
    justify-content: space-between;
    gap: var(--space-8);
  }

  .state {
    white-space: nowrap;
  }
</style>
