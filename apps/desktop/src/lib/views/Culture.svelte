<script lang="ts">
  import { likely, roughly } from "../world/likely.svelte.ts";
  import BarChart from "../charts/BarChart.svelte";
  import LineChart from "../charts/LineChart.svelte";
  import type { CultureDetails } from "../engine/horizon.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import { horizon } from "../stores/horizon.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Figure from "../ui/Figure.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import Legend from "../ui/Legend.svelte";
  import Meter from "../ui/Meter.svelte";
  import Rows from "../ui/Rows.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import SegmentedBar from "../ui/SegmentedBar.svelte";
  import Slider from "../ui/Slider.svelte";
  import Switch from "../ui/Switch.svelte";
  import Table from "../ui/Table.svelte";
  import Tag from "../ui/Tag.svelte";
  import type { Tone } from "../ui/types.ts";
  import CountryPicker from "../world/CountryPicker.svelte";
  import CountryView from "../world/CountryView.svelte";
  import { levelTone } from "../world/affairs.ts";
  import { axis } from "../world/economy.ts";
  import Figures from "../world/Figures.svelte";
  import { told } from "../world/horizon.ts";
  import { date, people } from "../world/text.ts";

  /** Tourism, sport, culture, faith, homes and shops: each one changes something else in the country (EXT-01). */
  const m = $derived(i18n.m.immersion.culture);
  const f = $derived(format());
  const tones: Tone[] = ["party-2", "party-1", "warning", "positive", "critical", "you", "party-3", "undecided"];
  const change = (now: number, before: number) =>
    before ? `${f.signed(((now - before) * 100) / before, 0)}%` : undefined;
  const faiths = (data: CultureDetails) =>
    data.faiths
      .map((faith, at) => ({ ...faith, at, name: told(horizon.rules?.culture.faiths[at]), tone: tones[at]! }))
      .sort((a, b) => b.share - a.share);
  const club = (which: number, city: string) => {
    const names = horizon.rules?.culture.clubs[i18n.language === "pt-BR" ? "pt" : "en"] ?? [];
    return fill(names[which] ?? "{city}", { city });
  };
  /** Long names would run into each other under the bars. */
  const short = (region: { id: number; name: string }) =>
    region.name.length > 9 ? game.info?.regions[region.id]?.[5] || region.name.slice(0, 8) : region.name;
  const sector = (at: number) => told(horizon.rules?.culture.sectors[at]);
  let later: ReturnType<typeof setTimeout> | undefined;
  let moved = $state<Record<string, number>>({});
  function move(name: string, level: number) {
    moved = { ...moved, [name]: level };
    clearTimeout(later);
    later = setTimeout(async () => {
      await horizon.custom(
        name === "campaign" ? { custom: "campaign", level } : { custom: "culture", which: Number(name), level },
      );
      moved = {};
    }, 450);
  }
</script>

