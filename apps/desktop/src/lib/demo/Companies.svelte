<script lang="ts">
  import Treemap from "../charts/Treemap.svelte";
  import Board from "../shell/Board.svelte";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Chips from "../ui/Chips.svelte";
  import Figure from "../ui/Figure.svelte";
  import Icon from "../ui/Icon.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import Rows from "../ui/Rows.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Table from "../ui/Table.svelte";
  import { tone, type Tone } from "../ui/types.ts";

  let filter = $state("Todas");
  const sectors = [
    { name: "Serviços e comércio", value: 5100, text: "R$ 5,1 tri, +2,4%", color: "positive" },
    { name: "Indústria", value: 2200, text: "R$ 2,2 tri, +0,6%", color: "scale-governing-parties-3" },
    { name: "Bancos e seguros", value: 1300, text: "R$ 1,3 tri, +3,1%", color: "positive" },
    { name: "Agro", value: 1100, text: "R$ 1,1 tri, −3,2%", color: "critical" },
    { name: "Energia", value: 780, text: "R$ 780 bi, +4,0%", color: "positive" },
    { name: "Construção", value: 690, text: "R$ 690 bi, +1,1%", color: "scale-governing-parties-3" },
    { name: "Tecnologia", value: 410, text: "R$ 410 bi, +9,8%", color: "scale-approval-5" },
  ];
  const waiting: { icon: string; title: string; text: string; tone: Tone; action: string }[] = [
    {
      icon: "business",
      title: "Fusão de Nortelar e Sul Energia",
      text: "Teria 44% do mercado",
      tone: "warning",
      action: "Julgar",
    },
    {
      icon: "economy",
      title: "Socorro à AgroFava",
      text: "13 mil empregos em risco",
      tone: "critical",
      action: "Avaliar",
    },
    {
      icon: "government",
      title: "Vender a Correios Brasil",
      text: "Vale R$ 9 bi, sindicato contra",
      tone: "warning",
      action: "Estudar",
    },
  ];
  const companies: {
    name: string;
    owner: string;
    sector: string;
    revenue: number;
    profit: number;
    people: number;
    risk: string;
    tone: Tone;
  }[] = [
    {
      name: "Petrobras",
      owner: "União, 50,3%",
      sector: "Petróleo",
      revenue: 498,
      profit: 84,
      people: 47,
      risk: "Baixo",
      tone: "positive",
    },
    {
      name: "Klein Mineração",
      owner: "Eduardo Klein",
      sector: "Mineração",
      revenue: 212,
      profit: 51,
      people: 68,
      risk: "Político",
      tone: "warning",
    },
    {
      name: "Banco Atlântico",
      owner: "Família Assis",
      sector: "Bancos",
      revenue: 148,
      profit: 29,
      people: 91,
      risk: "Baixo",
      tone: "positive",
    },
    {
      name: "Rede Nortelar",
      owner: "Fundo Nortelar",
      sector: "Energia",
      revenue: 96,
      profit: 6,
      people: 24,
      risk: "Investigada",
      tone: "critical",
    },
    {
      name: "Vértice",
      owner: "Gabi Luz",
      sector: "Tecnologia",
      revenue: 31,
      profit: 3,
      people: 9,
      risk: "Médio",
      tone: "warning",
    },
    {
      name: "AgroFava",
      owner: "Irmãos Fava",
      sector: "Agricultura",
      revenue: 27,
      profit: -2,
      people: 13,
      risk: "Falência 31%",
      tone: "critical",
    },
  ];
  const owned: { title: string; text: string; tag: string; tone: Tone }[] = [
    { title: "Petrobras", text: "Conselho pede preço livre", tag: "Lucro", tone: "positive" },
    { title: "Correios Brasil", text: "Prejuízo pelo 3º ano", tag: "−R$ 2,1 bi", tone: "critical" },
    { title: "Caixa Popular", text: "Presidência disputada", tag: "Estável", tone: "warning" },
  ];
</script>

