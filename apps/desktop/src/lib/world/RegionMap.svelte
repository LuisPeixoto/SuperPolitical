<script lang="ts" generics="Layer extends LayerName">
  import type { LayerName } from "../engine/types.ts";
  import { i18n } from "../i18n/index.svelte.ts";
  import WorldMap from "../map/WorldMap.svelte";
  import { game } from "../stores/game.svelte.ts";
  import Chips from "../ui/Chips.svelte";
  import Panel from "../ui/Panel.svelte";
  import CountryPicker from "./CountryPicker.svelte";
  import LayerLegend from "./LayerLegend.svelte";

  /** One country in the light, with a number over each region. The left side of the screens of the society. */
  let {
    title,
    sub,
    country,
    layer,
    values,
    options = [],
    choose = "",
    onchange,
  }: {
    title: string;
    sub: string;
    country: number;
    layer: Layer;
    values: ReadonlyMap<number, string>;
    options?: readonly { value: Layer; label: string }[];
    choose?: string;
    onchange?: (layer: Layer) => void;
  } = $props();
  let limits = $state<number[]>([]);
</script>

<div class="stage">
  <WorldMap
    label={i18n.m.world.map}
    {layer}
    {values}
    only={country}
    selected={{ kind: "country", id: country }}
    focus={{ kind: "country", id: country }}
    onlimits={(found) => (limits = found)}
    onpick={(place) => {
      if (place.kind === "region") location.hash = `/region/${place.id}`;
      else if (place.kind === "country" && place.id !== country) game.country = place.id;
    }}
  />
  <div class="title">
    <Panel kind="float">
      <h1 class="t-title">{title}</h1>
      <span class="t-caption muted">{sub}</span>
      <CountryPicker />
    </Panel>
  </div>
  <div class="below">
    <Panel kind="float">
      {#if options.length > 1}
        <span class="t-caption muted">{choose}</span>
        <Chips label={choose} {options} value={layer} {onchange} />
      {/if}
      {#if options.length < 2}<LayerLegend {layer} {limits} />{/if}
    </Panel>
  </div>
</div>

<style>
  .stage {
    position: relative;
    width: 44%;
    flex: none;
    border-right: 1px solid var(--line);
  }

  .title {
    position: absolute;
    left: 20px;
    top: 18px;
  }

  .below {
    position: absolute;
    left: 20px;
    bottom: 16px;
    max-width: 330px;
  }

  @media (max-width: 1500px) {
    .stage {
      width: 36%;
    }
  }
</style>
