<script lang="ts">
  import Shell from "../shell/Shell.svelte";
  import Companies from "./Companies.svelte";
  import FloorVote from "./FloorVote.svelte";
  import Laws from "./Laws.svelte";
  import Profile from "./Profile.svelte";
  import SettingsScreen from "./SettingsScreen.svelte";
  import World from "./World.svelte";
  import { areas, date, figures, frames, player, route, type ScreenName } from "./data.ts";

  /** Six screens of the reference, rebuilt only with the kit and the same sample data, to be compared with their pictures. */
  let { screen }: { screen: ScreenName } = $props();
  const views = {
    world: World,
    laws: Laws,
    "floor-vote": FloorVote,
    companies: Companies,
    profile: Profile,
    settings: SettingsScreen,
  };
  const View = $derived(views[screen]);
  let speed = $state("1");
</script>

<Shell
  homeHref="#/"
  {player}
  {figures}
  {date}
  {speed}
  onspeed={(value) => (speed = value)}
  onadvance={() => {}}
  {areas}
  area={frames[screen].area}
  sections={frames[screen].sections}
  section={`#${route(screen)}`}
  searchHref="#/gallery/screens"
>
  <View />
</Shell>
