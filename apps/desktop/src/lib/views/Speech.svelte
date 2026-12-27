<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { HeardInfo, PublicInfo } from "../engine/public.ts";
  import { i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { circle } from "../stores/circle.svelte.ts";
  import { format } from "../stores/game.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Chips from "../ui/Chips.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import { tone, type Tone } from "../ui/types.ts";

  /** A speech in four parts, and what each part of the room hears in it. */
  const m = $derived(i18n.m.public.speech);
  const g = $derived(i18n.m.circle);
  let data = $state.raw<PublicInfo | null>(null);
  let heard = $state.raw<HeardInfo>([]);
  let words = $state({ theme: 3, promise: 0, enemy: 0, tone: 0 });
  /** After the speech, the room reacts part by part. */
  let shown = $state(4);
  $effect(() => {
    circle.follow();
    void ask("public", {}).then((found) => (data = found));
  });
  $effect(() => {
    const asked = { ...words };
    void ask("rehearse", asked).then((found) => (heard = found));
  });
  // The voice comes first, and then what is said with it.
  const parts = $derived([
    m.lines.tones[words.tone]!,
    m.lines.themes[words.theme]!,
    m.lines.promises[words.promise]!,
    m.lines.enemies[words.enemy]!,
  ]);
  const sums = $derived(
    (heard[0] ?? []).map(({ group }, at) => ({
      group,
      by: heard.slice(0, shown).reduce((sum, part) => sum + part[at]!.by, 0),
    })),
  );
  const step = (by: number) => (by < -6 ? 0 : by < -1 ? 1 : by < 3 ? 2 : by < 9 ? 3 : 4);
  const tones: Tone[] = ["critical", "warning", "muted", "positive", "positive"];
  const options = (list: readonly string[]) => list.map((label, at) => ({ value: String(at), label }));

  async function speak() {
    const wait = matchMedia("(prefers-reduced-motion: reduce)").matches ? 0 : 900;
    if (!(await circle.do({ tale: "speech", ...words }))) return;
    for (shown = 1; shown < 4; shown += 1) await new Promise((done) => setTimeout(done, wait));
  }
</script>

<Board>
  <ScreenTitle title={m.title} sub={m.sub}>
    {#if data && data.speech > 0}<span class="t-base wait">{format().plural(m.wait, data.speech)}</span>{/if}
    <Button
      size="large"
      variant="primary"
      busy={circle.busy}
      disabled={!data || data.speech > 0}
      title={m.goText}
      onclick={speak}
    >
      {m.go}
    </Button>
  </ScreenTitle>
  <div class="two">
    <Card>
      <div class="choices">
        {#each [[m.theme, m.themes, "theme"], [m.promise, m.promises, "promise"], [m.enemy, m.enemies, "enemy"], [m.tone, m.tones, "tone"]] as const as [label, list, key] (key)}
          <div class="choice">
            <strong class="t-lead">{label}</strong>
            <Chips
              {label}
              options={options(list)}
              value={String(words[key])}
              onchange={(value) => ((words[key] = Number(value)), (shown = 4))}
            />
          </div>
        {/each}
      </div>
      <div class="paper">
        {#each parts as line, at (at)}<p class={["t-panel-title", { dim: at >= shown, aside: at === 0 }]}>
            {line}
          </p>{/each}
      </div>
    </Card>
    <Card>
      <CardTitle title={m.hears} />
      <ul>
        {#each sums as one (one.group)}
          <li>
            <strong class="t-lead">{g.groups[one.group]}</strong>
            <span class="bar">
              <span
                style:width={`${Math.min(50, Math.abs(one.by) * 3)}%`}
                class={{ left: one.by < 0 }}
                style:background={tone(tones[step(one.by)]!)}
              ></span>
            </span>
            <span class="t-base" style:color={tone(tones[step(one.by)]!)}>{m.feels[step(one.by)]}</span>
          </li>
        {/each}
      </ul>
    </Card>
  </div>
</Board>

<style>
  .two {
    flex: 1;
    display: grid;
    grid-template-columns: 1.4fr 1fr;
    gap: var(--gap-cards);
  }

  .wait {
    color: var(--warning);
  }

  .choices {
    display: flex;
    flex-direction: column;
    gap: var(--space-16);
  }

  .choice {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  .paper {
    margin-top: auto;
    padding: var(--space-26);
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: var(--radius-card);
    display: flex;
    flex-direction: column;
    gap: var(--space-14);
  }

  p {
    margin: 0;
    transition: opacity var(--motion-slow) var(--easing);
  }

  .aside {
    font-weight: 400;
    color: var(--muted);
  }

  .dim {
    opacity: 0.3;
  }

  ul {
    flex: 1;
    margin: 0;
    padding: 0;
    list-style: none;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
  }

  li {
    display: grid;
    grid-template-columns: 130px 1fr 150px;
    align-items: center;
    gap: var(--space-14);
    padding: var(--space-10) 0;
    border-top: 1px solid var(--line);
  }

  li > :last-child {
    text-align: right;
  }

  .bar {
    position: relative;
    height: var(--bar-large);
    background: var(--raised);
    border-radius: var(--radius-pill);
  }

  .bar span {
    position: absolute;
    left: 50%;
    height: 100%;
    border-radius: var(--radius-pill);
    transition: width var(--motion-slow) var(--easing);
  }

  .bar .left {
    left: auto;
    right: 50%;
  }
</style>
