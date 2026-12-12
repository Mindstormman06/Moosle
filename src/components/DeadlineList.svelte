<!-- @component Deadlines, grouped under headings by when they are due unless `grouped` is false, with `empty` shown when there are none. -->
<script lang="ts">
  import type { Deadline } from "../bindings";
  import { dueBucket } from "../lib/format";
  import DeadlineRow from "./DeadlineRow.svelte";

  let { deadlines, grouped = true, empty = "Nothing due. Nice." }: {
    deadlines: Deadline[];
    grouped?: boolean;
    empty?: string;
  } = $props();

  const now = $derived(new Date());
  const groups = $derived.by(() => {
    const result: { label: string; items: Deadline[] }[] = [];
    for (const deadline of deadlines) {
      const label = grouped ? dueBucket(deadline.due, deadline.overdue, now) : "";
      const last = result.at(-1);
      if (last?.label === label) last.items.push(deadline);
      else result.push({ label, items: [deadline] });
    }
    return result;
  });
</script>

{#each groups as group (group.label)}
  {#if group.label}<div class="group-label" class:overdue={group.label === "Overdue"}>{group.label}</div>{/if}
  {#each group.items as deadline (deadline.key)}
    <DeadlineRow {deadline} {now} />
  {/each}
{:else}
  <div class="empty">{empty}</div>
{/each}

<style>
  .group-label {
    font-size: 12px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.04em;
    color: var(--muted); margin: 18px 0 8px;
  }
  .group-label:first-child { margin-top: 0; }
  .group-label.overdue { color: var(--danger); }
</style>
