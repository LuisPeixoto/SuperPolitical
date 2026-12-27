<script lang="ts">
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import type { GovernmentDetails, LawRule, LocalsDetails, PreviewDetails } from "../engine/government.ts";
  import type { BudgetDetails } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import { power, said } from "../stores/power.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Figure from "../ui/Figure.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Panel from "../ui/Panel.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Slider from "../ui/Slider.svelte";
  import { tone } from "../ui/types.ts";
  import Bars from "../world/Bars.svelte";
  import CountryPicker from "../world/CountryPicker.svelte";
  import CountryView from "../world/CountryView.svelte";
  import Figures from "../world/Figures.svelte";
  import LocalLaws from "../world/LocalLaws.svelte";
  import { effectText, effectTone, leverName, parameterText } from "../world/power.ts";
  import { people } from "../world/text.ts";

  /** Every tax in one place: what it brings, who feels it, and the way to change it (ECO-03, LEI-04). */
  const m = $derived(i18n.m.play.taxes);
  const f = $derived(format());
  /** The laws that charge something, in the order people meet them. */
  const charging = ["income-tax", "tax-reform", "company-tax", "tariffs", "labour-rights", "export-tax", "emissions"];
  const laws = $derived(
    charging.flatMap((id) => power.rules?.laws.find((law) => law.id === id && law.level === "nation") ?? []),
  );
  const locals = ["region-tax", "property-tax", "building-rules"];
  let budget = $state.raw<BudgetDetails | null>(null);
  const followBudget = follow<BudgetDetails>((found) => (budget = found));
  let here = $state.raw<LocalsDetails | null>(null);
  const followHere = follow<LocalsDetails>((found) => (here = found));
  $effect(() => {
    void [game.month, power.changed];
    const country = game.subject;
    followBudget(String(country), () => ask("budget", { country }));
    const office = power.office;
    if (!office || office.level === "nation") return void (here = null);
    const question = {
      kind: office.level === "town" ? ("town" as const) : ("region" as const),
      id: office.place.id,
    };
    followHere(`${question.kind} ${question.id}`, () => ask("locals", question));
  });

  /** The one the player is moving. Nothing is decided until it is sent. */
  let trying = $state<{ law: number; values: number[] } | null>(null);
  let preview = $state.raw<PreviewDetails | null>(null);
  const followPreview = follow<PreviewDetails>((found) => (preview = found));
  const moving = $derived(laws.find((law) => law.number === trying?.law));
  const kind = $derived(
    moving?.kinds
      .map((number) => power.rules?.kinds.find((one) => one.number === number))
      .find((one) => one && (!power.office || one.by.includes(power.office.office))) ??
      power.rules?.kinds.find((one) => one.number === moving?.kinds[0]),
  );
  $effect(() => {
    void [game.month, power.changed];
    if (!trying || !kind) return;
    const question = { law: trying.law, kind: kind.number, values: trying.values, country: game.subject };
    followPreview(JSON.stringify(question), () => ask("preview", question));
  });
  $effect(() => {
    void game.subject;
    trying = null;
  });
  const mine = $derived(power.office?.level === "nation" && power.office.country === game.subject);
  const may = $derived(
    mine && kind && kind.by.includes(power.office!.office) && power.can(kind.houses === 0 ? "decree" : "propose"),
  );
  const today = (data: GovernmentDetails, law: LawRule) =>
    data.laws.find((line) => line.law === law.number)?.values ?? law.parameters.map((one) => one.start);
  function move(data: GovernmentDetails, law: LawRule, at: number, value: number) {
    const now = trying?.law === law.number ? trying.values : today(data, law);
    const values = now.map((old, index) => (index === at ? value : old));
    if (values.every((one, index) => one === today(data, law)[index])) [trying, preview] = [null, null];
    else trying = { law: law.number, values };
  }
  async function send() {
    if (!trying || !kind) return;
    const act = { do: "propose" as const, law: trying.law, kind: kind.number, values: trying.values };
    if (await power.act(act, kind.houses === 0 ? m.signed : m.sent)) [trying, preview] = [null, null];
  }
  const felt = $derived(
    (preview?.groups ?? [])
      .filter((one) => one.people > 0 && Math.abs(one.mood) > 0.15)
      .sort((a, b) => Math.abs(b.mood) - Math.abs(a.mood))
      .slice(0, 5),
  );
</script>

