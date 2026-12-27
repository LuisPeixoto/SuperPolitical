<script lang="ts">
  import type { EventInfo } from "../engine/types.ts";
  import { game } from "../stores/game.svelte.ts";
  import EventRow from "../ui/EventRow.svelte";
  import { story } from "./news.ts";
  import { ago } from "./text.ts";

  /** Things that happened, the newest first. Each one opens the story, with its causes. */
  /** `short`: without the place, which the title already says, for narrow columns. */
  let { events, short = false }: { events: readonly EventInfo[]; short?: boolean } = $props();
</script>

<div class="list">
  {#each events as event (event.id)}
    {const told = $derived(story(event))}
    <div class="row">
      <EventRow
        title={told.title}
        place={event.place && !short ? game.name(event.place) : ""}
        when={ago(event.day)}
        icon={told.icon}
        tone={told.tone}
        onopen={() => (location.hash = `/news/${event.id}`)}
      />
    </div>
  {/each}
</div>

<style>
  .list {
    min-height: 0;
    overflow: hidden auto;
  }

  /* What just happened slides in; what was already there does not move. */
  .row {
    animation: happen var(--motion-slow) var(--easing) backwards;
  }

  @keyframes happen {
    from {
      opacity: 0;
      transform: translateX(-8px);
    }
  }
</style>
