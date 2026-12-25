<script lang="ts">
  import type { PlaceDetails } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { format } from "../stores/game.svelte.ts";
  import KeyValues from "../ui/KeyValues.svelte";
  import Meter from "../ui/Meter.svelte";
  import type { Tone } from "../ui/types.ts";

  /** How life is in a place: what reaches the houses and what comes out of it (SOC-01, SOC-13, INF-04). */
  let { details }: { details: PlaceDetails } = $props();
  const f = $derived(format());
  const names = $derived(i18n.m.society.names);
  const one = $derived(details.social);
  const grade = (value: number): Tone => (value > 75 ? "positive" : value > 50 ? "warning" : "critical");
</script>

<div class="offers">
  {#each one.offers as value, at (at)}
    <Meter small label={i18n.m.lists.services[at]!} {value} text={f.number(value)} tone={grade(value)} />
  {/each}
</div>
<KeyValues
  height={34}
  rows={[
    { label: i18n.m.world.layer.mood, value: f.percent(one.content), tone: one.content < 38 ? "critical" : "ink" },
    { label: names.life, value: fill(i18n.m.units.years, { value: f.number(one.life, 1) }) },
    { label: names.babies, value: fill(i18n.m.units.perThousand, { value: f.number(one.babies, 1) }) },
    { label: names.poverty, value: f.percent(one.poverty, 1) },
    { label: names.inequality, value: f.number(one.inequality / 100, 2) },
    { label: names.literacy, value: f.percent(one.literacy, 1) },
    { label: names.schooling, value: f.percent(one.schooling, 1) },
    { label: names.hunger, value: f.percent(one.hunger, 1) },
    { label: names.mobility, value: fill(i18n.m.units.ofHundred, { value: f.number(one.mobility / 10) }) },
  ]}
/>

<style>
  .offers {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
    gap: var(--space-10) var(--space-20);
  }
</style>
