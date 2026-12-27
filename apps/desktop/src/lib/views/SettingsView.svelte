<script lang="ts">
  import { tick } from "svelte";
  import { fill, i18n, languages } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { game } from "../stores/game.svelte.ts";
  import { canSpeak } from "../world/voice.ts";
  import {
    defaults,
    palettes,
    readings,
    steps,
    stopNames,
    textSizes,
    type Settings,
  } from "../stores/settings.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Chips from "../ui/Chips.svelte";
  import ErrorState from "../ui/ErrorState.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import { pad } from "../ui/pad.svelte.ts";
  import PalettePreview from "../ui/PalettePreview.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Select from "../ui/Select.svelte";
  import Slider from "../ui/Slider.svelte";
  import { music } from "../music/index.svelte.ts";
  import Switch from "../ui/Switch.svelte";
  import TextField from "../ui/TextField.svelte";
  import { toasts } from "../ui/toasts.svelte.ts";
  import { version } from "../version.ts";

  let { settings }: { settings: Settings } = $props();
  const m = $derived(i18n.m.settings);
  const w = $derived(i18n.m.horizon.writer);
  const sound = $derived(i18n.m.immersion.music);
  const screen = $derived(i18n.m.play.screen);
  const ways = $derived(i18n.m.ways.reading);
  const choices = $derived(settings.choices);

  async function arrows(event: KeyboardEvent) {
    const step = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[event.key];
    if (!step) return;
    event.preventDefault();
    const at = palettes.indexOf(choices.palette);
    const group = event.currentTarget as HTMLElement;
    void settings.change({ palette: palettes[(at + step + palettes.length) % palettes.length]! });
    await tick();
    group.querySelector<HTMLElement>("[aria-checked=true]")?.focus();
  }
</script>

