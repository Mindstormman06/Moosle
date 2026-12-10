<!-- @component Adds a personal task: a name and when it's due. It is saved in the user's Moodle calendar. Calls `onclose` when added or cancelled. -->
<script lang="ts">
  import { useApp } from "../lib/context";
  import { tomorrowMorning } from "../lib/format";

  let { onclose }: { onclose: () => void } = $props();
  const { actions } = useApp();

  let name = $state("");
  let due = $state(tomorrowMorning());
  let error = $state<string | null>(null);
  let saving = $state(false);

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    saving = true;
    error = await actions.addTask(name, due);
    saving = false;
    if (error === null) onclose();
  }
</script>

<form class="task-form" onsubmit={submit}>
  <!-- svelte-ignore a11y_autofocus -->
  <input id="task-name" type="text" placeholder="New task" maxlength="255" required autofocus bind:value={name} />
  <input id="task-due" type="datetime-local" required bind:value={due} />
  <button id="task-add" type="submit" disabled={saving}>{saving ? "Adding…" : "Add"}</button>
  <button type="button" class="ghost" onclick={onclose}>Cancel</button>
  {#if error}<p class="error" role="alert">{error}</p>{/if}
  <p class="muted hint">Saved in your Moodle calendar, so it shows on the site too.</p>
</form>

<style>
  .task-form {
    display: grid; grid-template-columns: 1fr auto auto auto; gap: 8px; align-items: center;
    background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius);
    padding: 10px; margin-bottom: 14px;
  }
  .task-form p { grid-column: 1 / -1; margin: 0; font-size: 12px; }
</style>