<CountryView question="culture">
  {#snippet children(data)}
    {const { sport, tourism, shops } = $derived(data)}
    {const list = $derived(faiths(data))}
    <Board>
      <ScreenTitle title={m.title} sub={fill(m.sub, { place: game.name(data.place) })}>
        <Figures>
          <Figure
            label={m.pride}
            value={f.number(data.pride)}
            change={f.signed(data.pride - data.prideBefore, 0)}
            changeTone={data.pride < data.prideBefore ? "critical" : "positive"}
          />
          <Figure
            label={m.visitors}
            value={f.compact(data.visitors)}
            change={change(data.visitors, data.visitorsBefore)}
            changeTone={data.visitors < data.visitorsBefore ? "critical" : "positive"}
          />
          <Figure label={m.weight} value={f.percent(data.weight, 1)} />
        </Figures>
        <CountryPicker />
      </ScreenTitle>
      <div class="cards">
        <Card>
          <CardTitle title={m.sport}>
            {#if sport.next !== null}<Tag text={f.plural(m.cupIn, sport.next - (game.day ?? 0))} tone="you" />{/if}
          </CardTitle>
          <p class="t-base body">{m.sportText}</p>
          {#if sport.rank}
            <Meter label={m.chance} value={roughly(sport.chance)} text={likely(sport.chance)} />
            <p class="t-detail muted">{fill(m.rank, { rank: sport.rank })}</p>
          {:else}<p class="t-detail muted">{m.out}</p>{/if}
          <Table
            label={m.sport}
            rows={sport.clubs}
            id={(row) => String(row.town.id)}
            rowHeight={40}
            onopen={(row) => (location.hash = `/city/${row.town.id}`)}
            columns={[
              { key: "club", label: m.club, width: 70, text: (row) => club(row.which, row.town.name) },
              { key: "fans", label: m.fans, width: 30, align: "right", text: (row) => f.compact(row.fans) },
            ]}
          />
          {#if sport.last}
            <ItemRow
              title={fill(m.last, { place: game.name(sport.last.best[0]!) })}
              text={fill(m.order, {
                places: sport.last.best
                  .slice(1)
                  .map((place) => game.name(place))
                  .join(", "),
              })}
            />
          {/if}
          {#if data.mine && sport.last?.fresh && !sport.last.received}
            <div>
              <Button
                variant="primary"
                busy={horizon.busy}
                onclick={() => horizon.custom({ custom: "receive" }, m.received)}
              >
                {m.receive}
              </Button>
            </div>
          {/if}
        </Card>
        <Card>
          <CardTitle title={m.tourism} />
          <BarChart
            label={m.tourism}
            bars={tourism.regions.map((one, at) => ({
              name: short(one.region),
              value: one.visitors,
              text: f.compact(one.visitors),
              tone: at === 0 ? ("you" as const) : ("party-1" as const),
            }))}
          />
          <p class="t-base body">{fill(m.receives, { money: f.money(data.receives, "USD") })}</p>
          {#if data.mine}
            <Slider
              label={m.campaign}
              value={moved.campaign ?? tourism.campaign}
              text={moved.campaign === undefined
                ? fill(m.campaignOf, { money: f.money(tourism.cost, data.coin) })
                : f.number(moved.campaign)}
              oninput={(level) => move("campaign", level)}
            />
            <Switch
              label={m.visas}
              hint={m.visasText}
              checked={tourism.open}
              onchange={(open) => horizon.custom({ custom: "visas", open })}
            />
          {:else}
            <Meter label={m.campaign} value={tourism.campaign} tone={levelTone(tourism.campaign)} />
          {/if}
        </Card>
        <Card>
          <CardTitle title={m.culture} />
          <Table
            label={m.culture}
            rows={data.culture}
            id={(row) => String(data.culture.indexOf(row))}
            rowHeight={40}
            columns={[
              { key: "sector", label: m.sector, width: 44, text: (row) => sector(data.culture.indexOf(row)) },
              { key: "jobs", label: m.jobs, width: 26, align: "right", text: (row) => f.compact(row.jobs) },
              { key: "money", label: m.money, width: 30, align: "right", text: (row) => f.money(row.money, data.coin) },
            ]}
          />
          {#if data.mine}
            {#each data.culture as one, at (at)}
              <Slider
                label={sector(at)}
                value={moved[at] ?? one.level}
                text={f.number(moved[at] ?? one.level)}
                oninput={(level) => move(String(at), level)}
              />
            {/each}
          {/if}
          <p class="t-detail muted">{m.cultureText}</p>
        </Card>
        <Card>
          <CardTitle title={m.faith} />
          <SegmentedBar
            label={m.faith}
            parts={list.map((one) => ({
              value: one.share,
              tone: one.tone,
              label: `${one.name} ${f.percent(one.share)}`,
            }))}
          />
          <Legend
            items={list
              .filter((one) => one.share >= 1)
              .map((one) => ({ label: `${one.name} ${f.percent(one.share)}`, tone: one.tone }))}
          />
          <Rows items={list.filter((one) => one.trust !== null && one.share >= 1).slice(0, 3)} padding={8} tall>
            {#snippet row(one)}
              <ItemRow
                title={one.name}
                text={one.met === null
                  ? fill(m.trust, { value: one.trust ?? 0 })
                  : `${fill(m.trust, { value: one.trust ?? 0 })}. ${fill(m.met, { date: date(one.met) })}`}
              >
                {#if data.mine}
                  <Button
                    size="small"
                    disabled={one.met !== null && (game.day ?? 0) - one.met < 120}
                    busy={horizon.busy}
                    onclick={() => horizon.custom({ custom: "meet", faith: one.at }, m.metDone)}
                  >
                    {m.meet}
                  </Button>
                {/if}
              </ItemRow>
            {/snippet}
          </Rows>
          <p class="t-detail muted">{m.faithText}</p>
        </Card>
        <Card>
          <CardTitle title={m.homes}>
            <Legend
              items={[
                { label: m.rent, tone: "warning" },
                { label: m.pay, tone: "positive" },
              ]}
            />
          </CardTitle>
          {const lines = $derived(data.rents.length > 1 ? data.rents : [data.rents[0]!, data.rents[0]!])}
          {const marks = $derived(axis(lines.flat(), 3))}
          {const last = $derived(lines.at(-1)!)}
          <LineChart
            label={m.homes}
            series={[
              { values: lines.map((one) => one[1]), tone: "positive" },
              { values: lines.map((one) => one[0]), tone: "warning" },
            ]}
            min={marks.min}
            max={marks.max}
            ticks={marks.ticks}
            labels={[
              f.monthShort(new Date(Date.UTC(1970, 0, 1 + (game.day ?? 0) - lines.length * 30))),
              i18n.m.time.today,
            ]}
            format={(value) => f.number(value)}
            height={180}
          />
          <p class="t-base body">{last[0] > last[1] ? m.rentWorse : m.rentBetter} {m.rentText}</p>
          <Meter
            label={fill(m.quality, { value: f.number(data.homes) })}
            value={data.homes}
            text=""
            tone={levelTone(data.homes)}
          />
          <div><Button href="#/laws/90">{m.program}</Button></div>
        </Card>
        <Card>
          <CardTitle title={m.shops} />
          {#if shops.sales !== null}
            <Meter
              label={m.sales}
              value={Math.min(100, Math.max(0, 50 + shops.sales * 5))}
              text={`${f.signed(shops.sales)}%`}
              tone={shops.sales < 0 ? "critical" : "positive"}
            />
          {/if}
          <Meter label={m.confidence} value={shops.confidence} tone={levelTone(shops.confidence)} />
          <Meter
            label={m.internet}
            value={shops.internet}
            text={f.percent(shops.internet)}
            tone={levelTone(shops.internet)}
          />
          <Meter label={m.signal} value={shops.signal} text={f.percent(shops.signal)} tone={levelTone(shops.signal)} />
          <Meter label={m.online} value={shops.online} text={f.percent(shops.online, 1)} tone="party-1" />
          <Meter
            label={m.traffic}
            value={Math.min(100, shops.traffic)}
            text={f.plural(m.minutes, shops.traffic)}
            tone={shops.traffic > 60 ? "critical" : shops.traffic > 35 ? "warning" : "positive"}
          />
          <span class="links">
            <Button size="small" href="#/laws/72">{m.network}</Button>
            <Button size="small" href="#/laws/60">{m.buses}</Button>
          </span>
        </Card>
      </div>
    </Board>
  {/snippet}
</CountryView>

<style>
  .cards {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--gap-cards);
  }

  @media (max-width: 1300px) {
    .cards {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }

  .links {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-8);
  }
</style>
