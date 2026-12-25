<script lang="ts">
  import { i18n } from "../i18n/index.svelte.ts";
  import { game } from "../stores/game.svelte.ts";
  import Select from "../ui/Select.svelte";

  /** Which country the screen is about. The choice stays when the player goes to another screen. */
  const options = $derived(
    (game.info?.countries ?? [])
      .map((one, id) => ({ value: String(id), label: game.name(one) }))
      .sort((a, b) => a.label.localeCompare(b.label, i18n.language)),
  );
</script>

<Select
  label={i18n.m.nav.country}
  hideLabel
  {options}
  value={String(game.subject)}
  onchange={(id) => (game.country = Number(id))}
/>
