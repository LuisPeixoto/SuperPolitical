<script lang="ts" generics="Name extends CountryQuestion">
  import type { Snippet } from "svelte";
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import type { Answers, CountryQuestion } from "../engine/types.ts";
  import { i18n } from "../i18n/index.svelte.ts";
  import { game } from "../stores/game.svelte.ts";
  import { power } from "../stores/power.svelte.ts";
  import EmptyState from "../ui/EmptyState.svelte";
  import Loading from "../ui/Loading.svelte";
  import CountryPicker from "./CountryPicker.svelte";

  /** A screen about one country: it asks the engine, follows the months, and says so when the country has no economy. */
  let { question, children }: { question: Name; children: Snippet<[Answers[Name]]> } = $props();
  let data = $state.raw<{ country: number; answer: Answers[Name] } | null>(null);
  let empty = $state<number | null>(null);
  const country = $derived(game.subject);
  const followCountry = follow<{ country: number; answer: Answers[Name] }>(
    (found) => ([data, empty] = [found, null]),
    () => (empty = country),
  );
  $effect(() => {
    void [game.month, power.changed];
    const [asked, name] = [country, question];
    followCountry(`${name} ${asked}`, async () => ({
      country: asked,
      answer: (await ask(name, { country: asked } as never)) as Answers[Name],
    }));
  });
</script>

{#if empty === country}
  <div class="alone">
    <EmptyState title={i18n.m.nav.noEconomy} text={i18n.m.nav.noEconomyText} icon="world"><CountryPicker /></EmptyState>
  </div>
{:else if data?.country === country}
  {@render children(data.answer)}
{:else}
  <div class="alone">
    <h1 class="hidden-text">{i18n.m.ui.loading}, {game.countryName(country)}</h1>
    <Loading lines={8} />
  </div>
{/if}

<style>
  .alone {
    flex: 1;
    padding: var(--page-padding);
  }
</style>