<CountryView question="government">
  {#snippet children(data)}
    <div class="screen">
      <Board>
        <ScreenTitle title={fill(m.title, { place: game.name(data.place) })} sub={m.sub}>
          {#if budget}
            <Figures>
              <Figure label={m.collects} value={f.money(budget.revenue, budget.money.code)} />
              <Figure label={m.load} value={f.percent((budget.revenue * 100) / Math.max(1, budget.product), 1)} />
            </Figures>
          {/if}
          <CountryPicker />
        </ScreenTitle>
        {#if here && power.office}
          <Card>
            <CardTitle title={m.local} note={here.place.name} />
            <LocalLaws
              data={{ ...here, laws: here.laws.filter((one) => locals.includes(power.law(one.law)?.id ?? "")) }}
              mine={power.can("propose")}
              label={m.send}
              done={m.sent}
            />
          </Card>
        {/if}
        <Card>
          <CardTitle title={mine ? m.yours : m.looking} />
          <ul>
            {#each laws as law (law.number)}
              {const now = $derived(today(data, law))}
              {const values = $derived(trying?.law === law.number ? trying.values : now)}
              {const waiting = $derived(data.bills.find((bill) => bill.law === law.number))}
              <li class={{ on: trying?.law === law.number }}>
                <div class="name">
                  <strong class="t-row">{said(law.name)}</strong>
                  {#if waiting}<Button size="small" href="#/vote/{waiting.number}">{m.waiting}</Button>{/if}
                </div>
                <div class="levers">
                  {#each law.parameters as parameter, at (parameter.id)}
                    <Slider
                      label={said(parameter.name)}
                      value={values[at] ?? parameter.start}
                      min={parameter.least}
                      max={parameter.most}
                      step={parameter.step}
                      disabled={waiting !== undefined}
                      text={values[at] === now[at]
                        ? parameterText(parameter, now[at] ?? parameter.start)
                        : `${parameterText(parameter, values[at]!)}, ${fill(i18n.m.laws.today, { value: parameterText(parameter, now[at]!) })}`}
                      oninput={(value) => move(data, law, at, value)}
                    />
                  {/each}
                </div>
              </li>
            {/each}
          </ul>
        </Card>
      </Board>
      <Panel width={380} label={moving ? said(moving.name) : m.now}>
        {#if moving && trying}
          <CardTitle title={said(moving.name)} note={m.after} />
          {#if preview}
            <Figure
              label={m.state}
              value={`${preview.cost > 0 ? "−" : "+"}${f.compact(Math.abs(preview.cost))}`}
              valueTone={preview.cost > 0 ? "critical" : "positive"}
            />
            <div>
              <KeyValues
                rows={preview.effects.slice(0, 4).map((effect) => ({
                  label: leverName(effect.lever),
                  value: effectText(effect),
                  tone: effectTone(effect),
                }))}
              />
            </div>
            <CardTitle title={m.who} small />
            <ul class="felt">
              {#each felt as one (one.group)}
                <li class="t-row">
                  <span>{i18n.m.lists.groups[one.group]}, {people(one.people)}</span>
                  <b style:color={tone(one.mood > 0 ? "positive" : "critical")}>{one.mood > 0 ? m.gains : m.loses}</b>
                </li>
              {/each}
            </ul>
            <div class="end">
              <span class="t-base">
                {preview.votes[0]
                  ? fill(m.votes, { yes: preview.votes[0].count.yes, needed: preview.votes[0].needed })
                  : m.noVotes}
              </span>
              {#if may}
                <Button full variant="primary" busy={power.busy} onclick={send}>
                  {kind?.houses === 0 ? m.sign : m.send}
                </Button>
              {:else}<p class="t-detail muted">{m.onlyHead}</p>{/if}
              <Button full onclick={() => ([trying, preview] = [null, null])}>{i18n.m.laws.reset}</Button>
            </div>
          {/if}
        {:else}
          <CardTitle title={m.now} />
          {#if budget}
            {const code = $derived(budget.money.code)}
            <Bars
              tone="you"
              rows={budget.taxes
                .map((one, at) => ({
                  label: i18n.m.lists.taxes[at]!,
                  value: one.amount,
                  text: `${f.money(one.amount, code)}, ${f.percent(one.rate, 1)}`,
                }))
                .filter((one) => one.value > 0)}
            />
          {/if}
          <p class="t-base muted">{mine ? m.hint : m.onlyHead}</p>
        {/if}
      </Panel>
    </div>
  {/snippet}
</CountryView>

<style>
  .screen {
    flex: 1;
    min-width: 0;
    display: flex;
  }

  ul {
    display: flex;
    flex-direction: column;
  }

  li {
    display: grid;
    grid-template-columns: minmax(180px, 2fr) minmax(0, 5fr);
    gap: var(--space-20);
    align-items: center;
    border-top: 1px solid var(--line);
    padding: var(--space-12) 0;
  }

  .name {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-8);
  }

  .on strong {
    color: var(--you);
  }

  .levers {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
    gap: var(--space-20);
  }

  .felt li {
    display: flex;
    justify-content: space-between;
    gap: var(--space-12);
    padding: var(--space-8) 0;
  }

  .end {
    margin-top: auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-10);
  }
</style>
