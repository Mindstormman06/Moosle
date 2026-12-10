<!-- @component The upcoming deadlines, grouped under headings by when they are due. -->
<script lang="ts">
  import type { Deadline } from "../bindings";
  import { dueBucket } from "../lib/format";
  import DeadlineRow from "./DeadlineRow.svelte";

  let { deadlines }: { deadlines: Deadline[] } = $props();

  const now = $derived(new Date());
  const groups = $derived.by(() => {
    const result: { label: string; items: Deadline[] }[] = [];
    for (const deadline of deadlines) {
      const label = dueBucket(deadline.due, deadline.overdue, now);
      const last = result.at(-1);
      if (last?.label === label) last.items.push(deadline);
      else result.push({ label, items: [deadline] });
    }
    return result;
  });
</script>

{#each groups as group (group.label)}
  <div class="group-label" class:overdue={group.label === "Overdue"}>{group.label}</div>
  {#each group.items as deadline (deadline.key)}
    <DeadlineRow {deadline} {now} />
  {/each}
{:else}
  <div class="empty">Nothing due. Nice.</div>
{/each}

<style>
  .group-label {
    font-size: 12px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.04em;
    color: var(--muted); margin: 18px 0 8px;
  }
  .group-label:first-child { margin-top: 0; }
  .group-label.overdue { color: var(--danger); }
</style>