<Board>
  <ScreenTitle title="Setores e empresas" sub="41 mil empresas simuladas em 5.570 municípios">
    <Chips
      label="Filtro"
      value={filter}
      onchange={(value) => (filter = value)}
      options={["Todas", "Públicas", "Do seu estado", "Em risco"].map((name) => ({ value: name, label: name }))}
    /><Button variant="primary">Abrir empresa</Button>
  </ScreenTitle>
  <div class="top">
    <Card spread>
      <CardTitle title="Tamanho de cada setor" note="área é a receita, cor é o crescimento" small /><Treemap
        label="Receita por setor"
        tiles={sectors}
        height={296}
      />
    </Card>
    <Card spread>
      <CardTitle title="Decisões que esperam você" small />
      <Rows items={waiting}>
        {#snippet row(item)}<div class="waiting">
            <span class="ring" style:color={tone(item.tone)}><Icon name={item.icon} size={20} /></span>
            <div class="grow"><ItemRow title={item.title} text={item.text} /></div>
            <Button size="small">{item.action}</Button>
          </div>{/snippet}
      </Rows>
    </Card>
  </div>
  <div class="bottom">
    <Card spread>
      <CardTitle title="Maiores empresas" small />
      <Table
        label="Maiores empresas"
        rows={companies}
        id={(row) => row.name}
        rowHeight={37}
        onopen={() => {}}
        columns={[
          { key: "name", label: "Empresa", width: 22, text: (row) => row.name, sort: (row) => row.name },
          { key: "owner", label: "Dono", width: 17, text: (row) => row.owner },
          { key: "sector", label: "Setor", width: 13, text: (row) => row.sector, sort: (row) => row.sector },
          {
            key: "revenue",
            label: "Receita",
            width: 12,
            align: "right",
            text: (row) => `R$ ${row.revenue} bi`,
            sort: (row) => row.revenue,
          },
          {
            key: "profit",
            label: "Lucro",
            width: 11,
            align: "right",
            text: (row) => `${row.profit < 0 ? "−" : ""}R$ ${Math.abs(row.profit)} bi`,
            sort: (row) => row.profit,
            tone: (row) => (row.profit < 0 ? "critical" : "positive"),
          },
          {
            key: "people",
            label: "Pessoas",
            width: 10,
            align: "right",
            text: (row) => `${row.people} mil`,
            sort: (row) => row.people,
          },
          { key: "risk", label: "Risco", width: 15, align: "right", text: (row) => row.risk, tone: (row) => row.tone },
        ]}
      />
    </Card>
    <div class="column">
      <Card spread>
        <CardTitle title="Estatais" small /><Rows items={owned} padding={8}>
          {#snippet row(item)}<ItemRow {...item} />{/snippet}
        </Rows>
      </Card>
      <Card spread>
        <CardTitle title="Abrem e fecham" note="fevereiro" small />
        <div class="figures">
          <Figure label="Abertas" value="318 mil" valueTone="positive" /><Figure
            label="Fechadas"
            value="204 mil"
            valueTone="critical"
          /><Figure label="Fusões" value="41" />
        </div>
      </Card>
    </div>
  </div>
</Board>

<style>
  .top,
  .bottom {
    display: grid;
    gap: var(--gap-cards);
  }

  .top {
    grid-template-columns: 1.6fr 1fr;
  }

  .bottom {
    grid-template-columns: 1.9fr 1fr;
    flex: 1 1 auto;
  }

  .column {
    display: flex;
    flex-direction: column;
    gap: var(--gap-cards);
    min-width: 0;
  }

  .waiting,
  .figures {
    display: flex;
    align-items: center;
    gap: var(--space-12);
  }

  .figures {
    flex-wrap: wrap;
    gap: var(--space-26);
  }

  .grow {
    flex: 1;
    min-width: 0;
  }

  .ring {
    width: var(--control);
    height: var(--control);
    flex: none;
    border: 2px solid currentColor;
    border-radius: var(--radius-pill);
    display: flex;
    align-items: center;
    justify-content: center;
  }
</style>
