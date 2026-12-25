<script lang="ts">
  import LineChart from "../charts/LineChart.svelte";
  import Board from "../shell/Board.svelte";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Chips from "../ui/Chips.svelte";
  import Figure from "../ui/Figure.svelte";
  import Icon from "../ui/Icon.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import Legend from "../ui/Legend.svelte";
  import Panel from "../ui/Panel.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import Rows from "../ui/Rows.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Slider from "../ui/Slider.svelte";
  import Steps from "../ui/Steps.svelte";
  import Table from "../ui/Table.svelte";
  import Tag from "../ui/Tag.svelte";
  import type { Tone } from "../ui/types.ts";
  import { route, wander } from "./data.ts";

  const topics: [string, string, number][] = [
    ["Economia", "economy", 41],
    ["Educação", "education", 28],
    ["Saúde", "health", 33],
    ["Segurança", "safety", 26],
    ["Trabalho", "character", 19],
    ["Meio ambiente", "environment", 22],
    ["Infraestrutura", "infrastructure", 30],
    ["Tecnologia", "energy", 9],
    ["Justiça", "justice", 37],
    ["Habitação", "social", 12],
    ["Agricultura", "trade", 17],
    ["Defesa", "defense", 11],
  ];
  const options = (...names: string[]) => names.map((name) => ({ value: name, label: name }));
  let topic = $state("Trabalho");
  let type = $state("Lei ordinária");
  let out = $state("Aprendizes");
  let start = $state("Em janeiro");
  let wage = $state(62);
  let raise = $state(40);
  let grace = $state(30);
  let fine = $state(55);
  const money = (value: number) => `R$ ${Math.round(value).toLocaleString("pt-BR")}`;
  const groups: { name: string; effect: string; size: string; reaction: string; tone: Tone }[] = [
    {
      name: "Até 2 salários mínimos",
      effect: "+R$ 142 por mês",
      size: "38 milhões",
      reaction: "Apoia muito",
      tone: "positive",
    },
    { name: "Aposentados", effect: "+R$ 142 por mês", size: "23 milhões", reaction: "Apoia", tone: "positive" },
    { name: "Pequenas empresas", effect: "custo +5,1%", size: "6 milhões", reaction: "Contra", tone: "critical" },
    { name: "Municípios pequenos", effect: "folha +4,3%", size: "3.800", reaction: "Preocupados", tone: "warning" },
    { name: "Classe média", effect: "preço de serviços", size: "41 milhões", reaction: "Indiferente", tone: "muted" },
  ];
</script>