<Board>
  <ScreenTitle title={m.title} sub={m.sub} />
  {#if settings.problem === "load"}<ErrorState title={m.loadFailed} text={m.saved} />{/if}
  {#if settings.problem === "save"}<ErrorState
      title={m.saveFailed}
      text={m.saved}
      onretry={() => settings.change({})}
    />{/if}
  <div class="grid">
    <Card>
      <CardTitle title={m.game} />
      <span class="t-row plain">{m.advanceBy}</span>
      <Chips
        label={m.advanceBy}
        options={steps.map((value) => ({ value, label: m.units[value] }))}
        value={choices.advanceBy}
        onchange={(advanceBy) => settings.change({ advanceBy })}
      />
      <span class="t-row plain">{m.writer}</span>
      <Chips
        label={m.writer}
        options={(["none", "local"] as const).map((value, at) => ({ value, label: w.options[at]! }))}
        value={choices.writer}
        onchange={(writer) => settings.change({ writer })}
      />
      <p class="t-detail body">{choices.writer === "none" ? m.writerText : w.hint}</p>
      {#if choices.writer === "local"}
        <TextField
          label={w.address}
          value={choices.writerAddress}
          maxlength={60}
          oninput={(writerAddress) => settings.change({ writerAddress })}
        />
        <TextField
          label={w.model}
          value={choices.writerModel}
          maxlength={80}
          oninput={(writerModel) => settings.change({ writerModel })}
        />
      {/if}
    </Card>
    <Card>
      <CardTitle title={m.stopWhen} />
      {#each stopNames as name (name)}
        <Switch
          label={m.stops[name]}
          checked={choices.stops[name]}
          onchange={(on) => settings.change({ stops: { ...choices.stops, [name]: on } })}
        />
      {/each}
      <Switch
        label={m.onlyMine}
        hint={m.onlyMineHint}
        checked={choices.stopsHere}
        onchange={(stopsHere) => settings.change({ stopsHere })}
      />
    </Card>
    <Card>
      <CardTitle title={m.reading} />
      <Chips
        label={ways.title}
        options={readings.map((value, at) => ({ value, label: ways.all[at]! }))}
        value={choices.reading}
        onchange={(reading) => settings.change({ reading })}
      />
      <p class="t-detail body">{ways.texts[readings.indexOf(choices.reading)]}</p>
      <Slider
        label={m.textSize}
        value={choices.textSize}
        text="{choices.textSize}%"
        {...textSizes}
        oninput={(textSize) => settings.change({ textSize })}
      />
      <span class="t-row plain" id="palette-label">{m.colors}</span>
      <div class="palettes" role="radiogroup" tabindex="-1" aria-labelledby="palette-label" onkeydown={arrows}>
        {#each palettes as palette (palette)}<PalettePreview
            {palette}
            label={m.palettes[palette]}
            chosen={choices.palette === palette}
            onchoose={() => settings.change({ palette })}
          />{/each}
      </div>
      <Switch
        label={m.motion}
        hint={m.motionHint}
        checked={choices.reduceMotion}
        onchange={(reduceMotion) => settings.change({ reduceMotion })}
      />
      {#if canSpeak()}
        <Switch
          label={i18n.m.play.voice.title}
          hint={i18n.m.play.voice.hint}
          checked={choices.voice}
          onchange={(voice) => settings.change({ voice })}
        />
      {/if}
      <Switch
        label={i18n.m.play.exact.title}
        hint={i18n.m.play.exact.hint}
        checked={choices.exact}
        onchange={(exact) => settings.change({ exact })}
      />
    </Card>
    <Card>
      <CardTitle title={m.general} />
      <Select
        label={m.language}
        options={languages.map((value) => ({ value, label: m.languages[value] }))}
        value={choices.language}
        onchange={(language) => settings.change({ language })}
      />
      <p class="t-caption muted">{m.languageHint}</p>
      <Switch
        label={sound.label}
        hint={music.missing ? sound.missing : sound.text}
        checked={choices.music}
        onchange={(on) => settings.change({ music: on })}
      />
      <Switch
        label={ways.places}
        hint={ways.placesHint}
        checked={choices.places}
        onchange={(places) => settings.change({ places })}
      />
      <span class="t-row plain">{ways.pad}</span>
      <p class="t-caption muted">{pad.found ? ways.padFound : ways.padHint}</p>
    </Card>
    <Card>
      <CardTitle title={screen.title} />
      <Switch
        label={screen.full}
        hint={screen.fullHint}
        checked={choices.fullscreen}
        onchange={async (on) => {
          if (!(await settings.fullscreen(on))) toasts.show(screen.fullFailed, { tone: "warning" });
        }}
      />
    </Card>
    <Card>
      <CardTitle title={m.privacy} />
      <p class="t-row plain body">{m.privacyText}</p>
    </Card>
    <Card>
      <CardTitle title={m.credits} />
      <div>
        <KeyValues
          rows={[
            { label: m.creditFont, value: "Schibsted Grotesk, OFL 1.1" },
            { label: m.creditMap, value: m.publicDomain },
            { label: m.creditPlaces, value: "GeoNames, CC BY 4.0" },
            { label: m.creditFigures, value: "World Bank, CC BY 4.0" },
            { label: m.creditBrazil, value: "IBGE" },
            { label: m.creditPeople, value: m.fictional },
          ]}
        />
      </div>
    </Card>
  </div>
  <footer>
    <span class="t-base muted">{m.saved} {fill(m.version, { version })}.</span>
    <span class="buttons">
      <Button onclick={() => settings.change({ ...defaults })}>{m.defaults}</Button>
      {#if game.open}<Button href="#/">{m.leave}</Button>{/if}
    </span>
  </footer>
</Board>

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(420px, 1fr));
    gap: var(--gap-cards);
    max-width: 1240px;
  }

  .plain {
    font-weight: 400;
    line-height: 1.45;
  }

  .palettes {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--space-8);
  }

  .buttons {
    display: flex;
    gap: var(--space-10);
  }

  footer {
    max-width: 1240px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: var(--space-14);
  }
</style>
