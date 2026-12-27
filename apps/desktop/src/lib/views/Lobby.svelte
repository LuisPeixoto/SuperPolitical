<script lang="ts">
  import type { LobbyDetails } from "../engine/institutions.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import { institutions } from "../stores/institutions.svelte.ts";
  import { lawName } from "../stores/power.svelte.ts";
  import { race } from "../stores/race.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Figure from "../ui/Figure.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Meter from "../ui/Meter.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Tag from "../ui/Tag.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import Bars from "../world/Bars.svelte";
  import CountryPicker from "../world/CountryPicker.svelte";
  import CountryView from "../world/CountryView.svelte";
  import { companyName } from "../world/economy.ts";
  import Figures from "../world/Figures.svelte";
  import { groupName, told } from "../world/institutions.ts";
  import { date, portrait } from "../world/text.ts";

  /** Who tries to change decisions, what they want, what they give, and what it costs to take it (MID-08). */
  const m = $derived(i18n.m.institutions.lobby);
  const f = $derived(format());
  const side = (bond: number): [string, Tone] =>
    bond > 12 ? [m.bonds[2]!, "positive"] : bond < -12 ? [m.bonds[0]!, "critical"] : [m.bonds[1]!, "warning"];
  const wants = (group: { way: number; law: number }) =>
    fill(group.way > 0 ? m.more : m.less, { law: lawName(group.law) });
  /** The bill that more groups care about. */
  const loudest = (data: LobbyDetails) => [...data.bills].sort((a, b) => b.sides.length - a.sides.length)[0];
  const rows = (data: LobbyDetails, good: boolean) =>
    (loudest(data)?.sides ?? [])
      .filter((one) => one.want > 0 === good)
      .sort((a, b) => b.weight - a.weight)
      .slice(0, 4)
      .map((one) => ({ label: groupName(one.group), value: one.weight, text: f.number(one.weight) }));
</script>

