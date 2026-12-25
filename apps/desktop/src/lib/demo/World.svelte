<script lang="ts">
  import relief from "$design/map/base-world.jpg";
  import Sparkline from "../charts/Sparkline.svelte";
  import Button from "../ui/Button.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Chips from "../ui/Chips.svelte";
  import EventRow from "../ui/EventRow.svelte";
  import LayerBar from "../ui/LayerBar.svelte";
  import Legend from "../ui/Legend.svelte";
  import Meter from "../ui/Meter.svelte";
  import Panel from "../ui/Panel.svelte";
  import Pin from "../ui/Pin.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import SearchField from "../ui/SearchField.svelte";
  import Tag from "../ui/Tag.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import { wander } from "./data.ts";
  import map from "./world-map.svg?raw";

  let width = $state(1468);
  let height = $state(704);
  // The drawing covers the stage at any size, and the pins follow it.
  const zoom = $derived(Math.max(width / 1496, (height + 32) / 750));
  const place = (x: number, y: number) => ({ x: width / 2 + (x - 748) * zoom, y: y * zoom - 60 });
  let view = $state("political");
  let search = $state("");
  let on = $state<string[]>(["diplomacy", "trade"]);
  const layers = [
    ["politics", "Política"],
    ["economy", "Econômica"],
    ["demographics", "Demográfica"],
    ["elections", "Eleitoral"],
    ["military", "Militar"],
    ["diplomacy", "Diplomática"],
    ["trade", "Comercial"],
    ["energy", "Energética"],
    ["environment", "Ambiental"],
    ["social", "Social"],
    ["infrastructure", "Infraestrutura"],
    ["safety", "Segurança"],
    ["logistics", "Logística"],
  ].map(([value, label]) => ({ value: value!, label: label!, icon: value! }));
  const events: { x: number; y: number; icon: string; tone: Tone; title: string; place: string; when: string }[] = [
    {
      x: 509.9,
      y: 567.7,
      icon: "alert",
      tone: "critical",
      title: "Greve fecha o porto de Santos",
      place: "Brasil",
      when: "há 2 h",
    },
    {
      x: 459.6,
      y: 616,
      icon: "diplomacy",
      tone: "positive",
      title: "Cúpula do Mercosul começa em 3 dias",
      place: "Argentina",
      when: "há 4 h",
    },
    {
      x: 855.2,
      y: 471.4,
      icon: "environment",
      tone: "warning",
      title: "Seca reduz a safra pelo segundo ano",
      place: "Quênia",
      when: "há 6 h",
    },
    {
      x: 1146.1,
      y: 491.8,
      icon: "elections",
      tone: "party-1",
      title: "Eleição entra na reta final",
      place: "Indonésia",
      when: "há 9 h",
    },
    {
      x: 193.6,
      y: 301.1,
      icon: "energy",
      tone: "positive",
      title: "Nova bateria dobra a autonomia de veículos",
      place: "EUA",
      when: "há 11 h",
    },
    {
      x: 727.6,
      y: 259.1,
      icon: "laws",
      tone: "ink",
      title: "Acordo do clima trava no artigo sobre florestas",
      place: "Suíça",
      when: "ontem",
    },
  ];
  const decisions = [
    {
      person: "alvaro",
      name: "Álvaro Siqueira",
      role: "Fazenda",
      title: "Cortar R$ 10 bi",
      text: "Evita furar o teto. Educação perde mais.",
      yes: "Cortar",
      no: "Recusar",
    },
    {
      person: "sergio",
      name: "Sérgio Brandt",
      role: "Infraestrutura",
      title: "Intervir no porto",
      text: "A greve custa R$ 90 mi por dia.",
      yes: "Mediar",
      no: "Intervir",
    },
    {
      person: "beatriz",
      name: "Beatriz Nogueira",
      role: "Rel. Exteriores",
      title: "Ir a Buenos Aires",
      text: "Ferreyra quer rever tarifas.",
      yes: "Aceitar",
      no: "Adiar",
    },
  ];
  const markets = (
    [
      ["Bolsa brasileira", "128.410", "+1,2%", 1, 3],
      ["Petróleo, barril", "US$ 81", "+0,8%", 1, 5],
      ["Soja, saca", "R$ 132", "−1,6%", -1, 8],
      ["Minério de ferro", "US$ 104", "−0,7%", -1, 12],
      ["Título de 10 anos", "11,9%", "+0,1", 1, 21],
    ] as const
  ).map(([name, value, change, way, seed]) => ({
    name,
    value,
    change,
    tone: (way > 0 ? "positive" : "critical") as Tone,
    trend: wander(seed, 20, 5, 5 + way * 2.4, 0.9),
  }));
  const facts: { label: string; value: string; change?: string; tone?: Tone }[] = [
    { label: "População", value: "45 milhões" },
    { label: "PIB", value: "US$ 445 bi" },
    { label: "Inflação", value: "31%", change: "+4", tone: "critical" },
    { label: "Desemprego", value: "7,2%", change: "−0,3", tone: "positive" },
    { label: "Exporta ao Brasil", value: "US$ 12 bi" },
    { label: "Importa do Brasil", value: "US$ 16 bi" },
    { label: "Forças armadas", value: "83 mil ativos" },
    { label: "Estabilidade", value: "Média", change: "6 de 10", tone: "warning" },
  ];
  const acts: [string, string, Tone][] = [
    ["Baixou a tarifa do trigo", "+3 com você", "positive"],
    ["Recebeu a missão do FMI", "sem efeito", "muted"],
    ["Vetou exercício militar conjunto", "−2 com você", "critical"],
  ];
