<!-- @component The first sign-in step: the address of the Moodle site, which is checked before anything else is asked. -->
<script lang="ts">
  import { onMount } from "svelte";

  let { address, busy, oncheck }: {
    address: string;
    busy: boolean;
    oncheck: (address: string) => unknown;
  } = $props();

  // Starts from the address it was given, then belongs to the user.
  // svelte-ignore state_referenced_locally
  let value = $state(address);
  let input: HTMLInputElement | undefined = $state();

  onMount(() => { input?.focus(); });

  function submit(event: SubmitEvent) {
    event.preventDefault();
    void oncheck(value);
  }
</script>

<form onsubmit={submit}>
  <label class="field">Site address
    <input id="login-site" type="text" required spellcheck="false" placeholder="moodle.school.edu"
      bind:value bind:this={input} />
  </label>
  <button id="login-continue" type="submit" class="primary" disabled={busy}>
    {busy ? "Checking…" : "Continue"}
  </button>
</form>

<style>
  form { display: flex; flex-direction: column; gap: 14px; }
</style>
