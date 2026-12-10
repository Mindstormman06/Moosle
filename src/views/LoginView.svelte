<!-- @component The sign-in form. Pre-fills the active account's site and username, offers the other remembered accounts, and clears the password after every attempt. -->
<script lang="ts">
  import { onMount } from "svelte";

  import moose from "../assets/moose.png";
  import { useApp } from "../lib/context";
  import { decode } from "../lib/text";

  const { store, actions } = useApp();

  // Captured once: App rebuilds this form whenever the account it is for changes.
  const adding = store.addingAccount;
  let siteUrl = $state(store.session?.siteUrl ?? "");
  let username = $state(adding ? "" : (store.session?.username ?? ""));
  const others = $derived(store.accounts.filter((a) => store.canEnter(a) && a.id !== store.session?.active));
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
    await actions.login({ siteUrl, username, password, remember });
    password = "";
  }
</script>

<section class="screen">
  <form class="card" autocomplete="on" onsubmit={submit}>
    <h1 class="brand"><img src={moose} alt="" />Moosle</h1>
    <p class="muted">{adding ? "Add another Moodle account" : "Sign in with your Moodle account"}</p>

    <label>Site
      <input id="login-site" type="text" required spellcheck="false" bind:value={siteUrl} />
    </label>
    <label>Username
      <input id="login-username" type="text" required autocomplete="username" spellcheck="false"
        bind:value={username} bind:this={usernameInput} />
    </label>
    <label>Password
      <input id="login-password" type="password" required autocomplete="current-password"
        bind:value={password} bind:this={passwordInput} />
    </label>
    <label class="check">
      <input id="login-remember" type="checkbox" bind:checked={remember} /> Keep me signed in
    </label>

    {#if store.loginError}
      <p id="login-error" class="error" role="alert">{store.loginError}</p>
    {/if}
    <button id="login-submit" type="submit" class="primary" disabled={store.signingIn}>
      {store.signingIn ? "Signing in…" : "Sign in"}
    </button>
    {#if adding}
      <button type="button" class="ghost" onclick={() => { actions.cancelAddAccount(); }}>Cancel</button>
    {/if}

    {#if !adding && others.length > 0}
      <div class="others">
        <p class="muted">Or continue as</p>
        {#each others as account (account.id)}
          <button type="button" class="ghost other" onclick={() => actions.switchAccount(account.id)}>
            <span>{decode(account.fullname)}</span>
            <span class="muted">{decode(account.siteName)}</span>
          </button>
        {/each}
      </div>
    {/if}
  </form>
</section>

<style>
  .screen { height: 100vh; display: grid; place-items: center; }
  .card {
    width: 340px; padding: 28px; display: flex; flex-direction: column; gap: 14px;
    background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius);
  }
  h1, p { margin: 0; }
  h1 { display: flex; align-items: center; gap: 10px; }
  h1 img { width: 40px; height: 40px; }
  label { display: flex; flex-direction: column; gap: 6px; font-weight: 600; font-size: 12px; color: var(--muted); }
  label.check { flex-direction: row; align-items: center; font-weight: 400; font-size: 13px; color: var(--text); }
  input[type="text"], input[type="password"] {
    font: inherit; color: var(--text); background: var(--bg);
    border: 1px solid var(--border); border-radius: 7px; padding: 9px 10px;
  }
  input:focus { outline: 2px solid var(--accent); outline-offset: -1px; }
  .others { display: flex; flex-direction: column; gap: 8px; border-top: 1px solid var(--border); padding-top: 14px; }
  .other { display: flex; justify-content: space-between; gap: 12px; text-align: left; }
</style>
