<!-- @component The second sign-in step for a site that takes a username and password. Clears the password after every attempt. -->
<script lang="ts">
  import { onMount } from "svelte";

  import type { SiteCheck } from "../bindings";
  import { useApp } from "../lib/context";
  import { decode } from "../lib/text";

  let { site, username: initialUsername }: { site: SiteCheck; username: string } = $props();

  const { store, actions } = useApp();

  // Starts from the username it was given, then belongs to the user.
  // svelte-ignore state_referenced_locally
  let username = $state(initialUsername);
  let password = $state("");
  let remember = $state(true);
  let usernameInput: HTMLInputElement | undefined = $state();
  let passwordInput: HTMLInputElement | undefined = $state();

  // Once, when the form opens: the first empty field gets focus.
  onMount(() => {
    (username ? passwordInput : usernameInput)?.focus();
  });

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    await actions.login({ siteUrl: site.siteUrl, username, password, remember });
    password = "";
  }
</script>

<form autocomplete="on" onsubmit={submit}>
  <label class="field">Username
    <input id="login-username" type="text" required autocomplete="username" spellcheck="false"
      bind:value={username} bind:this={usernameInput} />
  </label>
  <label class="field">Password
    <input id="login-password" type="password" required autocomplete="current-password"
      bind:value={password} bind:this={passwordInput} />
  </label>
  <label class="check">
    <input id="login-remember" type="checkbox" bind:checked={remember} /> Keep me signed in
  </label>
  <button id="login-submit" type="submit" class="primary" disabled={store.signingIn}>
    {store.signingIn ? "Signing in…" : "Sign in"}
  </button>
  {#each site.providers as provider (provider.id)}
    <button type="button" class="ghost provider" onclick={() => actions.browserLogin(site.siteUrl, provider.id, remember)}>
      Sign in with {decode(provider.name)}
    </button>
  {/each}
  {#if site.forgottenPasswordUrl}
    {@const forgotten = site.forgottenPasswordUrl}
    <button id="login-forgot" type="button" class="link" onclick={() => actions.open(forgotten)}>
      Forgot your password?
    </button>
  {/if}
</form>

<style>
  form { display: flex; flex-direction: column; gap: 14px; }
  .check { display: flex; align-items: center; gap: 6px; font-size: 13px; }
  .link { align-self: center; }
</style>
