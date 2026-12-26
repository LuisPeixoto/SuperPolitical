<script lang="ts">
  import type { LocalsDetails } from "../engine/government.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { power, said } from "../stores/power.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Slider from "../ui/Slider.svelte";
  import { parameterText } from "./power.ts";

  /** The rules a region or a city can change by itself. Moving one shows the new value; sending it starts the process. */
  let { data, mine, label, done }: { data: LocalsDetails; mine: boolean; label: string; done: string } = $props();
  let trying = $state<Record<number, number>>({});
  const waiting = (law: number) => power.office?.bills.find((bill) => bill.law === law);
</script>

<ul>
  {#each data.laws as { law, value } (law)}
    {const rule = $derived(power.law(law))}
    {const parameter = $derived(rule?.parameters[0])}
    {const now = $derived(trying[law] ?? value)}
    {#if rule && parameter}
      <li>
        <Slider
          label={said(rule.name)}
          value={now}
          min={parameter.least}
          max={parameter.most}
          step={parameter.step}
          disabled={!mine || waiting(law) !== undefined}
          text={now === value
            ? parameterText(parameter, value)
            : `${parameterText(parameter, now)}, ${fill(i18n.m.laws.today, { value: parameterText(parameter, value) })}`}
          oninput={(next) => (trying = { ...trying, [law]: next })}
        />
        {#if waiting(law)}
          <Button size="small" href="#/vote/{waiting(law)!.number}">{i18n.m.laws.follow}</Button>
        {:else if mine && now !== value}
          <Button
            size="small"
            variant="soft"
            busy={power.busy}
            onclick={async () => {
              const kind = rule.kinds[0]!;
              if (await power.act({ do: "propose", law, kind, values: [now] }, done)) trying = {};
            }}
          >
            {label}
          </Button>
        {/if}
      </li>
    {/if}
  {/each}
</ul>

<style>
  ul,
  li {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  ul {
    gap: var(--space-14);
  }

  li {
    align-items: stretch;
  }
</style>
