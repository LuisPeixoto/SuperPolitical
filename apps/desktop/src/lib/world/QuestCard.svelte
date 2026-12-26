<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { Quest } from "../engine/expansion.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import { aimText } from "./expansion.ts";

  /** How far the goals of the scenario of this game are. A game without a scenario has nothing here. */
  const m = $derived(i18n.m.expansion.editor);
  const f = $derived(format());
  let quest = $state.raw<Quest | null>(null);
  $effect(() => {
    void game.month;
    void ask("quest", {})
      .then((found) => (quest = found))
      .catch(() => (quest = null));
  });
</script>

{#if quest?.aims.length}
  <Card>
    <CardTitle title={fill(m.quest, { name: quest.name })} />
    {#each quest.aims as aim, at (at)}
      <ItemRow
        title={aimText(aim)}
        text={aim.done !== null
          ? fill(m.reached, { date: f.date(asDate(aim.done)) })
          : `${aim.years ? f.plural(m.lasts, aim.years) : m.once}, ${aim.holds ? f.plural(m.going, aim.months) : m.notYet.toLocaleLowerCase()}`}
        tag={aim.main ? m.main : m.extra}
        tone={aim.done !== null ? "positive" : aim.holds ? "you" : "warning"}
      />
    {/each}
  </Card>
{/if}
