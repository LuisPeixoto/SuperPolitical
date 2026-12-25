<script lang="ts">
  import Treemap from "../charts/Treemap.svelte";
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import type { CompaniesDetails, CompanyInfo, EventInfo } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Chips from "../ui/Chips.svelte";
  import Figure from "../ui/Figure.svelte";
  import Icon from "../ui/Icon.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import Rows from "../ui/Rows.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Table from "../ui/Table.svelte";
  import Bars from "../world/Bars.svelte";
  import CountryPicker from "../world/CountryPicker.svelte";
  import CountryView from "../world/CountryView.svelte";
  import { companyName, riskTone, riskWord } from "../world/economy.ts";
  import EventList from "../world/EventList.svelte";
  import { people } from "../world/text.ts";

  /** The sectors of a country and the companies large enough to have a name (ECO-06, ECO-07). */
  const m = $derived(i18n.m.companies);
  const lists = $derived(i18n.m.lists);
  type Filter = "all" | "state" | "risky";
  let filter = $state<Filter>("all");
  let events = $state.raw<EventInfo[]>([]);
  const followEvents = follow<EventInfo[]>((found) => (events = found));
  $effect(() => {
    void game.month;
    const id = game.subject;
    followEvents(String(id), () => ask("events", { kind: "country", id, limit: 8, only: ["companies"] }));
  });
  const shown = (data: CompaniesDetails) =>
    data.companies.filter((one) => (filter === "state" ? !one.owner : filter === "risky" ? one.risk >= 3 : true));
  const owner = (one: CompanyInfo) => {
    const share = format().percent(one.control);
    return one.owner ? fill(m.held, { name: one.owner.name, share }) : fill(m.ofState, { share });
  };
  const colors = ["scale-approval-4", "positive", "scale-governing-parties-3", "scale-approval-5", "scale-approval-3"];
  const f = $derived(format());
</script>

<CountryView question="companies">
  {#snippet children(data)}
    {const rows = $derived(shown(data))}
    {const publics = $derived(data.companies.filter((one) => !one.owner))}
    <Board>
      <ScreenTitle title={m.title} sub={fill(m.sub, { count: people(data.count), place: game.name(data.place) })}>
        <Chips
          label={m.largest}
          options={[
            { value: "all", label: m.all },
            { value: "state", label: m.state },
            { value: "risky", label: m.risky },
          ]}
          value={filter}
          onchange={(value) => (filter = value)}
        />
        <CountryPicker />
      </ScreenTitle>
      <div class="columns">
        <Card>
          <CardTitle title={m.size} note={m.sizeNote} />
          <Treemap
            label={m.size}
            height={250}
            tiles={[...data.sectors]
              .sort((a, b) => b.output - a.output)
              .map((one, at) => ({
                name: lists.sectors[one.sector]!,
                value: one.output,
                text: `${f.percent(one.share)}, ${fill(m.people, { count: people(one.jobs) })}`,
                color: colors[at % colors.length]!,
              }))}
          />
        </Card>
        <Card>
          <CardTitle title={m.jobs} />
          <Bars
            tone="party-1"
            rows={[...data.sectors]
              .sort((a, b) => b.jobs - a.jobs)
              .map((one) => ({ label: lists.sectors[one.sector]!, value: one.jobs, text: people(one.jobs) }))}
          />
        </Card>
      </div>
      <div class="columns wide">
        <Card>
          <CardTitle title={m.largest} />
          {#if rows.length}
            <Table
              label={m.largest}
              {rows}
              id={(row: CompanyInfo) => String(row.id)}
              onopen={(row: CompanyInfo) => row.owner && (location.hash = `/person/${row.owner.id}`)}
              columns={[
                { key: "name", label: m.name, width: 23, text: companyName, sort: companyName, icon: firm },
                { key: "owner", label: m.owner, width: 22, text: owner },
                {
                  key: "sector",
                  label: m.sector,
                  width: 17,
                  text: (row: CompanyInfo) => lists.sectors[row.sector]!,
                  sort: (row: CompanyInfo) => row.sector,
                },
                {
                  key: "revenue",
                  label: m.revenue,
                  width: 12,
                  align: "right",
                  text: (row: CompanyInfo) => f.money(row.revenue, data.money.code),
                  sort: (row: CompanyInfo) => row.revenue,
                },
                {
                  key: "profit",
                  label: m.profit,
                  width: 11,
                  align: "right",
                  text: (row: CompanyInfo) => f.money(row.profit, data.money.code),
                  sort: (row: CompanyInfo) => row.profit,
                  tone: (row: CompanyInfo) => (row.profit < 0 ? "critical" : "positive"),
                },
                {
                  key: "staff",
                  label: m.staff,
                  width: 8,
                  align: "right",
                  text: (row: CompanyInfo) => people(row.staff),
                  sort: (row: CompanyInfo) => row.staff,
                },
                {
                  key: "risk",
                  label: m.risk,
                  width: 7,
                  align: "right",
                  text: (row: CompanyInfo) => riskWord(row.risk),
                  sort: (row: CompanyInfo) => row.risk,
                  tone: (row: CompanyInfo) => riskTone(row.risk),
                },
              ]}
            />
          {:else}<p class="t-detail muted">{data.companies.length ? m.noneOfThese : m.none}</p>{/if}
        </Card>
        <div class="stack">
          <Card>
            <CardTitle title={m.publics} />
            {#if publics.length}
              <Rows items={publics.slice(0, 5)} label={m.publics}>
                {#snippet row(one)}
                  <ItemRow
                    title={companyName(one)}
                    text={lists.sectors[one.sector]}
                    tag={f.money(one.profit, data.money.code)}
                    tone={one.profit < 0 ? "critical" : "positive"}
                  />
                {/snippet}
              </Rows>
            {:else}<p class="t-detail muted">{m.noPublics}</p>{/if}
          </Card>
          <Card>
            <CardTitle title={m.moves} note={m.movesNote} />
            <div class="row">
              <Figure label={m.opened} value={people(data.opened)} valueTone="positive" />
              <Figure label={m.closed} value={people(data.closed)} valueTone="critical" />
              <Figure label={m.merged} value={f.number(data.merged)} />
            </div>
          </Card>
          <Card>
            <CardTitle title={m.news} />
            {#if events.length}<EventList {events} short />{:else}
              <p class="t-detail muted">{i18n.m.place.noEvents}</p>
            {/if}
          </Card>
        </div>
      </div>
    </Board>
  {/snippet}
</CountryView>
{#snippet firm()}<Icon name="business" size={15} />{/snippet}

<style>
  .columns {
    display: grid;
    grid-template-columns: minmax(0, 3fr) minmax(0, 2fr);
    gap: var(--gap-cards);
  }

  .wide {
    grid-template-columns: minmax(0, 7fr) minmax(0, 3fr);
  }

  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--gap-cards);
    min-width: 0;
  }

  .row {
    display: flex;
    gap: var(--space-20);
    flex-wrap: wrap;
  }

  @media (max-width: 1500px) {
    .wide {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
