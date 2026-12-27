<script lang="ts" generics="Row">
  import type { Snippet } from "svelte";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import EmptyState from "./EmptyState.svelte";
  import type { Column } from "./table.ts";
  import { tone } from "./types.ts";

  interface Props {
    label: string;
    columns: readonly Column<Row>[];
    rows: readonly Row[];
    id: (row: Row) => string;
    /** With a height, the table scrolls, keeps its header in sight and draws only the rows that are visible. */
    height?: number;
    rowHeight?: number;
    onopen?: (row: Row) => void;
  }
  let { label, columns, rows, id, height, rowHeight = 34, onopen }: Props = $props();
  let sorted = $state<{ key: string; down: boolean } | null>(null);
  let top = $state(0);

  const order = $derived.by(() => {
    const by = sorted && columns.find((column) => column.key === sorted!.key)?.sort;
    if (!by) return rows;
    const direction = sorted!.down ? -1 : 1;
    return [...rows].sort((a, b) => {
      const [x, y] = [by(a), by(b)];
      return direction * (typeof x === "string" ? x.localeCompare(String(y), i18n.language) : x - Number(y));
    });
  });
  const first = $derived(
    height ? Math.min(Math.max(0, Math.floor(top / rowHeight) - 4), Math.max(0, order.length - 1)) : 0,
  );
  const last = $derived(height ? Math.min(order.length, first + Math.ceil(height / rowHeight) + 8) : order.length);
  const shown = $derived(order.slice(first, last));

  function sort(column: Column<Row>) {
    const down = sorted?.key === column.key ? !sorted.down : column.align === "right";
    sorted = { key: column.key, down };
    top = 0;
  }
</script>

{#if rows.length === 0}
  <EmptyState title={i18n.m.ui.noResults} text={i18n.m.ui.noResultsHint} />
{:else}
  <!-- A region that scrolls must be reachable by the keyboard. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div
    class={["frame", { scroll: height, few: rows.length < 4 }]}
    style:height={height ? `${height}px` : undefined}
    role={height ? "region" : undefined}
    aria-label={height ? label : undefined}
    tabindex={height ? 0 : undefined}
    onscroll={(event) => (top = event.currentTarget.scrollTop)}
  >
    <table aria-label={label} aria-rowcount={rows.length + 1}>
      <thead>
        <tr>
          {#each columns as column (column.key)}
            <th
              scope="col"
              class={["t-caption", column.align]}
              style:width="{column.width}%"
              aria-sort={sorted?.key === column.key ? (sorted.down ? "descending" : "ascending") : undefined}
            >
              {#if column.sort}
                <button
                  type="button"
                  aria-label={fill(i18n.m.ui.sortBy, { label: column.label })}
                  onclick={() => sort(column)}
                >
                  {column.label}<span aria-hidden="true">
                    {sorted?.key === column.key ? (sorted.down ? " ↓" : " ↑") : ""}
                  </span>
                </button>
              {:else}{column.label}{/if}
            </th>
          {/each}
        </tr>
      </thead>
      <tbody>
        {#if first > 0}<tr aria-hidden="true" style:height="{first * rowHeight}px"></tr>{/if}
        {#each shown as row, index (id(row))}
          <tr aria-rowindex={first + index + 2} class={{ open: onopen }} style:height="{rowHeight}px">
            {#each columns as column, at (column.key)}
              {#snippet cell()}
                <span class="cell">
                  {@render column.icon?.(row)}<span class="words" title={column.text(row)}>{column.text(row)}</span>
                </span>
              {/snippet}
              {#if at === 0}
                <th scope="row" class="t-base">
                  {#if onopen}<button type="button" class="link" onclick={() => onopen(row)}>
                      {@render cell()}
                    </button>{:else}{@render cell()}{/if}
                </th>
              {:else}
                <td
                  class={["t-base", "numbers", column.align]}
                  style:color={column.tone?.(row) && tone(column.tone(row))}
                >
                  {@render cell()}
                </td>
              {/if}
            {/each}
          </tr>
        {/each}
        {#if last < order.length}<tr aria-hidden="true" style:height="{(order.length - last) * rowHeight}px"></tr>{/if}
      </tbody>
    </table>
  </div>
{/if}

<style>
  .frame {
    position: relative;
    flex: 1 1 auto;
    min-width: 0;
    display: flex;
  }

  /* Many rows share the height of the card. A few would be far from each other, so they stay together at the top. */
  .few {
    align-items: flex-start;
  }

  .scroll {
    display: block;
    flex: none;
    overflow-y: auto;
  }

  table {
    width: 100%;
    border-collapse: separate;
    border-spacing: 0;
    table-layout: fixed;
  }

  thead th {
    color: var(--muted);
    text-align: left;
    font-weight: 400;
    padding: 0 0 var(--space-6);
    white-space: nowrap;
  }

  .scroll thead th {
    position: sticky;
    top: 0;
    z-index: 1;
    background: var(--panel);
  }

  thead button {
    border: 0;
    background: none;
    padding: 0;
    color: inherit;
  }

  thead button:hover {
    color: var(--ink);
  }

  tbody th,
  td {
    border-top: 1px solid var(--line);
    padding: var(--space-4) var(--space-6) var(--space-4) 0;
    text-align: left;
  }

  tbody th {
    font-weight: 600;
  }

  th.right,
  td.right {
    text-align: right;
    padding-right: 0;
  }

  .right + :not(.right) {
    padding-left: var(--space-18);
  }

  .cell {
    display: flex;
    align-items: center;
    gap: var(--space-10);
    min-width: 0;
  }

  .right .cell {
    justify-content: flex-end;
  }

  .words {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .open:hover {
    background: var(--raised);
  }

  .link {
    border: 0;
    background: none;
    padding: 0;
    max-width: 100%;
    text-align: left;
    font-weight: 600;
  }
</style>
