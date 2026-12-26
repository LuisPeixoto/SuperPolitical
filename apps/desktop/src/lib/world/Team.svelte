<script lang="ts">
  import type { MinistryInfo } from "../engine/government.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { bodyName, power } from "../stores/power.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import Rows from "../ui/Rows.svelte";
  import { markTone } from "./power.ts";
  import { portrait, profession } from "./text.ts";

  /** Who works with a mayor or a governor, and how to change them. */
  let { team }: { team: MinistryInfo[] } = $props();
  const m = $derived(i18n.m.ministries);
  let asking = $state<number | null>(null);
</script>

<Rows items={team} padding={8}>
  {#snippet row(post)}
    <div class="post">
      <PersonRow
        person={portrait(post.minister)}
        name={post.minister.name}
        role={bodyName(post.body)}
        state={String(post.record)}
        tone={markTone(post.record)}
        size={44}
      />
      <Button
        size="small"
        busy={power.busy}
        onclick={async () => {
          if (await power.act({ do: "search", body: post.body })) asking = post.body;
        }}
      >
        {m.replace}
      </Button>
    </div>
  {/snippet}
</Rows>
<Dialog open={asking !== null} title={fill(m.searching, { body: bodyName(asking) })} onclose={() => (asking = null)}>
  <Rows items={(power.office?.shortlist ?? []).filter((one) => one.body === asking)} padding={8}>
    {#snippet row(one)}
      <div class="post">
        <PersonRow
          person={portrait(one.person)}
          name={one.person.name}
          role={profession(one.person, { profession: one.profession } as never)}
          state={String(one.skill)}
          tone={markTone(one.skill)}
          size={44}
        />
        <Button
          size="small"
          variant="soft"
          busy={power.busy}
          onclick={async () => {
            const done = fill(m.chosen, { name: one.person.name });
            if (await power.act({ do: "appoint", body: one.body, person: one.person.id }, done)) asking = null;
          }}
        >
          {m.choose}
        </Button>
      </div>
    {/snippet}
  </Rows>
  {#snippet actions()}<Button onclick={() => (asking = null)}>{m.keep}</Button>{/snippet}
</Dialog>

<style>
  .post {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-10);
  }
</style>
