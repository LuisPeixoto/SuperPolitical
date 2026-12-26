<script lang="ts">
  import type { ChatInfo } from "../engine/institutions.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { format } from "../stores/game.svelte.ts";
  import { institutions } from "../stores/institutions.svelte.ts";
  import Button from "../ui/Button.svelte";
  import { tone } from "../ui/types.ts";
  import { wordsOf } from "./institutions.ts";

  /** Something a stranger wrote. Who has an account can answer. */
  let {
    chat,
    reacted = [],
    can = false,
  }: { chat: ChatInfo; reacted?: readonly [number, number][]; can?: boolean } = $props();
  const m = $derived(i18n.m.institutions.network);
  const f = $derived(format());
  const handle = $derived(`${institutions.rules?.handles[chat.handle] ?? ""}${chat.digits}`);
  const shade = $derived(chat.mood > 24 ? "positive" : chat.mood < -24 ? "critical" : "muted");
  const when = $derived(
    chat.hours < 24 ? f.plural(m.hours, chat.hours) : f.plural(m.days, Math.floor(chat.hours / 24)),
  );
  const did = (how: number) => reacted.some(([post, other]) => post === chat.key && other === how);
</script>

<article>
  <span class="dot" style:background={tone(shade)} aria-hidden="true"></span>
  <div>
    <p class="t-caption muted">
      <strong class="t-row">@{handle}</strong>
      {i18n.m.lists.groups[chat.crowd]}, {when}
    </p>
    <p class="t-base">{wordsOf(chat)}</p>
    {#if can}
      <span class="acts">
        {#each m.acts as label, how (how)}
          <Button
            size="small"
            disabled={did(how)}
            onclick={() => institutions.do({ watch: "react", post: chat.key, how })}
          >
            {label}
          </Button>
        {/each}
      </span>
    {/if}
    <p class="t-caption muted numbers">
      {fill(m.replies, { count: f.compact(chat.replies) })}, {fill(i18n.m.institutions.media.shares, {
        count: f.compact(chat.shares),
      })}, {fill(m.likes, { count: f.compact(chat.likes) })}
    </p>
  </div>
</article>

<style>
  article {
    display: flex;
    gap: var(--space-12);
    border-top: 1px solid var(--line);
    padding: var(--space-12) 0;
  }

  article > div {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
  }

  .dot {
    flex: none;
    width: 10px;
    height: 10px;
    margin-top: var(--space-5);
    border-radius: var(--radius-pill);
  }

  .acts {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-8);
  }
</style>