<Panel edge="right" width={290} label="Leis em vigor">
  <CardTitle title="Leis em vigor" note="285" />
  <div class="topics">
    {#each topics as [name, icon, count] (name)}
      <button type="button" class="t-row" aria-pressed={name === topic} onclick={() => (topic = name)}>
        <Icon name={icon} size={20} current={name === topic} /><span class="name">{name}</span><span
          class="t-caption muted"
        >
          {count}
        </span>
      </button>
    {/each}
  </div>
  <div class="stack push">
    <span class="t-caption muted">Tipo</span><Chips
      label="Tipo de lei"
      value={type}
      onchange={(value) => (type = value)}
      options={options(
        "Lei ordinária",
        "Lei complementar",
        "Emenda",
        "Decreto",
        "Medida provisória",
        "Portaria",
        "Resolução",
        "Regulamento",
        "Tratado",
        "Constituição",
      )}
    />
  </div>
</Panel>
<Board>
  <ScreenTitle title="Novo salário mínimo" sub="Trabalho, lei ordinária, precisa de 257 votos na Câmara e 41 no Senado">
    <Button icon="laws">Criar outra lei</Button><Button>Revogar</Button>
  </ScreenTitle>
  <div class="pair">
    <Card spread>
      <CardTitle title="O que a lei muda" small />
      <Slider
        label="Valor do salário mínimo"
        value={wage}
        text={money(1160 + wage * 10)}
        oninput={(value) => (wage = value)}
      />
      <Slider
        label="Aumento anual acima da inflação"
        value={raise}
        text="{(raise / 20).toFixed(1).replace('.', ',')}%"
        oninput={(value) => (raise = value)}
      />
      <Slider
        label="Prazo para empresas pequenas"
        value={grace}
        text="{Math.round(grace / 5)} meses"
        oninput={(value) => (grace = value)}
      />
      <Slider
        label="Multa por descumprimento"
        value={fine}
        text={money((fine * 4200) / 55)}
        oninput={(value) => (fine = value)}
      />
      <div class="stack">
        <span class="t-base">Quem fica de fora</span><Chips
          label="Quem fica de fora"
          value={out}
          onchange={(value) => (out = value)}
          options={options("Ninguém", "Aprendizes", "Microempresas", "Trabalho rural")}
        />
      </div>
      <div class="stack">
        <span class="t-base">Começa a valer</span><Chips
          label="Começa a valer"
          value={start}
          onchange={(value) => (start = value)}
          options={options("Na sanção", "Em 90 dias", "Em janeiro")}
        />
      </div>
    </Card>
    <Card spread>
      <CardTitle title="Impacto previsto em 12 meses" small><Tag text="Confiança média" tone="warning" /></CardTitle>
      <div class="figures">
        <Figure label="Renda das famílias" value="+3,4%" valueTone="positive" /><Figure
          label="Custo para o governo"
          value="R$ 21 bi"
          valueTone="critical"
        /><Figure label="Emprego formal" value="−0,6%" change="margem 0,5" changeTone="warning" /><Figure
          label="Inflação"
          value="+0,3 ponto"
          valueTone="warning"
        />
      </div>
      <LineChart
        label="Popularidade prevista em 12 meses: com a lei sobe de 58% para 62%, sem a lei cai para 57%"
        height={164}
        min={50}
        max={70}
        ticks={[70, 60, 50]}
        labels={["hoje", "6 meses", "12 meses"]}
        format={(value) => `${value}%`}
        series={[
          { values: wander(3, 14, 58, 62.4, 0.5), tone: "positive" },
          { values: wander(8, 14, 58, 57, 0.4), tone: "muted" },
        ]}
      />
      <Legend
        items={[
          { label: "Popularidade com a lei", tone: "positive" },
          { label: "Sem a lei", tone: "muted" },
        ]}
      />
    </Card>
  </div>
  <div class="pair wide">
    <Card spread>
      <CardTitle title="Quem ganha e quem perde" small />
      <Table
        label="Quem ganha e quem perde"
        rows={groups}
        id={(row) => row.name}
        rowHeight={31}
        columns={[
          { key: "name", label: "Grupo", width: 34, text: (row) => row.name },
          { key: "effect", label: "Efeito", width: 22, text: (row) => row.effect },
          { key: "size", label: "Tamanho", width: 20, align: "right", text: (row) => row.size },
          {
            key: "reaction",
            label: "Reação",
            width: 24,
            align: "right",
            text: (row) => row.reaction,
            tone: (row) => row.tone,
          },
        ]}
      />
    </Card>
    <Card spread>
      <CardTitle title="Parecer jurídico" small><Tag text="Pode ser contestada" tone="warning" /></CardTitle>
      <PersonRow
        person="ivete"
        name="Ivete Damasceno"
        role="Ministra da Justiça"
        note="A exclusão de aprendizes tem 35% de risco de cair no Supremo."
      />
      <Rows
        padding={8}
        items={[
          { title: "Constitucional", text: "Competência da União", tag: "Sim", tone: "positive" as Tone },
          {
            title: "Impacto fiscal declarado",
            text: "Falta anexo do Tesouro",
            tag: "Pendente",
            tone: "warning" as Tone,
          },
        ]}
      >
        {#snippet row(item)}<ItemRow {...item} />{/snippet}
      </Rows>
    </Card>
  </div>
  <Card>
    <CardTitle title="Processo em dez etapas" note="sanção prevista em 41 dias" small />
    <Steps
      label="Processo em dez etapas"
      current={2}
      steps={[
        "Problema",
        "Elaboração",
        "Apresentação",
        "Análise técnica",
        "Comissões",
        "Negociação",
        "Votação",
        "Aprovação",
        "Sanção ou veto",
        "Regulamentação",
      ]}
    />
  </Card>
  <footer>
    <strong class="t-lead">Votos de hoje: 239 a favor, 187 contra, 87 indecisos</strong><Button>
      Salvar rascunho
    </Button><Button>Negociar antes</Button><Button variant="primary" href="#{route('floor-vote')}">
      Enviar ao Congresso
    </Button>
  </footer>
</Board>

<style>
  .topics {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .topics button {
    height: var(--control);
    border: 0;
    border-radius: var(--radius-tile);
    padding: 0 var(--space-12);
    display: flex;
    align-items: center;
    gap: var(--space-12);
    background: transparent;
    font-weight: 400;
    text-align: left;
  }

  .topics button:hover,
  .topics button[aria-pressed="true"] {
    background: var(--raised);
  }

  .topics button[aria-pressed="true"] {
    font-weight: 600;
  }

  .name {
    flex: 1;
  }

  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  .push {
    margin-top: auto;
  }

  .pair {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--gap-cards);
  }

  .wide {
    grid-template-columns: 1.25fr 1fr;
  }

  .figures {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-14);
  }

  footer {
    margin-top: auto;
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-8);
  }

  footer strong {
    margin-right: auto;
  }
</style>
