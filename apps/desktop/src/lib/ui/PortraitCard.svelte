<script lang="ts">
  import type { Snippet } from "svelte";
  import Portrait from "./Portrait.svelte";

  let {
    person,
    name,
    role,
    height = 158,
    children,
  }: { person: string; name: string; role: string; height?: number; children?: Snippet } = $props();
</script>

<article>
  <Portrait {person} {name} shape="photo" size={0} {height} silent />
  <div class="words">
    <strong class="t-row">{name}</strong>
    <span class="t-caption muted">{role}</span>
    {@render children?.()}
  </div>
</article>

<style>
  article {
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius-nav);
    overflow: hidden;
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  article :global(.portrait) {
    border-radius: 0;
  }

  .words {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    padding: var(--space-10) var(--space-12);
    flex: 1;
  }
</style>
