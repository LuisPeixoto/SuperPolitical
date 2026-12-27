<script lang="ts">
  import { i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import type { Section } from "../shell/types.ts";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Icon from "../ui/Icon.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";

  /** Everything that anybody can look up, for the screens that are not of this office. */
  let { groups }: { groups: { label: string; icon: string; sections: Section[] }[] } = $props();
  const m = $derived(i18n.m.circle.menu);
</script>

<Board>
  <ScreenTitle title={m.title} sub={m.text} />
  <div class="grid">
    {#each groups as group (group.label)}
      <Card>
        <CardTitle title={group.label}><Icon name={group.icon} size={22} /></CardTitle>
        <ul>
          {#each group.sections as one (one.href)}
            <li><a class="t-lead" href={one.href}>{one.label}</a></li>
          {/each}
        </ul>
      </Card>
    {/each}
  </div>
</Board>

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
    gap: var(--gap-cards);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  a {
    display: block;
    padding: var(--space-10) 0;
    border-top: 1px solid var(--line);
    text-decoration: none;
    font-weight: 400;
  }

  a:hover {
    text-decoration: underline;
  }
</style>