</script>

<div class="world">
  <div class="stage" bind:clientWidth={width} bind:clientHeight={height}>
    <div
      class="map"
      style:width="{1496 * zoom}px"
      style:height="{750 * zoom}px"
      role="img"
      aria-label="Mapa político do mundo"
      data-measure="skip"
    >
      <img src={relief} alt="" />{@html map}
    </div>
    {#each events as event (event.title)}<Pin
        {...place(event.x, event.y)}
        icon={event.icon}
        tone={event.tone}
        label={event.title}
      />{/each}
    <div class="at title">
      <Panel kind="float">
        <h1 class="t-panel-title">Mundo</h1>
        <p class="t-caption muted">241 países e territórios</p>
      </Panel>
    </div>
    <div class="at views">
      <Chips
        label="Visão do mapa"
        value={view}
        onchange={(value) => (view = value)}
        options={[
          { value: "political", label: "Política" },
          { value: "geographic", label: "Geográfica" },
          { value: "topographic", label: "Topográfica" },
          { value: "satellite", label: "Satélite" },
        ]}
      />
      <SearchField label="Cidade, pessoa, empresa ou lei" bind:value={search} />
    </div>
    <div class="at legend">
      <Panel kind="float" width={160}>
        <Legend
          items={[
            { label: "Você", tone: "you" },
            { label: "Mercosul", tone: "positive" },
            { label: "BRICS", tone: "warning" },
            { label: "União Europeia", tone: "party-1" },
            { label: "OTAN, fora da UE", tone: "party-2" },
            { label: "União Africana", tone: "critical" },
          ]}
        />
      </Panel>
    </div>
    <div class="at layers"><LayerBar label="Camadas do mapa" {layers} {on} onchange={(value) => (on = value)} /></div>
  </div>
  <div class="desk">
    <section class="decisions">
      <CardTitle title="Esperando sua decisão" note="3 de 7" small />
      <div class="cards">
        {#each decisions as one (one.name)}
          <article>
            <div class="row">
              <Portrait person={one.person} name={one.name} silent /><span class="stack">
                <strong class="t-row">{one.name}</strong><span class="t-caption muted">{one.role}</span>
              </span>
            </div>
            <strong class="t-control-large heavy">{one.title}</strong>
            <p class="t-caption body">{one.text}</p>
            <div class="row push"><Button variant="soft" full>{one.yes}</Button><Button full>{one.no}</Button></div>
          </article>
        {/each}
      </div>
    </section>
    <section class="events">
      <CardTitle title="Acontecimentos" small>
        <a class="t-caption muted" href="#/gallery/screens">Ver todos</a>
      </CardTitle>
      <div class="list">
        {#each events.slice(0, 5) as event (event.title)}<EventRow {...event} />{/each}
      </div>
    </section>
    <section class="markets">
      <CardTitle title="Mercados" small><a class="t-caption muted" href="#/gallery/screens">Abrir</a></CardTitle>
      <ul class="list">
        {#each markets as one (one.name)}
          <li>
            <span class="t-base name">{one.name}</span><Sparkline
              values={one.trend}
              tone={one.tone}
              width={70}
              height={24}
            /><strong class="t-base value numbers">{one.value}</strong><span
              class="t-caption change numbers"
              style:color={tone(one.tone)}
            >
              {one.change}
            </span>
          </li>
        {/each}
      </ul>
    </section>
  </div>
</div>
<Panel width={360} label="Argentina">
  <div class="head">
    <span class="stack">
      <h2 class="t-title-side">Argentina</h2>
      <span class="t-base muted">República federal, Mercosul e G20</span>
    </span><Tag text="Aliada" tone="positive" />
  </div>
  <div class="leader">
    <Portrait person="ferreyra" name="Lucía Ferreyra" shape="photo" size={104} height={124} />
    <span class="stack grow">
      <span class="t-caption muted">Presidente</span><strong class="t-card-title">Lucía Ferreyra</strong><span
        class="t-base"
      >
        Unión Federal, centro
      </span>
      <Meter small label="Aprovação interna" value={47} text="47%" tone="party-1" /><span class="t-caption muted">
        Pragmática, cautelosa
      </span>
    </span>
  </div>
  <section class="relation">
    <div class="head"><strong class="t-row">Relação com o Brasil</strong><strong class="t-figure">78</strong></div>
    <div class="two">
      <Meter small label="Confiança" value={71} /><Meter small label="Comércio" value={88} /><Meter
        small
        label="Segurança"
        value={64}
      /><Meter small label="Atrito" value={22} tone="critical" />
    </div>
  </section>
  <dl class="facts">
    {#each facts as fact (fact.label)}
      <div>
        <dt class="t-caption muted">{fact.label}</dt>
        <dd>
          <strong class="t-lead numbers">{fact.value}</strong>{#if fact.change}<span
              class="t-caption numbers"
              style:color={tone(fact.tone)}
            >
              {fact.change}
            </span>{/if}
        </dd>
      </div>
    {/each}
  </dl>
  <div class="stack wide">
    <strong class="t-row">Tratados em vigor</strong><span class="row">
      <Tag text="Tarifa comum" /><Tag text="Energia" /><Tag text="Defesa" />
    </span>
  </div>
  <div class="stack wide">
    <strong class="t-row">O que ela fez este mês</strong>
    <ul>
      {#each acts as [act, effect, color] (act)}<li class="act">
          <span class="t-base">{act}</span><span class="t-caption" style:color={tone(color)}>{effect}</span>
        </li>{/each}
    </ul>
  </div>
  <div class="two actions">
    <Button variant="primary" full>Negociar</Button><Button full>Visita oficial</Button><Button full>
      Comparar
    </Button><Button full>Relatório secreto</Button>
  </div>
</Panel>

<style>
  .world {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .stage {
    position: relative;
    flex: 1;
    min-height: 0;
    overflow: hidden;
    background: var(--sea);
  }

  .map {
    position: absolute;
    left: 50%;
    top: -60px;
    transform: translateX(-50%);
  }

  .map img,
  .map :global(svg) {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    font-family: var(--font);
  }

  .at {
    position: absolute;
  }

  .title {
    left: 20px;
    top: 18px;
  }

  .views {
    right: 20px;
    top: 18px;
    display: flex;
    align-items: center;
    gap: var(--space-10);
  }

  .views :global(label) {
    width: 300px;
    height: 48px;
    background: var(--overlay);
  }

  .views :global([role="group"]) {
    background: var(--overlay);
    border: 1px solid var(--line);
    border-radius: var(--radius-pill);
    padding: var(--space-4);
    flex-wrap: nowrap;
    gap: 0;
  }

  .views :global([role="group"] button:not([aria-pressed="true"])) {
    border-color: transparent;
  }

  .legend {
    left: 20px;
    bottom: 76px;
  }

  .legend :global(ul) {
    flex-direction: column;
    gap: var(--space-8);
  }

  .layers {
    left: 20px;
    right: 20px;
    bottom: 16px;
  }

  .desk {
    flex: none;
    height: 268px;
    padding: var(--space-14) var(--space-18);
    display: flex;
    gap: var(--space-18);
    border-top: 1px solid var(--line);
  }

  section {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-10);
  }

  .decisions {
    flex: 640 1 0;
  }

  .events {
    flex: 420 1 0;
  }

  .markets {
    flex: 336 1 0;
  }

  .cards {
    flex: 1;
    min-height: 0;
    display: flex;
    gap: var(--space-10);
  }

  article {
    flex: 1;
    min-width: 0;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius-nav);
    padding: var(--space-14);
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  .heavy {
    font-weight: 800;
  }

  .row {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-8);
  }

  article .row {
    flex-wrap: nowrap;
    min-width: 0;
  }

  .push {
    margin-top: auto;
  }

  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
  }

  .wide {
    gap: var(--space-8);
  }

  .grow {
    flex: 1;
  }

  .list {
    min-height: 0;
    overflow: hidden;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-10);
    min-height: var(--control-small);
    border-top: 1px solid var(--line);
  }

  .name {
    flex: 1;
    white-space: nowrap;
  }

  .value {
    min-width: 74px;
    text-align: right;
    font-weight: 600;
  }

  .change {
    min-width: 50px;
    text-align: right;
  }

  .head,
  .act {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-8);
  }

  .leader {
    display: flex;
    align-items: center;
    gap: var(--space-14);
  }

  .leader .stack {
    gap: var(--space-4);
  }

  .relation {
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: var(--radius-nav);
    padding: var(--space-14);
    gap: var(--space-10);
  }

  .two {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-10) var(--space-16);
  }

  .actions {
    margin-top: auto;
    gap: var(--space-8);
  }

  .facts {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    column-gap: var(--space-18);
  }

  .facts div {
    border-top: 1px solid var(--line);
    padding: var(--space-8) 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  dd {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: var(--space-8);
  }

  /* A narrower window keeps the decisions and the events, and shows fewer cards of each. */
  @media (max-width: 1700px) {
    .markets {
      display: none;
    }
  }

  @media (max-width: 1500px) {
    article:nth-child(3) {
      display: none;
    }

    .views :global(label) {
      display: none;
    }
  }

  @media (max-height: 860px) {
    .legend {
      display: none;
    }
  }
</style>
