<script lang="ts">
  import relief from "$design/map/base-brazil.jpg";
  import BarChart from "../charts/BarChart.svelte";
  import Hemicycle from "../charts/Hemicycle.svelte";
  import IdeologyMap from "../charts/IdeologyMap.svelte";
  import LineChart from "../charts/LineChart.svelte";
  import Network from "../charts/Network.svelte";
  import Pyramid from "../charts/Pyramid.svelte";
  import Radar from "../charts/Radar.svelte";
  import Ring from "../charts/Ring.svelte";
  import Scatter from "../charts/Scatter.svelte";
  import Sparkline from "../charts/Sparkline.svelte";
  import TechTree from "../charts/TechTree.svelte";
  import Treemap from "../charts/Treemap.svelte";
  import { sample } from "../demo/samples.ts";
  import { screens, route } from "../demo/data.ts";
  import { i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { faceColors, colorNames, scaleSteps, textRoles, type ScaleName } from "../tokens.ts";
  import Button from "../ui/Button.svelte";
  import CauseChain from "../ui/CauseChain.svelte";
  import ChipSet from "../ui/ChipSet.svelte";
  import Chips from "../ui/Chips.svelte";
  import ChoiceCard from "../ui/ChoiceCard.svelte";
  import DecisionCard from "../ui/DecisionCard.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import ErrorState from "../ui/ErrorState.svelte";
  import EventRow from "../ui/EventRow.svelte";
  import Figure from "../ui/Figure.svelte";
  import Icon from "../ui/Icon.svelte";
  import IconButton from "../ui/IconButton.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import LayerBar from "../ui/LayerBar.svelte";
  import Legend from "../ui/Legend.svelte";
  import Loading from "../ui/Loading.svelte";
  import Menu from "../ui/Menu.svelte";
  import Message from "../ui/Message.svelte";
  import Meter from "../ui/Meter.svelte";
  import OriginTag from "../ui/OriginTag.svelte";
  import Panel from "../ui/Panel.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import Pin from "../ui/Pin.svelte";
  import PlaceLabel from "../ui/PlaceLabel.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import PortraitCard from "../ui/PortraitCard.svelte";
  import Rows from "../ui/Rows.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import SearchField from "../ui/SearchField.svelte";
  import Segmented from "../ui/Segmented.svelte";
  import SegmentedBar from "../ui/SegmentedBar.svelte";
  import Select from "../ui/Select.svelte";
  import Slider from "../ui/Slider.svelte";
  import StaleNote from "../ui/StaleNote.svelte";
  import Stepper from "../ui/Stepper.svelte";
  import Steps from "../ui/Steps.svelte";
  import Switch from "../ui/Switch.svelte";
  import Symbol from "../ui/Symbol.svelte";
  import Swatches from "../ui/Swatches.svelte";
  import Table from "../ui/Table.svelte";
  import Tag from "../ui/Tag.svelte";
  import TextField from "../ui/TextField.svelte";
  import Timeline from "../ui/Timeline.svelte";
  import Toaster from "../ui/Toaster.svelte";
  import Tooltip from "../ui/Tooltip.svelte";
  import { faceKey } from "../ui/face.ts";
  import { iconNames } from "../ui/icons.ts";
  import { people } from "../ui/portraits.ts";
  import { toasts } from "../ui/toasts.svelte.ts";
  import Sample from "./Sample.svelte";
  import type { PartName } from "./parts.ts";

  /** Every part of the design system in every state. The tests photograph it, and it is the first thing a contributor opens. */
  let { part }: { part: PartName } = $props();
  const m = $derived(i18n.m);
  const s = sample;
  let chip = $state("a");
  let chips = $state<string[]>(["a", "c"]);
  let speed = $state("1");
  let text = $state<string>(s.city);
  let search = $state("");
  let choice = $state("a");
  let amount = $state(62);
  let step = $state(14);
  let on = $state(true);
  let answer = $state(0);
  let skin = $state(2);
  let dialog = $state<"dialog" | "sheet" | null>(null);
  let layers = $state<string[]>(["diplomacy"]);
  const scales = Object.entries(scaleSteps) as [ScaleName, number][];
</script>

<Board>
  <ScreenTitle title={m.gallery.parts[part]} sub={m.gallery.sub}>
    <Tag text={m.gallery.sample} tone="warning" /><Switch
      label={m.gallery.stretch}
      checked={i18n.stretched}
      onchange={(value) => (i18n.stretched = value)}
    />
  </ScreenTitle>
  <div class="grid">
    {#if part === "foundations"}
      <Sample name="tokens.color" wide>
        <ul class="swatches">
          {#each colorNames as name (name)}<li>
              <span class="swatch" style:background="var(--{name})"></span><span class="t-caption">{name}</span>
            </li>{/each}
        </ul>
      </Sample>
      <Sample name="tokens.scale">
        {#each scales as [name, count] (name)}<div class="line">
            <span class="t-caption scale-name">{name}</span>{#each { length: count } as _, i}<span
                class="step"
                style:background="var(--scale-{name}-{i + 1})"
              ></span>{/each}
          </div>{/each}
      </Sample>
      <Sample name="Symbol">
        <div class="line">
          <Symbol size={130} /><Symbol size={64} /><Symbol size={32} /><Symbol size={24} /><span class="accent">
            <Symbol size={64} on="accent" />
          </span>
        </div>
      </Sample>
      <Sample name="tokens.text" wide>
        <div class="roles">
          {#each textRoles as role (role)}<div>
              <span class="t-caption muted">{role}</span><span class="t-{role} numbers">{s.phrase}</span>
            </div>{/each}
        </div>
      </Sample>
      <Sample name="Icon" wide>
        <ul class="icons">
          {#each iconNames as name (name)}<li>
              <Icon {name} size={26} /><Icon {name} size={26} current /><span class="t-caption muted">{name}</span>
            </li>{/each}
        </ul>
      </Sample>
    {:else if part === "actions"}
      <Sample name="Button" wide>
        <div class="line">
          <Button variant="primary">{s.advance}</Button><Button>{s.pause}</Button><Button icon="laws">
            {s.law}
          </Button><Button variant="quiet">{s.later}</Button><Button variant="danger">{s.break}</Button><Button
            disabled
          >
            {s.unavailable}
          </Button><Button variant="primary" busy>{s.sending}</Button>
        </div>
        <div class="line">
          <Button size="small">{s.small}</Button><Button>{s.normal}</Button><Button size="large">
            {s.large}
          </Button><Button variant="primary" size="hero">{s.start}</Button><Button href="#/gallery/actions">
            {s.link}
          </Button>
        </div>
      </Sample>
      <Sample name="Chips">
        <Chips label={s.vote} value={chip} onchange={(value) => (chip = value)} options={s.votes} /><Chips
          label={s.vote}
          value="a"
          options={s.votes}
          disabled
        />
      </Sample>
      <Sample name="ChipSet">
        <ChipSet label={s.vote} values={chips} onchange={(values) => (chips = values)} options={s.votes} />
      </Sample>
      <Sample name="Segmented">
        <div class="line">
          <Segmented label={m.shell.speed} value={speed} onchange={(value) => (speed = value)} options={s.speeds} />
        </div>
      </Sample>
      <Sample name="IconButton">
        <div class="line">
          <IconButton symbol="−" label={s.less} /><IconButton symbol="+" label={s.more} /><IconButton
            icon="search"
            label={m.shell.search}
          /><IconButton symbol="×" label={m.ui.close} disabled />
        </div>
      </Sample>
      <Sample name="Menu">
        <div class="line">
          <Menu label={s.actions} items={s.menu.map((item) => ({ ...item, run: () => toasts.show(item.label) }))} />
        </div>
      </Sample>
      <Sample name="Tooltip">
        <div class="line">
          <Tooltip text={s.tip}>
            {#snippet children(id)}<button type="button" class="plain t-base" aria-describedby={id}>
                {s.hover}
              </button>{/snippet}
          </Tooltip>
        </div>
      </Sample>
    {:else if part === "fields"}
      <Sample name="TextField">
        <TextField label={s.birthplace} bind:value={text} hint={s.hint} /><TextField
          label={s.birthplace}
          value=""
          placeholder={s.city}
          error={s.error}
        /><TextField label={s.birthplace} value={s.city} disabled />
      </Sample>
      <Sample name="TextField, lines"><TextField label={s.story} value={s.long} lines={4} /></Sample>
      <Sample name="SearchField">
        <SearchField label={s.find} bind:value={search} /><SearchField label={s.find} bind:value={search} hero />
      </Sample>
      <Sample name="Select">
        <Select label={s.regime} value={choice} onchange={(value) => (choice = value)} options={s.regimes} /><Select
          label={s.regime}
          value="a"
          options={s.regimes}
          disabled
        />
      </Sample>
      <Sample name="Slider">
        <Slider label={s.wage} value={amount} text="{amount}%" oninput={(value) => (amount = value)} /><Slider
          label={s.wage}
          value={0}
          text="0%"
        /><Slider label={s.wage} value={100} text="100%" /><Slider label={s.wage} value={30} text="30%" disabled />
      </Sample>
      <Sample name="Switch">
        <Switch label={s.wars} hint={s.hint} checked={on} onchange={(value) => (on = value)} /><Switch
          label={s.wars}
          checked={false}
        /><Switch label={s.wars} checked disabled />
      </Sample>
      <Sample name="Stepper">
        <div class="line">
          <Stepper
            label={s.wage}
            value={step}
            text="{step} bi"
            min={10}
            max={16}
            onchange={(value) => (step = value)}
          />
        </div>
      </Sample>
    {:else if part === "surfaces"}
      <Sample name="DecisionCard">
        <DecisionCard title={s.veto} text={s.vetoText}>
          {#snippet actions()}<Button variant="primary">{s.yes}</Button><Button>{s.no}</Button>{/snippet}
        </DecisionCard>
      </Sample>
      <Sample name="ChoiceCard" wide>
        <div class="choices">
          {#each s.answers as one, i (one.title)}<ChoiceCard
              {...one}
              selected={answer === i}
              onclick={() => (answer = i)}
            />{/each}<ChoiceCard {...s.answers[0]!} title={s.unavailable} disabled />
        </div>
      </Sample>
      <Sample name="Dialog">
        <div class="line">
          <Button onclick={() => (dialog = "dialog")}>{s.openDialog}</Button><Button onclick={() => (dialog = "sheet")}>
            {s.openSheet}
          </Button>
        </div>
      </Sample>
      <Sample name="Toaster">
        <div class="line">
          <Button onclick={() => toasts.show(s.saved, { tone: "positive" })}>{s.notice}</Button><Button
            onclick={() => toasts.show(s.failed, { tone: "critical" })}
          >
            {s.problem}
          </Button>
        </div>
        <Toaster
          inline
          list={[
            { id: -1, text: s.saved, tone: "positive" },
            { id: -2, text: s.failed, tone: "critical", action: { label: m.ui.retry, run: () => {} } },
          ]}
        />
      </Sample>
      <Sample name="Panel, float">
        <div class="stage">
          <img src={relief} alt="" />
          <div class="over">
            <Panel kind="float">
              <strong class="t-panel-title">{s.country}</strong>
              <p class="t-caption muted">{s.countryNote}</p>
            </Panel>
          </div>
        </div>
      </Sample>
    {:else if part === "text"}
      <Sample name="ScreenTitle" wide>
        <ScreenTitle title={s.society} sub={s.phrase}>
          <Button>{s.later}</Button><Button variant="primary">{s.start}</Button>
        </ScreenTitle>
      </Sample>
      <Sample name="Figure">
        <div class="line">
          <Figure label={s.poverty} value="22,1%" change="−1,6" changeTone="positive" /><Figure
            label={s.prices}
            value="4,2%"
            change="+0,3"
            changeTone="warning"
            onopen={() => {}}
          /><Figure label={s.cost} value="R$ 21 bi" valueTone="critical" size="small" />
        </div>
      </Sample>
      <Sample name="KeyValues"><KeyValues rows={s.facts} /></Sample>
      <Sample name="Tag">
        <div class="line">
          <Tag text={s.states[0]!} tone="positive" /><Tag text={s.states[1]!} tone="warning" /><Tag
            text={s.states[2]!}
            tone="critical"
          /><Tag text={s.states[3]!} /><Tag text={m.ui.you} tone="you" />
        </div>
      </Sample>
      <Sample name="OriginTag">
        <div class="line">
          <OriginTag origin="official" /><OriginTag origin="estimated" /><OriginTag origin="generated" />
        </div>
      </Sample>
      <Sample name="Legend"><Legend items={s.legend} /></Sample>
    {:else if part === "lists"}
      <Sample name="Table" wide>
        <Table
          label={s.cities}
          rows={s.places}
          id={(row) => row.name}
          height={320}
          onopen={(row) => toasts.show(row.name)}
          columns={[
            { key: "name", label: s.municipality, width: 40, text: (row) => row.name, sort: (row) => row.name },
            {
              key: "people",
              label: s.people,
              width: 30,
              align: "right",
              text: (row) => row.people.toLocaleString(i18n.language),
              sort: (row) => row.people,
            },
            {
              key: "mood",
              label: s.mood,
              width: 30,
              align: "right",
              text: (row) => `${row.mood}%`,
              sort: (row) => row.mood,
              tone: (row) => (row.mood > 55 ? "positive" : row.mood > 40 ? "warning" : "critical"),
            },
          ]}
        />
      </Sample>
      <Sample name="Table, empty"><Table label={s.cities} rows={[]} id={String} columns={[]} /></Sample>
      <Sample name="ItemRow in Rows">
        <Rows items={s.items}>{#snippet row(item)}<ItemRow {...item} />{/snippet}</Rows>
      </Sample>
      <Sample name="EventRow">
        <div>
          {#each s.events as event (event.title)}<EventRow {...event} />{/each}
        </div>
      </Sample>
      <Sample name="Message"><Message mine from="" text={s.question} /><Message from="Álvaro" text={s.reply} /></Sample>
    {:else if part === "people"}
      <Sample name="PersonRow">
        <Rows items={s.persons}>{#snippet row(item)}<PersonRow {...item} />{/snippet}</Rows>
      </Sample>
      <Sample name="Portrait">
        <div class="line">
          <Portrait person="marina" name="Marina Couto" size={92} ring="you" /><Portrait
            person="helena"
            name="Helena Prado"
            size={64}
            ring="party-1"
          /><Portrait person="zhao" name="Zhao Wenjun" size={48} /><Portrait
            person="nobody"
            name="Otávio Lemos"
            size={64}
          /><Portrait person="olga" name="Olga Faria" shape="photo" size={120} height={140} />
        </div>
      </Sample>
      <Sample name="Portrait (generated)">
        <div class="line">
          {#each s.faces as { name, ...one } (name)}<Portrait person={faceKey(one)} {name} size={92} />{/each}
        </div>
      </Sample>
      <Sample name="Swatches">
        <Swatches
          label={m.character.skin}
          option={m.character.option}
          colors={faceColors.skin.map(([tone]) => tone)}
          value={skin}
          onchange={(value) => (skin = value)}
        />
      </Sample>
      <Sample name="PortraitCard" wide>
        <div class="cards">
          {#each s.ministers as one (one.name)}<PortraitCard {...one}>
              <Meter label={s.loyalty} value={one.loyalty} tone={one.loyalty > 60 ? "positive" : "warning"} />
            </PortraitCard>{/each}
        </div>
      </Sample>
      <Sample name="Network" wide><Network label={s.network} center={s.center} links={s.links} /></Sample>
      <Sample name="portraits" wide>
        <div class="faces">
          {#each people as person (person)}<Portrait {person} name={person} size={64} silent />{/each}
        </div>
      </Sample>
    {:else if part === "progress"}
      <Sample name="Meter">
        <Meter label={s.trust} value={71} /><Meter label={s.friction} value={22} tone="critical" /><Meter
          label={m.ui.you}
          value={66}
          tone="you"
          text="66 de 100"
        />
      </Sample>
      <Sample name="SegmentedBar">
        <SegmentedBar
          label={s.vote}
          showLabels
          parts={[
            { value: 271, tone: "positive", label: "271" },
            { value: 58, tone: "undecided", label: "58" },
            { value: 184, tone: "warning", label: "184" },
          ]}
        />
      </Sample>
      <Sample name="Steps" wide><Steps label={s.process} current={2} steps={s.steps} /></Sample>
      <Sample name="CauseChain" wide><CauseChain label={s.why} causes={s.causes} /></Sample>
      <Sample name="Timeline, row" wide><Timeline label={s.life} moments={s.moments} /></Sample>
      <Sample name="Timeline, column"><Timeline label={s.decision} direction="column" moments={s.after} /></Sample>
    {:else if part === "charts"}
      <Sample name="LineChart">
        <LineChart
          label={s.prices}
          height={200}
          min={0}
          max={8}
          ticks={[8, 4, 0]}
          labels={["2024", "2025", "2026"]}
          format={(value) => `${value}%`}
          band={[1.5, 4.5]}
          series={[{ values: s.line, tone: "warning" }]}
        />
      </Sample>
      <Sample name="LineChart, fan">
        <LineChart
          label={s.debt}
          height={200}
          min={60}
          max={100}
          ticks={[100, 80, 60]}
          labels={["2024", "2026", "2030"]}
          format={(value) => `${value}%`}
          fan={s.fan}
          series={[{ values: s.past, tone: "ink" }]}
        />
      </Sample>
      <Sample name="BarChart"><BarChart label={s.studies} max={100} bars={s.bars} /></Sample>
      <Sample name="Pyramid"><Pyramid label={s.ages} left="party-1" right="party-2" rows={s.pyramid} /></Sample>
      <Sample name="Ring">
        <div class="line">
          <Ring label={s.money} title={s.total} sub={s.totalUnit} parts={s.ring} /><Legend
            items={s.ring.map((one) => ({ label: one.label, tone: one.tone }))}
          />
        </div>
      </Sample>
      <Sample name="Radar"><div class="line"><Radar label={s.traits} axes={s.radar} /></div></Sample>
      <Sample name="Scatter"><Scatter label={s.link2} points={s.cloud} across={s.jobless} up={s.crime} /></Sample>
      <Sample name="Sparkline">
        <div class="line">
          <Sparkline values={s.line} width={110} height={34} /><Sparkline
            values={[3, 3, 3]}
            tone="muted"
            width={110}
            height={34}
          /><Sparkline values={s.past} tone="critical" width={110} height={34} />
        </div>
      </Sample>
      <Sample name="Treemap" wide><Treemap label={s.sectors} tiles={s.tiles} height={260} /></Sample>
    {:else if part === "politics"}
      <Sample name="Hemicycle"><Hemicycle label={s.chamber} title="289" sub={s.withYou} parts={s.seats} /></Sample>
      <Sample name="Hemicycle, 25">
        <Hemicycle label={s.council} rows={3} seat={13} inner={84} outer={188} title="12" parts={s.councilSeats} />
      </Sample>
      <Sample name="IdeologyMap">
        <IdeologyMap
          label={s.ideas}
          parties={s.parties}
          you={{ economy: -14, customs: -30, name: m.ui.you }}
          ends={s.ends}
        />
      </Sample>
      <Sample name="TechTree" wide><TechTree label={s.technology} nodes={s.tree} /></Sample>
    {:else if part === "map"}
      <Sample name="Pin, PlaceLabel, Legend" wide>
        <div class="stage tall">
          <img src={relief} alt="" /><Pin x={420} y={200} icon="alert" tone="critical" label={s.events[0]!.title} /><Pin
            x={560}
            y={150}
            icon="works"
            tone="warning"
            label={s.events[1]!.title}
          /><PlaceLabel x={420} y={222} text="Santos" /><PlaceLabel x={300} y={120} text="BRASIL" rank={1} /><PlaceLabel
            x={560}
            y={172}
            text="Guarus"
            rank={3}
          />
          <div class="over"><Panel kind="float"><Legend items={s.legend} /></Panel></div>
        </div>
      </Sample>
      <Sample name="LayerBar" wide>
        <LayerBar label={s.layerBar} layers={s.layers} on={layers} onchange={(value) => (layers = value)} />
      </Sample>
    {:else if part === "states"}
      <Sample name="Loading"><Loading now lines={3} height={90} /></Sample>
      <Sample name="EmptyState">
        <EmptyState title={m.ui.noResults} text={m.ui.noResultsHint}><Button>{s.clear}</Button></EmptyState>
      </Sample>
      <Sample name="ErrorState"><ErrorState title={s.failed} text={s.failedText} onretry={() => {}} /></Sample>
      <Sample name="StaleNote"><Figure label={s.troops} value="83 mil" /><StaleNote date="2 março 2026" /></Sample>
    {:else}
      {#each Object.entries(screens) as [id, name] (id)}<ChoiceCard
          title={name}
          text={s.rebuilt}
          icon="world"
          onclick={() => (location.hash = route(id as keyof typeof screens))}
        />{/each}
    {/if}
  </div>
</Board>
<Dialog open={dialog !== null} kind={dialog ?? "dialog"} title={s.veto} onclose={() => (dialog = null)}>
  <p class="t-lead">{s.vetoText}</p>
  {#snippet actions()}<Button onclick={() => (dialog = null)}>{m.ui.cancel}</Button><Button
      variant="primary"
      onclick={() => (dialog = null)}
    >
      {s.yes}
    </Button>{/snippet}
</Dialog>

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 480px), 1fr));
    gap: var(--gap-cards);
  }

  .line {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-14);
  }

  .swatches,
  .icons {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(118px, 1fr));
    gap: var(--space-14);
  }

  .swatches li,
  .icons li {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
  }

  .icons li {
    flex-direction: row;
    flex-wrap: wrap;
  }

  .icons .t-caption {
    width: 100%;
  }

  .swatch {
    height: 52px;
    border: 1px solid var(--line);
    border-radius: var(--radius-tile);
  }

  .step {
    flex: 1;
    height: 26px;
    border-radius: var(--radius-pill);
  }

  .scale-name {
    width: 130px;
  }

  .accent {
    background: var(--you);
    border-radius: var(--radius-tile);
    padding: var(--space-14);
  }

  .roles {
    display: flex;
    flex-direction: column;
    gap: var(--space-14);
  }

  .roles div {
    display: grid;
    grid-template-columns: 150px minmax(0, 1fr);
    align-items: baseline;
  }

  .plain {
    border: 0;
    border-bottom: 1px dashed var(--line-strong);
    background: none;
    padding: 0;
  }

  .choices,
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
    gap: var(--space-14);
  }

  .faces {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-8);
  }

  .stage {
    position: relative;
    height: 220px;
    overflow: hidden;
    border-radius: var(--radius-field);
    background: var(--sea);
  }

  .tall {
    height: 320px;
  }

  .stage img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .over {
    position: absolute;
    left: 20px;
    top: 20px;
  }
</style>
