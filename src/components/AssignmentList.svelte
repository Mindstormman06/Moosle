<!-- @component The upcoming assignments, grouped under headings by when they are due. -->
<script lang="ts">
  import type { Assignment } from "../bindings";
  import { dueBucket } from "../lib/format";
  import AssignmentRow from "./AssignmentRow.svelte";

  let { assignments }: { assignments: Assignment[] } = $props();

  const now = $derived(new Date());
  const groups = $derived.by(() => {
    const result: { label: string; items: Assignment[] }[] = [];
    for (const assignment of assignments) {
      const label = dueBucket(assignment.due, assignment.overdue, now);
      const last = result.at(-1);
      if (last?.label === label) last.items.push(assignment);
      else result.push({ label, items: [assignment] });
    }
    return result;
  });
</script>

{#each groups as group (group.label)}
  <div class="group-label" class:overdue={group.label === "Overdue"}>{group.label}</div>
  {#each group.items as assignment (assignment.id)}
    <AssignmentRow {assignment} {now} />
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
