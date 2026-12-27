<script lang="ts">
  import type { Room } from "../engine/expansion.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { shared } from "../stores/shared.svelte.ts";
  import Button from "../ui/Button.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Select from "../ui/Select.svelte";
  import TextField from "../ui/TextField.svelte";
  import { codeOf, pairOf, seal, unseal, type Pair } from "./seal.ts";

  /** A talk between two people of a room. It is sealed here, and the server only carries it. */
  let { room, address }: { room: Room; address: string } = $props();
  const m = $derived(i18n.m.ways.room);
  let own = $state.raw<Pair | null>(null);
  let other = $state<number | null>(null);
  let text = $state("");
  let code = $state("");
  let notes = $state.raw<{ number: number; mine: boolean; text: string | null }[]>([]);
  const me = $derived(room.people.find((one) => one.member === room.me));
  const others = $derived(room.people.filter((one) => one.member !== room.me));
  const person = $derived(others.find((one) => one.member === other));

  // The half that others need goes to the room once, and again when this computer has another pair.
  $effect(() => {
    void pairOf(`${address}/${me?.name ?? ""}`).then((pair) => (own = pair));
  });
  let sent = "";
  $effect(() => {
    if (!own || !me || me.key === own.open || sent === own.open) return;
    sent = own.open;
    void shared.ask({ table: "do", deed: { do: "key", key: own.open } });
  });
  $effect(() => {
    const [pair, key, with_] = [own, person?.key, other];
    const all = room.notes.filter((one) => one.from === with_ || one.to === with_);
    if (!pair || !key) return void (notes = []);
    let old = false;
    void Promise.all(
      all.map(async (one) => ({
        number: one.number,
        mine: one.from === room.me,
        text: await unseal(pair, key, one.sealed),
      })),
    ).then((read) => !old && (notes = read));
    void codeOf(pair.open, key).then((made) => !old && (code = made));
    return () => void (old = true);
  });
  async function send() {
    if (!own || !person?.key || !text.trim()) return;
    const sealed = await seal(own, person.key, text.trim());
    if (await shared.ask({ table: "do", deed: { do: "whisper", to: person.member, sealed } })) text = "";
  }
  const betray = (words: string) =>
    shared.ask({
      table: "do",
      deed: { do: "say", text: fill(m.quote, { name: person!.name, text: words }).slice(0, 280) },
    });
</script>

<CardTitle title={m.secret} />
<Select
  label={m.choose}
  options={others.map((one) => ({ value: String(one.member), label: one.name }))}
  value={other === null ? "" : String(other)}
  onchange={(value) => (other = Number(value))}
/>
{#if person && !person.key}
  <p class="t-base muted">{fill(m.noKey, { name: person.name })}</p>
{:else if person}
  <div class="notes" role="log">
    {#each notes as one (one.number)}
      <div class={["note t-base", { mine: one.mine }]}>
        <span>{one.text ?? m.broken}</span>
        {#if !one.mine && one.text}
          <button type="button" class="t-caption muted" onclick={() => betray(one.text!)}>{m.betray}</button>
        {/if}
      </div>
    {:else}<p class="t-base muted">{m.none}</p>{/each}
  </div>
  <TextField label={fill(m.write, { name: person.name })} bind:value={text} maxlength={280} />
  <Button full disabled={!text.trim() || !own} busy={shared.busy} onclick={send}>{m.send}</Button>
  <p class="t-detail muted">{m.sealed} {code ? fill(m.check, { code }) : ""}</p>
{/if}

<style>
  .notes {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    max-height: 220px;
    overflow-y: auto;
  }

  .note {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    align-self: flex-start;
    max-width: 88%;
    padding: var(--space-8) var(--space-12);
    overflow-wrap: anywhere;
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: var(--radius-card);
  }

  .note.mine {
    align-self: flex-end;
    border-color: var(--you);
  }

  .note button {
    align-self: flex-start;
    padding: 0;
    text-decoration: underline;
    background: none;
    border: 0;
  }

  p {
    margin: 0;
  }
</style>