<CountryView question="lobby">
  {#snippet children(data)}
    {const bill = $derived(loudest(data))}
    <Board>
      <ScreenTitle title={data.mine ? m.title : fill(m.of, { place: game.name(data.place) })} sub={m.sub}>
        <Figures>
          <Figure label={m.active} value={f.number(data.weights.length)} />
          {#if data.mine}
            <Figure label={m.asked} value={f.number(data.groups.filter((one) => one.answer === 0).length)} />
            <Figure
              label={m.open}
              value={fill(m.ofHundred, { value: f.number(data.open) })}
              valueTone={data.open > 65 ? "positive" : data.open > 40 ? "warning" : "critical"}
            />
          {/if}
        </Figures>
        <CountryPicker />
      </ScreenTitle>
      {#if data.mine}
        <div class="groups">
          {#each data.groups as group (group.kind)}
            {const [word, shade] = $derived(side(group.bond))}
            {const weight = $derived(data.weights[group.kind] ?? 0)}
            <Card>
              <div class="who">
                <Portrait
                  person={portrait(group.person)}
                  name={group.person.name}
                  shape="photo"
                  size={92}
                  height={104}
                  silent
                />
                <div>
                  <span class="t-caption muted">{groupName(group.kind)}</span>
                  <h2 class="t-card-title">{group.company ? companyName(group.company) : groupName(group.kind)}</h2>
                  <a class="t-base" href="#/person/{group.person.id}">{group.person.name}</a>
                  <span class="t-base" style:color={tone(shade)}>{word}</span>
                </div>
              </div>
              <Meter label={m.influence} value={weight} tone={shade} />
              <KeyValues
                height={38}
                rows={[
                  { label: m.wants, value: wants(group) },
                  { label: m.offers, value: told(institutions.rules?.offers[group.offer]) },
                ]}
              />
              <div class="answers">
                {#if group.answer === 0}
                  <Button
                    full
                    busy={institutions.busy}
                    onclick={() => institutions.do({ watch: "receive", group: group.kind }, m.received)}
                  >
                    {m.receive}
                  </Button>
                {:else if group.answer === 1}
                  <Button
                    full
                    variant="soft"
                    busy={institutions.busy}
                    onclick={() =>
                      institutions.do(
                        { watch: "promise", group: group.kind },
                        fill(m.promised, { date: date(group.until) }),
                      )}
                  >
                    {m.promise}
                  </Button>
                {/if}
                {#if group.answer < 2}
                  <Button
                    full
                    busy={institutions.busy}
                    onclick={() => institutions.do({ watch: "refuse", group: group.kind }, m.refused)}
                  >
                    {m.refuse}
                  </Button>
                {:else}
                  <span class="t-base muted">
                    {group.answer === 3 ? fill(m.promised, { date: date(group.until) }) : m.answers[group.answer]}
                  </span>
                {/if}
              </div>
            </Card>
          {/each}
        </div>
      {:else}
        <Card>
          <p class="t-base body">{m.notMine}</p>
          <Bars
            most={100}
            rows={data.weights.map((weight, at) => ({ label: groupName(at), value: weight, text: f.number(weight) }))}
          />
        </Card>
      {/if}
      <div class="pair">
        <Card>
          {#if bill}
            <CardTitle title={fill(m.bill, { law: lawName(bill.law) })}>
              <Button size="small" href="#/vote/{bill.number}">{i18n.m.power.open}</Button>
            </CardTitle>
            <div class="sides">
              <div>
                <h3 class="t-control-large good">{m.for}</h3>
                <Bars most={100} rows={rows(data, true)} />
              </div>
              <div>
                <h3 class="t-control-large bad">{m.against}</h3>
                <Bars most={100} tone="critical" rows={rows(data, false)} />
              </div>
            </div>
            <p class="t-base body">{fill(m.push, { value: f.signed(bill.push, 0) })}</p>
          {:else}
            <CardTitle title={m.influence} />
            <p class="t-base muted">{m.noBill}</p>
          {/if}
        </Card>
        {#if data.mine}
          <Card>
            <CardTitle title={m.limits}>
              <Tag
                text={data.clean ? (race.career?.person.female ? m.clean : m.cleanMan) : m.dirty}
                tone={data.clean ? "positive" : "critical"}
              />
            </CardTitle>
            {#each data.gifts.slice(0, 3) as gift, at (at)}
              <ItemRow
                title={fill(gift.kind === 0 ? m.dinner : m.donation, { group: groupName(gift.group) })}
                text={fill(m.giftText, { money: f.money(gift.amount, data.coin) })}
                tag={gift.answer ? m.giftStates[gift.answer] : undefined}
                tone={gift.answer === 2 ? "critical" : "positive"}
              >
                {#if gift.answer === 0}
                  <Button
                    size="small"
                    busy={institutions.busy}
                    onclick={() => institutions.do({ watch: "gift", take: false }, m.gave)}
                  >
                    {m.giveBack}
                  </Button>
                  <Button
                    size="small"
                    variant="danger"
                    busy={institutions.busy}
                    onclick={() => institutions.do({ watch: "gift", take: true }, m.taken)}
                  >
                    {m.take}
                  </Button>
                {/if}
              </ItemRow>
            {/each}
            <ItemRow
              title={m.agenda}
              text={m.agendaText}
              tag={data.agenda ? m.on : m.off}
              tone={data.agenda ? "positive" : "warning"}
            >
              <Button
                size="small"
                busy={institutions.busy}
                onclick={() => institutions.do({ watch: "agenda", open: !data.agenda })}
              >
                {data.agenda ? m.turnOff : m.turnOn}
              </Button>
            </ItemRow>
          </Card>
        {/if}
      </div>
    </Board>
  {/snippet}
</CountryView>

<style>
  .groups {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(330px, 1fr));
    gap: var(--gap-cards);
  }

  .who {
    display: flex;
    gap: var(--space-14);
  }

  .who > div {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .who a {
    color: inherit;
  }

  .answers,
  .sides {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(140px, 1fr));
    gap: var(--space-8);
  }

  .answers {
    margin-top: auto;
  }

  .sides {
    grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
    gap: var(--space-26);
  }

  .sides > div {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  .good {
    color: var(--positive);
  }

  .bad {
    color: var(--critical);
  }

  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(420px, 1fr));
    gap: var(--gap-cards);
  }
</style>
