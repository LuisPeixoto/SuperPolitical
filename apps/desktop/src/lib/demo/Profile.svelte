<script lang="ts">
  import Board from "../shell/Board.svelte";
  import Bar from "../ui/Bar.svelte";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Figure from "../ui/Figure.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Meter from "../ui/Meter.svelte";
  import Panel from "../ui/Panel.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import Rows from "../ui/Rows.svelte";
  import Timeline from "../ui/Timeline.svelte";
  import type { Tone } from "../ui/types.ts";

  const figures: { label: string; value: string; change: string; changeTone: Tone }[] = [
    { label: "Patrimônio", value: "R$ 2,84 mi", change: "+11%", changeTone: "positive" },
    { label: "Capital político", value: "64", change: "+2", changeTone: "positive" },
    { label: "Energia", value: "58 de 100", change: "−12", changeTone: "warning" },
    { label: "Dias no cargo", value: "1.169", change: "de 1.461", changeTone: "muted" },
  ];
  const family: { person: string; name: string; role: string; note: string; state: string; tone: Tone }[] = [
    {
      person: "rafael",
      name: "Rafael Couto",
      role: "Marido, médico do SUS",
      note: "Reclama da sua ausência",
      state: "71",
      tone: "warning",
    },
    {
      person: "clara",
      name: "Clara Couto",
      role: "Filha, 20 anos, estuda economia",
      note: "Quer entrar na política",
      state: "88",
      tone: "positive",
    },
    {
      person: "nair",
      name: "Nair Couto",
      role: "Mãe, professora aposentada",
      note: "Internada na semana passada",
      state: "Visitar",
      tone: "you",
    },
  ];
  const skills = [
    ["Negociação", 84],
    ["Oratória", 78],
    ["Direito", 81],
    ["Economia", 52],
    ["Gestão", 67],
    ["Diplomacia", 61],
    ["Resistência ao estresse", 55],
  ] as const;
  const traits = [
    ["Ambição", 72],
    ["Honestidade", 81],
    ["Empatia", 77],
    ["Cautela", 48],
    ["Carisma", 74],
    ["Lealdade", 69],
  ] as const;
  const places = [
    ["Campos dos Goytacazes", 82],
    ["Rio de Janeiro", 59],
    ["Nordeste", 67],
    ["Sul", 37],
    ["Exterior", 61],
  ] as const;
  const groups = [
    ["Trabalhadores", 68],
    ["Empresários", 41],
    ["Evangélicos", 38],
    ["Estudantes", 63],
    ["Militares", 44],
  ] as const;
  const goals = [
    ["Vencer a reeleição", 46, "outubro de 2026"],
    ["Zerar a fome no Brasil", 82, "4,1% ainda passam fome"],
    ["Ser secretária-geral da ONU", 18, "sonho distante"],
  ] as const;
</script>

<Panel edge="right" width={430} label="Marina Couto">
  <Portrait person="marina" name="Marina Couto" shape="photo" size={390} height={392} />
  <div class="stack">
    <h1 class="t-title">Marina Couto</h1>
    <p class="t-lead plain muted">43 anos, presidente do Brasil</p>
  </div>
  <KeyValues
    height={36}
    rows={[
      { label: "Partido", value: "Frente Cívica" },
      { label: "Ideologia", value: "Centro-esquerda" },
      { label: "Formação", value: "Direito, UENF" },
      { label: "Naturalidade", value: "Campos dos Goytacazes" },
      { label: "Nacionalidade", value: "Brasileira" },
      { label: "Saúde", value: "Boa, dorme pouco", tone: "warning" },
    ]}
  />
  <div class="two"><Button full>Editar aparência</Button><Button full>Aposentar-se</Button></div>
</Panel>
<Board>
  <div class="four">
    {#each figures as one (one.label)}<Card><Figure {...one} /></Card>{/each}
  </div>
  <div class="three">
    <Card>
      <CardTitle title="Família" /><Rows items={family}>
        {#snippet row(item)}<PersonRow {...item} size={50} />{/snippet}
      </Rows>
    </Card>
    <Card>
      <CardTitle title="Competências" />{#each skills as [name, value] (name)}<Meter
          label={name}
          {value}
          tone={value > 65 ? "positive" : "warning"}
        />{/each}
      <div><Button>Fazer especialização</Button></div>
    </Card>
    <Card>
      <CardTitle title="Personalidade" note="muda com o que você faz" />{#each traits as [name, value] (name)}<Meter
          label={name}
          {value}
          tone="party-1"
        />{/each}
      <p class="t-base good">Hoje você prometeu e cumpriu: honestidade +1.</p>
    </Card>
  </div>
  <div class="wide">
    <Card>
      <CardTitle title="Reputação por lugar e por grupo" />
      <div class="columns">
        <div class="stack">
          {#each places as [name, value] (name)}<Meter label={name} {value} tone="you" />{/each}
        </div>
        <div class="stack">
          {#each groups as [name, value] (name)}<Meter label={name} {value} />{/each}
        </div>
      </div>
    </Card>
    <Card>
      <CardTitle title="Objetivos de vida" /><Rows items={goals} padding={8}>
        {#snippet row([name, value, note])}<div class="stack">
            <span class="line"><span class="t-row">{name}</span><span class="t-detail muted">{note}</span></span><Bar
              {value}
              tone="you"
            />
          </div>{/snippet}
      </Rows>
    </Card>
  </div>
  <Card>
    <CardTitle title="Sua história" note="escrita com o que você viveu nesta partida" />
    <Timeline
      label="Sua história"
      moments={[
        { when: "1983", title: "Nasce em Campos, filha de professora", tone: "muted" },
        { when: "2006", title: "Forma-se em direito e abre um escritório popular", tone: "muted" },
        { when: "2012", title: "Eleita vereadora com 3.912 votos", tone: "positive" },
        { when: "2016", title: "Vira prefeita e entrega 14 creches", tone: "positive" },
        { when: "2018", title: "Perde o governo do Rio por 1,2 ponto", tone: "critical" },
        { when: "2022", title: "Eleita presidente no segundo turno", tone: "you" },
        { when: "2026", title: "Enfrenta a crise do porto de Santos", tone: "warning" },
      ]}
    />
  </Card>
</Board>

<style>
  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--space-10);
    min-width: 0;
  }

  .plain {
    font-weight: 400;
  }

  .two,
  .three,
  .four,
  .wide,
  .columns {
    display: grid;
    gap: var(--gap-cards);
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .two {
    gap: var(--space-8);
  }

  .three {
    grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
  }

  .four {
    grid-template-columns: repeat(4, minmax(0, 1fr));
  }

  .wide {
    grid-template-columns: 1.45fr 1fr;
  }

  .columns {
    column-gap: var(--space-26);
  }

  .good {
    color: var(--positive);
  }

  .line {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: var(--space-8);
  }
</style>
