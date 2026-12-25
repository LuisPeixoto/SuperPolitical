<script lang="ts">
  import large from "$design/symbol.svg?raw";
  import small from "$design/symbol-small.svg?raw";

  /** The arc of seats. Below 32 px it drops a ring, so the seats stay apart. `on` says which surface it sits on. */
  const [ink, you] = [...new Set(large.match(/#\w{6}/g))];
  let { size = 46, on = "dark" }: { size?: number; on?: "dark" | "accent" } = $props();
  const svg = $derived(
    (size < 32 ? small : large)
      .replaceAll(`stroke="${ink}"`, `stroke="var(--${on === "dark" ? "ink" : "bg"})"`)
      .replaceAll(`stroke="${you}"`, `stroke="var(--${on === "dark" ? "you" : "ink"})"`),
  );
</script>

<span style:width="{size}px" style:height="{size}px" aria-hidden="true">{@html svg}</span>

<style>
  span {
    display: block;
    flex: none;
  }

  span :global(svg) {
    display: block;
    width: 100%;
    height: 100%;
  }
</style>
