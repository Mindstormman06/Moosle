<!-- @component The sign-in form. Pre-fills the last site and username, and clears the password after every attempt. -->
<script lang="ts">
  import { useApp } from "../lib/context";

  const { store, actions } = useApp();

  let siteUrl = $state(store.siteUrl);
  let username = $state(store.username);
  let password = $state("");
  let remember = $state(true);
  let usernameInput: HTMLInputElement | undefined = $state();
  let passwordInput: HTMLInputElement | undefined = $state();

  $effect(() => {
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
    <h1 class="brand">Moosle</h1>
    <p class="muted">Sign in with your Moodle account</p>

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
  </form>
</section>

<style>
  .screen { height: 100vh; display: grid; place-items: center; }
  .card {
    width: 340px; padding: 28px; display: flex; flex-direction: column; gap: 14px;
    background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius);
  }
  h1, p { margin: 0; }
  label { display: flex; flex-direction: column; gap: 6px; font-weight: 600; font-size: 12px; color: var(--muted); }
  label.check { flex-direction: row; align-items: center; font-weight: 400; font-size: 13px; color: var(--text); }
  input[type="text"], input[type="password"] {
    font: inherit; color: var(--text); background: var(--bg);
    border: 1px solid var(--border); border-radius: 7px; padding: 9px 10px;
  }
  input:focus { outline: 2px solid var(--accent); outline-offset: -1px; }
</style>
