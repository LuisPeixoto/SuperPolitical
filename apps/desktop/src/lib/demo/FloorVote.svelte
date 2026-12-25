<script lang="ts">
  import Hemicycle from "../charts/Hemicycle.svelte";
  import Board from "../shell/Board.svelte";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Figure from "../ui/Figure.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Legend from "../ui/Legend.svelte";
  import Panel from "../ui/Panel.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import Rows from "../ui/Rows.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Table from "../ui/Table.svelte";
  import { tone, type Tone } from "../ui/types.ts";

  const parties = [
    ["Frente Cívica", 109, 3, 0],
    ["Movimento Raiz", 52, 6, 3],
    ["Pacto Nacional", 41, 24, 9],
    ["Centro Popular", 33, 7, 2],
    ["Independentes", 36, 16, 44],
    ["Oposição", 0, 2, 126],
  ].map(([name, yes, maybe, no]) => ({ name: String(name), yes: Number(yes), maybe: Number(maybe), no: Number(no) }));
  const points: { title: string; tag: string; tone: Tone }[] = [
    { title: "Junta cinco impostos em dois", tag: "Popular", tone: "positive" },
    { title: "Alíquota de 25,5%", tag: "Polêmico", tone: "warning" },
    { title: "Devolução para baixa renda", tag: "Popular", tone: "positive" },
    { title: "Transição de sete anos", tag: "Neutro", tone: "muted" },
    { title: "Fim da guerra fiscal entre estados", tag: "Rejeitado", tone: "critical" },
  ];
  const offers: { title: string; votes: string; tone: Tone }[] = [
    { title: "Emendas de R$ 900 mi", votes: "+14 votos", tone: "positive" },
    { title: "Cargo na Caixa", votes: "+31 votos", tone: "positive" },
    { title: "Mudar o artigo 4", votes: "+18 votos", tone: "positive" },
    { title: "Pronunciamento na TV", votes: "+6 votos", tone: "warning" },
  ];
  const leaders: { person: string; name: string; role: string; note: string; state: string; tone: Tone }[] = [
    {
      person: "renato",
      name: "Renato Queiroga",
      role: "Pacto Nacional, 62 votos",
      note: "Quer o comando da Caixa",
      state: "Difícil",
      tone: "warning",
    },
    {
      person: "olga",
      name: "Olga Faria",
      role: "Centro Popular, 11 votos",
      note: "Pede mudança no artigo 4",
      state: "Provável",
      tone: "positive",
    },
    {
      person: "nilton",
      name: "Nilton Fava",
      role: "Bancada do campo, 23 votos",
      note: "Quer crédito rural antes",
      state: "Possível",
      tone: "warning",
    },
    {
      person: "caio",
      name: "Caio Bastos",
      role: "Independentes, 9 votos",
      note: "Aceita se houver transição",
      state: "Provável",
      tone: "positive",
    },
    {
      person: "helena",
      name: "Helena Prado",
      role: "Aliança Azul, 71 votos",
      note: "Obstrui a sessão e vota contra",
      state: "Não vem",
      tone: "critical",
    },
  ];
</script>

<Board>
  <ScreenTitle title="Reforma tributária" sub="Emenda constitucional, 1º turno na Câmara, votação em 4 dias">
    <div class="figures">
      <Figure label="A favor" value="271" change="faltam 37" changeTone="warning" /><Figure
        label="Indecisos"
        value="58"
      /><Figure label="Contra" value="184" /><Figure label="Precisa de" value="308" />
    </div>
  </ScreenTitle>
  <div class="floor">
    <Hemicycle
      label="Plenário com 513 cadeiras"
      parts={[
        { value: 271, tone: "positive", label: "271 a favor" },
        { value: 58, tone: "undecided", label: "58 indecisos" },
        { value: 184, tone: "warning", label: "184 contra" },
      ]}
      rows={13}
      seat={8.2}
      inner={170}
      outer={456}
      title="271"
      sub="votos a favor hoje"
      big
    />
  </div>
  <div class="legend">
    <Legend
      items={[
        { label: "Sim 271", tone: "positive" },
        { label: "Indecisos 58", tone: "undecided" },
        { label: "Não 184", tone: "warning" },
      ]}
    />
  </div>
  <div class="three">
    <Card spread>
      <CardTitle title="Como cada partido vota" small />
      <Table
        label="Como cada partido vota"
        rows={parties}
        id={(row) => row.name}
        rowHeight={30}
        columns={[
          { key: "name", label: "Partido", width: 40, text: (row) => row.name },
          {
            key: "yes",
            label: "Sim",
            width: 20,
            align: "right",
            text: (row) => String(row.yes),
            sort: (row) => row.yes,
          },
          {
            key: "maybe",
            label: "Indeciso",
            width: 20,
            align: "right",
            text: (row) => String(row.maybe),
            sort: (row) => row.maybe,
          },
          { key: "no", label: "Não", width: 20, align: "right", text: (row) => String(row.no), sort: (row) => row.no },
        ]}
      />
    </Card>
    <Card spread>
      <CardTitle title="O texto em cinco pontos" small /><Rows items={points} padding={8}>
        {#snippet row(item)}<ItemRow {...item} />{/snippet}
      </Rows>
    </Card>
    <Card spread>
      <CardTitle title="Oferecer em troca" note="capital político 42" small />
      <Rows items={offers} padding={6}>
        {#snippet row(item)}<ItemRow title={item.title}>
            <span class="t-detail" style:color={tone(item.tone)}>{item.votes}</span><Button size="small">Usar</Button>
          </ItemRow>{/snippet}
      </Rows>
    </Card>
  </div>
</Board>
<Panel width={400} label="Quem decide">
  <CardTitle title="Quem decide" note="5 lideranças" />
  <Rows items={leaders} padding={12}>
    {#snippet row(item)}<div class="leader">
        <PersonRow {...item} size={52} />
        <div class="two">
          <Button size="small" full>Conversar</Button><Button variant="soft" size="small" full>Ceder</Button>
        </div>
      </div>{/snippet}
  </Rows>
  <CardTitle title="Se for aprovada" small />
  <div>
    <KeyValues
      height={36}
      rows={[
        { label: "PIB em 5 anos", value: "+1,8%", tone: "positive" },
        { label: "Popularidade", value: "+2 pontos", tone: "positive" },
        { label: "Rio e São Paulo", value: "perdem receita", tone: "critical" },
      ]}
    />
  </div>
  <div class="two"><Button full>Adiar</Button><Button variant="primary" full>Votar agora</Button></div>
</Panel>

<style>
  .figures {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-10) var(--space-40);
  }

  .floor {
    flex: 0 1 490px;
    min-height: 220px;
    display: flex;
    justify-content: center;
  }

  .floor :global([role="img"]) {
    height: 100%;
    max-height: 490px;
    aspect-ratio: 932 / 476;
    max-width: 100%;
  }

  .legend {
    display: flex;
    justify-content: center;
  }

  .three {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(330px, 1fr));
    gap: var(--gap-cards);
    flex: 1 1 auto;
  }

  .leader {
    display: flex;
    flex-direction: column;
    gap: var(--space-10);
  }

  .two {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-8);
  }
</style>
